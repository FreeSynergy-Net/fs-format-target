//! Writing a target and its params as target text: the inverse of reading.
//!
//! Pattern: Interpreter - the same grammar, run backwards; the text of the target is the command crate's own. A list is written
//! as `name.item=item` once per item in order, the empty list as one `name.item=`.

use std::collections::HashSet;

use fs_core_command::{LIMITS, Param, ParamName, Target};

use super::query::ITEM_MARKER;
use super::read::FRONTEND_PARAM;
use super::{Fault, TargetError, percent};

/// The target text of `target` and `params`, in the order given; a program's frontend comes first.
///
/// Reading the result gives `target` and `params` back.
///
/// # Errors
/// A [`TargetError`] for what could not be read back: a bound (a list that fits the command but not the text is refused as
/// `TooLong`, never cut), a name twice, or a param called `frontend` on a program.
pub fn render(target: &Target, params: &[(ParamName, Param)]) -> Result<String, TargetError> {
    let mut text = target.text();
    let mut separator = if text.contains('?') { '&' } else { '?' };
    let mut seen = HashSet::new();
    if params.len() + usize::from(separator == '&') > LIMITS.params {
        return Err(TargetError::new(Fault::TooManyParams));
    }
    for (name, param) in params {
        let place = name.as_str();
        if matches!(target, Target::Program { .. }) && place == FRONTEND_PARAM {
            return Err(TargetError::in_param(Fault::ReservedParam, place));
        }
        if !seen.insert(name) {
            return Err(TargetError::in_param(Fault::DuplicateParam, place));
        }
        let parts: Vec<(String, &str)> = match param {
            Param::Text(value) => {
                if value.len() > LIMITS.text_bytes {
                    return Err(TargetError::in_param(Fault::ValueTooLong, place));
                }
                vec![(place.to_owned(), value.as_str())]
            }
            Param::List(list) if list.is_empty() => vec![(format!("{place}{ITEM_MARKER}"), "")],
            Param::List(list) => list
                .items()
                .iter()
                .map(|item| (format!("{place}{ITEM_MARKER}"), item.as_str()))
                .collect(),
        };
        for (key, value) in parts {
            text.push(separator);
            text.push_str(&key);
            text.push('=');
            text.push_str(&percent::encode(value));
            separator = '&';
            if text.len() > LIMITS.target_text_bytes {
                return Err(TargetError::new(Fault::TooLong));
            }
        }
    }
    Ok(text)
}
