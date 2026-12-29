//! Reading a target text into the target and its params.
//!
//! Pattern: Interpreter - the head chooses one of four forms, each form is checked by the names of the shared types.

use fs_core_command::{FrontendName, LIMITS, Param, ParamName, Target, WorkflowName};
use fs_core_value::ObjectId;
use fs_core_value::{CheckedName, KindName, ModuleName, ProgramName};
use fs_format_synonyms::command_word;

use super::{Fault, SCHEME, TargetError, query};

/// What a target text gives: the target and the params that are not part of the target itself.
pub type Parsed = (Target, Vec<(ParamName, Param)>);

/// The name of the program param that selects the frontend.
pub(crate) const FRONTEND_PARAM: &str = "frontend";

/// Read `text` (`fs:...`) into its target and params, in the order written.
///
/// Any other scheme is refused with [`Fault::NotCommand`]; whether it is an ordinary link is for the caller. The
/// `frontend` param of a program is part of the target, not of the params.
///
/// # Errors
/// A [`TargetError`] naming the failing place: a bound, a form, a name, an id, the query or an encoding.
pub fn parse(text: &str) -> Result<Parsed, TargetError> {
    if text.len() > LIMITS.target_text_bytes {
        return Err(TargetError::new(Fault::TooLong));
    }
    let rest = text
        .strip_prefix(SCHEME)
        .ok_or_else(|| TargetError::new(Fault::NotCommand))?;
    let (head, query_text) = match rest.split_once('?') {
        Some((head, query_text)) => (head, Some(query_text)),
        None => (rest, None),
    };
    let mut params = query_text
        .map(query::parse)
        .transpose()?
        .unwrap_or_default();
    let parts: Vec<&str> = head.split('/').collect();
    let target = match parts.as_slice() {
        ["object", kind, id] => object(kind, id)?,
        ["program", name] => program(name, &mut params)?,
        ["workflow", name] => Target::Workflow {
            name: WorkflowName::parse(name).map_err(|_| TargetError::new(Fault::Workflow))?,
        },
        [word] => word_target(word)?,
        _ => return Err(TargetError::new(Fault::Form)),
    };
    Ok((target, params))
}

fn word_target(text: &str) -> Result<Target, TargetError> {
    let (module, word) = text
        .split_once('.')
        .ok_or_else(|| TargetError::new(Fault::Form))?;
    Ok(Target::Word {
        module: ModuleName::parse(module).map_err(|_| TargetError::new(Fault::Module))?,
        word: command_word(word).ok_or_else(|| TargetError::new(Fault::Word))?,
    })
}

fn object(kind: &str, id: &str) -> Result<Target, TargetError> {
    let parsed = id
        .parse::<ObjectId>()
        .ok()
        .filter(|parsed| parsed.to_string() == id)
        .ok_or_else(|| TargetError::new(Fault::ObjectId))?;
    Ok(Target::Object {
        kind: KindName::parse(kind).map_err(|_| TargetError::new(Fault::Kind))?,
        id: parsed,
    })
}

fn program(name: &str, params: &mut Vec<(ParamName, Param)>) -> Result<Target, TargetError> {
    let frontend = match params
        .iter()
        .position(|(n, _)| n.as_str() == FRONTEND_PARAM)
    {
        Some(at) => {
            let (_, value) = params.remove(at);
            let Param::Text(value) = value else {
                return Err(TargetError::in_param(Fault::Frontend, FRONTEND_PARAM));
            };
            Some(
                FrontendName::parse(&value)
                    .map_err(|_| TargetError::in_param(Fault::Frontend, FRONTEND_PARAM))?,
            )
        }
        None => None,
    };
    Ok(Target::Program {
        name: ProgramName::parse(name).map_err(|_| TargetError::new(Fault::Program))?,
        frontend,
    })
}
