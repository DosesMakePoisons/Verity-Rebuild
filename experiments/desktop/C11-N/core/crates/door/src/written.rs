//! The canonical request for a working format's page users. Parsing never opens a file.
//! Used by: hosts sharing the same spelling across transports.

use super::{
    Answer, Capture, DocketUsers, DocketView, Question, ReadError, Replay, Revision, Scope,
};
use std::fmt::{self, Write};
use verity_document::Identity;

pub(super) const KIND: &str = "read-format-users";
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
    scope: Scope,
    /// In caller order with repetitions, including unused subjects.
    formats: Vec<Identity>,
}

impl FormatUsers {
    /// Check the exact canonical size without materializing the text.
    ///
    /// # Errors
    /// Refuses a spelling that the reader could not accept within its byte limit.
    /// Used by: adapters composing a written request from typed subjects.
    pub fn new(scope: Scope, formats: Vec<Identity>) -> Result<Self, NotAsked<'static>> {
        let request = Self { scope, formats };
        write!(Budget(MAX_BYTES), "{request}").map_err(|_| too_long())?;
        Ok(request)
    }

    /// Scope requested by the sender, independent of the host's grant.
    /// Used by: hosts routing the request to an authorized reader.
    pub fn scope(&self) -> Scope {
        self.scope
    }

    /// Original subjects, including repetitions.
    /// Used by: callers checking the parsed selection.
    pub fn formats(&self) -> &[Identity] {
        &self.formats
    }

    /// Parse one UTF-8 request with no terminator or surrounding whitespace.
    ///
    /// # Errors
    /// Returns the first syntax error. No document lookup takes place.
    /// Used by: CLI and script adapters.
    pub fn parse(text: &str) -> Result<Self, NotAsked<'_>> {
        if !matches!(text.len(), 0..=MAX_BYTES) {
            return Err(too_long());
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
        capture.ask(
            expected,
            replay,
            self.project_question(super::Projection::Rows)?,
        )
    }

    /// Enforce scope before making either project query, including on an empty selection.
    /// Used by: typed requests and the batch reader.
    pub(super) fn project_question(
        &self,
        projection: super::Projection,
    ) -> Result<Question<'_>, ReadError> {
        if self.scope != Scope::Project {
            return Err(ReadError::OutsideGrant);
        }
        Ok(match projection {
            super::Projection::Rows => Question::FormatUsers(&self.formats),
            super::Projection::Count => Question::CountFormatUsers(&self.formats),
        })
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

/// Count the writer's real output, so the size rule cannot drift from its spelling.
/// Used by: typed request construction.
struct Budget(usize);

impl Write for Budget {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0 = self.0.checked_sub(text.len()).ok_or(fmt::Error)?;
        Ok(())
    }
}

/// The limit applies before individual words are considered.
/// Used by: the reader and the writer.
fn too_long() -> NotAsked<'static> {
    NotAsked {
        name: "request_too_long",
        word: "",
    }
}

/// Stop at the first separator even when a later field has an equals sign.
/// Used by: required and extra fields.
fn split_name(text: &str) -> (&str, &str) {
    text.split_at(text.find([' ', '=']).unwrap_or(text.len()))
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
    let (word, rest) = split_name(text);
    if word != expected {
        let name = match word {
            "formats" => "field_out_of_order",
            "scope" => "field_twice",
            _ => "unknown_field",
        };
        return Err(NotAsked { name, word });
    }
    rest.strip_prefix('=').ok_or_else(|| invalid(expected))
}

/// Classify trailing fields without accepting an alternative list spelling.
/// Used by: the request reader after the closing bracket.
fn extra(tail: &str) -> NotAsked<'_> {
    let Some(rest) = tail.strip_prefix(' ') else {
        return invalid("formats");
    };
    let (word, _) = split_name(rest);
    let name = match word {
        "" => return invalid("formats"),
        "formats" | "scope" => "field_twice",
        _ => "unknown_field",
    };
    NotAsked { name, word }
}

/// Read canonical unsigned digits and leave the identity ceiling to Document.
/// Used by: docket and format subjects.
fn identity<'a>(text: &'a str, field: &'a str) -> Result<Identity, NotAsked<'a>> {
    if let Some((line, item)) = text.strip_prefix("made:").and_then(|s| s.split_once(':'))
        && [line, item]
            .iter()
            .all(|n| !n.is_empty() && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(NotAsked {
            name: "made_not_earlier",
            word: text,
        });
    }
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
