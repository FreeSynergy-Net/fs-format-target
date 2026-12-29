//! Why a target text is refused, and where.
//!
//! Pattern: Value Object - a closed list of faults, each with the failing parameter when there is one.

use std::fmt;

use fs_core_command::{FormatName, Refusal, RefusalCode};
use fs_core_format::one_line;

/// The longest piece of an offending parameter name kept in a refusal, in bytes.
const PLACE_MAX: usize = 64;

/// The place a target text is wrong at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fault {
    /// The text is longer than the bound.
    TooLong,
    /// The text does not start with `fs:`.
    NotCommand,
    /// The text has none of the four forms.
    Form,
    /// The module is not a checked name.
    Module,
    /// The word is not a checked name.
    Word,
    /// The object kind is not a checked name.
    Kind,
    /// The object id is not a lower-case hyphenated UUIDv7.
    ObjectId,
    /// The program is not a checked name.
    Program,
    /// The frontend is not a checked name.
    Frontend,
    /// The workflow is not a checked name.
    Workflow,
    /// A `?` with nothing behind it.
    EmptyQuery,
    /// A part of the query is empty or has no `=`.
    QueryPart,
    /// A param name is not a checked name.
    ParamName,
    /// A param name appears twice.
    DuplicateParam,
    /// More params than the bound.
    TooManyParams,
    /// A value is longer than the bound.
    ValueTooLong,
    /// A `%` is not followed by two hexadecimal digits.
    Encoding,
    /// A raw character that must be percent-encoded.
    RawCharacter,
    /// A decoded value is not UTF-8.
    NotText,
    /// A param of this name cannot be written for this target (`frontend` on a program).
    ReservedParam,
    /// One name is given both as a text (`name=`) and as a list (`name.item=`).
    ParamKindMixed,
    /// A list item is empty, or the empty marker stands next to other items.
    ListItemEmpty,
    /// A list has more items than the bound.
    TooManyListItems,
    /// A list item is longer than the bound.
    ListItemTooLong,
    /// The items of a list together are longer than the bound.
    ListTooLong,
    /// The command crate refused the list for a reason this format does not know yet.
    ListRefused,
}

impl Fault {
    /// The failing place in words.
    #[must_use]
    pub const fn place(self) -> &'static str {
        match self {
            Self::TooLong => "target text too long",
            Self::NotCommand => "not an fs: text",
            Self::Form => "no known target form",
            Self::Module => "module name",
            Self::Word => "word name",
            Self::Kind => "object kind",
            Self::ObjectId => "object id",
            Self::Program => "program name",
            Self::Frontend => "frontend name",
            Self::Workflow => "workflow name",
            Self::EmptyQuery => "empty parameter list",
            Self::QueryPart => "parameter without name or =",
            Self::ParamName => "parameter name",
            Self::DuplicateParam => "parameter given twice",
            Self::TooManyParams => "too many parameters",
            Self::ValueTooLong => "parameter value too long",
            Self::Encoding => "bad percent-encoding",
            Self::RawCharacter => "character that must be percent-encoded",
            Self::NotText => "parameter value is not UTF-8",
            Self::ReservedParam => "parameter name reserved by the target",
            Self::ParamKindMixed => "parameter given as a text and as a list",
            Self::ListItemEmpty => "empty list item",
            Self::TooManyListItems => "too many list items",
            Self::ListItemTooLong => "list item too long",
            Self::ListTooLong => "list items too long together",
            Self::ListRefused => "list refused",
        }
    }
}

/// A refused target text: the fault and, where it applies, the parameter it happened in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetError {
    fault: Fault,
    param: Option<String>,
}

impl TargetError {
    /// A fault outside the parameters.
    #[must_use]
    pub const fn new(fault: Fault) -> Self {
        Self { fault, param: None }
    }

    /// A fault inside the parameter `name`; a long name is cut for the message.
    #[must_use]
    pub fn in_param(fault: Fault, name: &str) -> Self {
        let cut = name
            .char_indices()
            .map(|(at, c)| at + c.len_utf8())
            .take_while(|end| *end <= PLACE_MAX)
            .last()
            .unwrap_or(0);
        Self {
            fault,
            param: Some(name[..cut].to_owned()),
        }
    }

    /// The fault.
    #[must_use]
    pub const fn fault(&self) -> Fault {
        self.fault
    }

    /// The parameter it failed in, when there is one.
    #[must_use]
    pub fn param(&self) -> Option<&str> {
        self.param.as_deref()
    }

    /// The refusal `<format>-syntax` with the failing place as its detail.
    #[must_use]
    pub fn refusal(&self, format: &FormatName) -> Refusal {
        Refusal {
            code: RefusalCode::FormatSyntax(format.clone()),
            detail: Some(self.to_string()),
        }
    }
}

impl fmt::Display for TargetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.fault.place())?;
        match &self.param {
            Some(name) => write!(f, " (parameter `{}`)", one_line(name)),
            None => Ok(()),
        }
    }
}

impl std::error::Error for TargetError {}
