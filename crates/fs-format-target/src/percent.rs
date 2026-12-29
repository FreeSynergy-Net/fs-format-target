//! Percent-encoding of parameter values: UTF-8, only `A-Z a-z 0-9 - . _ ~` stand raw. One value has exactly one text:
//! upper-case hexadecimal only, and no escape of a raw character.
//!
//! Pattern: Codec - two plain functions, the inverse of each other.

use super::Fault;

fn raw(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
}

fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// The text of `value` with every byte but the raw ones as `%XX` (upper-case hexadecimal).
pub(crate) fn encode(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(value.len());
    for &byte in value.as_bytes() {
        if raw(byte) {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
    out
}

/// The value of `text`; a raw character outside the raw set is refused, so are a bad or lower-case escape, an escaped
/// raw character and non-UTF-8 bytes.
pub(crate) fn decode(text: &str) -> Result<String, Fault> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        if byte == b'%' {
            let pair = bytes.get(at + 1..at + 3).ok_or(Fault::Encoding)?;
            let high = digit(pair[0]).ok_or(Fault::Encoding)?;
            let low = digit(pair[1]).ok_or(Fault::Encoding)?;
            let decoded = high << 4 | low;
            if raw(decoded) {
                return Err(Fault::Encoding);
            }
            out.push(decoded);
            at += 3;
        } else if raw(byte) {
            out.push(byte);
            at += 1;
        } else {
            return Err(Fault::RawCharacter);
        }
    }
    String::from_utf8(out).map_err(|_| Fault::NotText)
}
