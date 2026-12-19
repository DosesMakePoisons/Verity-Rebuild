//! File hygiene: line endings, file length and leftovers (build guide H9, H12, H13).
//!
//! Used by: `gate.rs`.

use std::fmt;

use crate::walk;

mod code;

const REVIEW_AT: usize = 400;
const EXPLAIN_ABOVE: usize = 500;
/// A larger Rust file needs an independent exception under H9.
/// Used by: the length check and its diagnostic.
pub const MAX_SOURCE_LINES: usize = 700;

pub(crate) const REVIEWS: &str = "docs/H9_REVIEWS.md";

/// Words that must not be left in source. Each is written in two halves so that this file
/// does not find itself.
const LEFTOVERS: &[&str] = &[
    concat!("TO", "DO"),
    concat!("FIX", "ME"),
    concat!("dbg", "!("),
    concat!("todo", "!("),
];

/// A file hygiene violation or a nonblocking length reminder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// The file has Windows line endings (build guide H13).
    CarriageReturn {
        /// The file.
        path: String,
    },
    /// Nonblocking reminder to check cohesion at the H9 review threshold.
    ReviewLength {
        /// Repository-relative path.
        path: String,
        /// Lines with code.
        lines: usize,
    },
    /// A file over the H9 explanation threshold lacks a written reason.
    MissingReason {
        /// Repository-relative path.
        path: String,
        /// Lines with code.
        lines: usize,
    },
    /// A file exceeds `MAX_SOURCE_LINES` without a matching independent review.
    TooLong {
        /// The file.
        path: String,
        /// How many lines it has.
        lines: usize,
    },
    /// A leftover word is in a source file (build guide H12).
    Leftover {
        /// The file.
        path: String,
        /// The line it is on, counting from one.
        line: usize,
        /// The word found.
        word: &'static str,
    },
}

impl fmt::Display for Finding {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CarriageReturn { path } => write!(out, "{path}: Windows line endings (H13)"),
            Self::ReviewLength { path, lines } => write!(
                out,
                "{path}: {lines} code lines. Review whether the file covers one subject (H9)"
            ),
            Self::MissingReason { path, lines } => write!(
                out,
                "{path}: {lines} code lines, over {EXPLAIN_ABOVE}. Split by subject or explain why it belongs together with `// H9 reason: ...` in the header (H9)"
            ),
            Self::TooLong { path, lines } => write!(
                out,
                "{path}: {lines} code lines, over {MAX_SOURCE_LINES}. Split by subject or record an independent exception in {REVIEWS} (H9)"
            ),
            Self::Leftover { path, line, word } => {
                write!(out, "{path}:{line}: leftover `{word}` (H12)")
            }
        }
    }
}

/// Check a single file without any repository exceptions. `ReviewLength` is advisory.
/// Check line endings in every file and length and leftovers in Rust source.
/// Used by: the isolated hygiene cases.
pub fn check_file(path: &str, text: &str) -> Vec<Finding> {
    check_with_reviews(path, text, "")
}

pub(crate) fn check_with_reviews(path: &str, text: &str, reviews: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    if text.contains(char::from(13_u8)) {
        found.push(Finding::CarriageReturn {
            path: path.to_owned(),
        });
    }
    if !walk::is_rust_source(path) {
        return found;
    }
    check_length(path, text, reviews, &mut found);
    for (index, line) in text.lines().enumerate() {
        let number = index.saturating_add(1);
        found.extend(leftovers_in(path, number, line));
    }
    found
}

fn check_length(path: &str, text: &str, reviews: &str, found: &mut Vec<Finding>) {
    let lines = code::lines(text);
    if lines < REVIEW_AT {
        return;
    }
    let path = path.to_owned();
    let missing = lines > EXPLAIN_ABOVE && !has_reason(text);
    let over = lines > MAX_SOURCE_LINES && !approved(reviews, &path, lines);
    if missing {
        found.push(Finding::MissingReason {
            path: path.clone(),
            lines,
        });
    }
    if over {
        found.push(Finding::TooLong { path, lines });
    } else if !missing {
        found.push(Finding::ReviewLength { path, lines });
    }
}

// Only real header comments count. An example inside a test string grants nothing.
fn has_reason(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .take_while(|line| line.is_empty() || line.starts_with("//"))
        .filter_map(|line| line.strip_prefix("// H9 reason:"))
        .any(|why| why.contains(char::is_alphabetic))
}

// A review applies to one path up to its recorded ceiling. The reviewer verifies
// the author, evidence and rationale. Ambiguous duplicate entries grant nothing.
fn approved(reviews: &str, path: &str, lines: usize) -> bool {
    let mut entries = reviews.lines().filter_map(|line| {
        let row = line.trim().strip_prefix('|')?.strip_suffix('|')?;
        let mut fields = row.split('|').map(str::trim);
        (fields.next()? == path).then_some(fields)
    });
    let Some(entry) = entries.next() else {
        return false;
    };
    let fields = entry.collect::<Vec<_>>();
    let [ceiling, author, reviewer, evidence] = fields.as_slice() else {
        return false;
    };
    entries.next().is_none()
        && ceiling.parse::<usize>().is_ok_and(|limit| lines <= limit)
        && [author, reviewer, evidence]
            .iter()
            .all(|s| s.contains(char::is_alphanumeric))
        && !author.eq_ignore_ascii_case(reviewer)
}

fn leftovers_in(path: &str, line: usize, text: &str) -> Vec<Finding> {
    LEFTOVERS
        .iter()
        .filter(|word| text.contains(**word))
        .map(|word| Finding::Leftover {
            path: path.to_owned(),
            line,
            word,
        })
        .collect()
}
