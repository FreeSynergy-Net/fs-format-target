//! The query of a target text: `name=value` parts joined by `&`; a list is the same name with the marker `.item` once per item.
//!
//! Pattern: Interpreter - one pass over the parts, each checked on its own, the bounds held as it goes; the list items of
//! one name are gathered, then checked once by the list type of the command crate.

use std::collections::HashMap;

use fs_core_command::{CommandError, LIMITS, Param, ParamList, ParamName};

use super::{Fault, TargetError, percent};

/// The marker that turns a name into one item of a list parameter.
pub(crate) const ITEM_MARKER: &str = ".item";

/// What was gathered under one name before it becomes a [`Param`].
enum Gathered {
    Text(String),
    List(Vec<String>),
}

/// The params of a query, in the order of their first part.
pub(crate) fn parse(query: &str) -> Result<Vec<(ParamName, Param)>, TargetError> {
    if query.is_empty() {
        return Err(TargetError::new(Fault::EmptyQuery));
    }
    let mut order: Vec<ParamName> = Vec::new();
    let mut gathered: HashMap<ParamName, Gathered> = HashMap::new();
    for part in query.split('&') {
        let (name_text, value_text) = part
            .split_once('=')
            .filter(|(name, _)| !name.is_empty())
            .ok_or_else(|| TargetError::in_param(Fault::QueryPart, part))?;
        let (base, is_item) = match name_text.strip_suffix(ITEM_MARKER) {
            Some(base) => (base, true),
            None => (name_text, false),
        };
        let name = ParamName::parse(base)
            .map_err(|_| TargetError::in_param(Fault::ParamName, name_text))?;
        let value = percent::decode(value_text).map_err(|f| TargetError::in_param(f, name_text))?;
        if value.len()
            > if is_item {
                LIMITS.item_bytes
            } else {
                LIMITS.text_bytes
            }
        {
            let fault = if is_item {
                Fault::ListItemTooLong
            } else {
                Fault::ValueTooLong
            };
            return Err(TargetError::in_param(fault, name_text));
        }
        match (gathered.get_mut(&name), is_item) {
            (None, _) => {
                if order.len() == LIMITS.params {
                    return Err(TargetError::new(Fault::TooManyParams));
                }
                order.push(name.clone());
                let first = if is_item {
                    Gathered::List(vec![value])
                } else {
                    Gathered::Text(value)
                };
                gathered.insert(name, first);
            }
            (Some(Gathered::List(items)), true) => items.push(value),
            (Some(Gathered::Text(_)), false) => {
                return Err(TargetError::in_param(Fault::DuplicateParam, name_text));
            }
            (Some(_), _) => return Err(TargetError::in_param(Fault::ParamKindMixed, base)),
        }
    }
    order
        .into_iter()
        .map(|name| {
            let param = match gathered.remove(&name) {
                Some(Gathered::List(items)) => list(items, name.as_str())?,
                Some(Gathered::Text(text)) => Param::Text(text),
                None => unreachable!("every name in the order was gathered"),
            };
            Ok((name, param))
        })
        .collect()
}

/// One list: a single empty item is the empty list, an empty item next to others is refused; the rest is the list type's.
fn list(mut items: Vec<String>, name: &str) -> Result<Param, TargetError> {
    if items.len() == 1 && items[0].is_empty() {
        items.clear();
    }
    ParamList::new(items).map(Param::List).map_err(|error| {
        let fault = match error {
            CommandError::TooManyListItems => Fault::TooManyListItems,
            CommandError::ListItemTooLong => Fault::ListItemTooLong,
            CommandError::ListTooLong => Fault::ListTooLong,
            CommandError::ListItemEmpty => Fault::ListItemEmpty,
            CommandError::NotText => Fault::NotText,
            // The command crate may name a new list refusal later; it is still a refused list, never a text fault.
            _ => Fault::ListRefused,
        };
        TargetError::in_param(fault, name)
    })
}
