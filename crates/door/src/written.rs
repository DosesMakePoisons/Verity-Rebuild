//! The canonical request for a working format's page users. Parsing never opens a file.
//! Used by: hosts sharing the same spelling across transports.

use super::{
    Answer, Capture, DocketUsers, DocketView, Question, ReadError, Replay, Revision, Scope,
};
use std::fmt;
use verity_document::Identity;

const KIND: &str = "read-format-users";
const MAX_BYTES: usize = 67_108_864;

/// Syntax failed before a read. The word borrows untrusted text and needs quoting for display.
/// Used by: adapters distinguishing an unreadable request from a refused operation.
#[derive(Debug, PartialEq, Eq)]
pub struct NotAsked<'a> {
    /// Fixed cause from the Door written grammar.
    pub name: &'static str,
    /// The offending word, or the field name when absent or malformed.
    pub word: &'a str,
}

/// An explicit requested scope and a list of format identities, never a grant.
/// Used by: request writers and readers at the boundary.
#[derive(Debug, PartialEq, Eq)]
pub struct FormatUsers {
    /// Project or one docket. The host chooses which capability is available.
    pub scope: Scope,
    /// In caller order with repetitions, including unused subjects.
    pub formats: Vec<Identity>,
}

impl FormatUsers {
    /// Parse one UTF-8 request with no terminator or surrounding whitespace.
    ///
    /// # Errors
    /// Returns the first syntax error. No document lookup takes place.
    /// Used by: CLI and script adapters.
    pub fn parse(text: &str) -> Result<Self, NotAsked<'_>> {
        if !matches!(text.len(), 0..=MAX_BYTES) {
            return Err(NotAsked {
                name: "request_too_long",
                word: "",
            });
        }
        let (kind, fields) = text.split_once(' ').unwrap_or((text, ""));
        if kind != KIND {
            return Err(NotAsked {
                name: "unknown_kind",
                word: kind,
            });
        }
        let (first, rest) = fields.split_once(' ').unwrap_or((fields, ""));
        let scope = match field(first, "scope")? {
            "project" => Scope::Project,
            number => Scope::Docket(identity(number, "scope")?),
        };
        let list = field(rest, "formats")?;
        let (items, tail) = list
            .strip_prefix('[')
            .and_then(|body| body.split_once(']'))
            .ok_or_else(|| invalid("formats"))?;
        let formats = if items.is_empty() {
            Vec::new()
        } else {
            items
                .split(' ')
                .map(|item| identity(item, "formats"))
                .collect::<Result<_, _>>()?
        };
        if !tail.is_empty() {
            return Err(extra(tail));
        }
        Ok(Self { scope, formats })
    }

    /// Read from an explicitly supplied project capture, retaining the native answer.
    ///
    /// # Errors
    /// A docket request needs a view. Project reads retain all native refusals.
    /// Used by: whole-project callers.
    pub fn in_project<'a>(
        &'a self,
        capture: &'a Capture,
        expected: Revision,
        replay: Replay,
    ) -> Result<Answer<'a>, ReadError> {
        if self.scope != Scope::Project {
            return Err(ReadError::OutsideGrant);
        }
        capture.ask(expected, replay, Question::FormatUsers(&self.formats))
    }

    /// Ask only within the supplied view, including for an empty list.
    ///
    /// # Errors
    /// Returns the same scope and subject refusals as the native view.
    /// Used by: restricted adapters.
    pub fn in_docket<'a>(&'a self, view: &'a DocketView<'_>) -> Result<DocketUsers<'a>, ReadError> {
        view.format_users(self.scope, &self.formats)
    }
}

impl fmt::Display for FormatUsers {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "{KIND} scope=")?;
        match self.scope {
            Scope::Project => output.write_str("project")?,
            Scope::Docket(id) => write!(output, "{}", id.value())?,
        }
        output.write_str(" formats=[")?;
        let mut separator = "";
        for id in &self.formats {
            write!(output, "{separator}{}", id.value())?;
            separator = " ";
        }
        output.write_str("]")
    }
}

/// Validate the name before reading its value. Only the last field may contain spaces.
/// Used by: the two ordered fields of the read.
fn field<'a>(text: &'a str, expected: &'static str) -> Result<&'a str, NotAsked<'a>> {
    if text.is_empty() {
        return Err(NotAsked {
            name: "field_missing",
            word: expected,
        });
    }
    let (word, value) = text.split_once('=').ok_or_else(|| invalid(expected))?;
    if word != expected {
        let name = match word {
            "formats" => "field_out_of_order",
            "scope" => "field_twice",
            _ => "unknown_field",
        };
        return Err(NotAsked { name, word });
    }
    Ok(value)
}

/// Classify trailing fields without accepting an alternative list spelling.
/// Used by: the request reader after the closing bracket.
fn extra(tail: &str) -> NotAsked<'_> {
    let Some((word, _)) = tail.strip_prefix(' ').and_then(|rest| rest.split_once('=')) else {
        return invalid("formats");
    };
    let name = match word {
        "formats" | "scope" => "field_twice",
        _ => "unknown_field",
    };
    NotAsked { name, word }
}

/// Read canonical unsigned digits and leave the identity ceiling to Document.
/// Used by: docket and format subjects.
fn identity<'a>(text: &str, field: &'a str) -> Result<Identity, NotAsked<'a>> {
    if text.starts_with('+') || (text.starts_with('0') && text != "0") {
        return Err(invalid(field));
    }
    text.parse()
        .ok()
        .and_then(Identity::new)
        .ok_or_else(|| invalid(field))
}

/// Report a malformed field without copying list contents.
/// Used by: value readers.
fn invalid(field: &str) -> NotAsked<'_> {
    NotAsked {
        name: "value_not_read",
        word: field,
    }
}
