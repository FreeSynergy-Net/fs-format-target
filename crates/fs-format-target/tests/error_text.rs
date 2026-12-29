//! The error text of a target: an attacker byte in a parameter name is escaped, never shown raw.

use fs_format_target::parse;

#[test]
fn the_display_escapes_control_and_invisible_characters() {
    let error = parse("fs:a.b?\u{1B}[31m\u{202E}\u{E0041}=x").expect_err("a bad name");
    let text = error.to_string();
    assert!(text.contains("\\u{1B}[31m\\u{202E}\\u{E0041}"), "{text}");
    assert!(
        !text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{202E}' | '\u{E0041}')),
        "{text}"
    );
}
