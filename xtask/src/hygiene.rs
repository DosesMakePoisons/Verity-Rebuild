//! File hygiene: line endings, file length and leftovers (build guide H9, H12, H13).
//!
//! Used by: `gate.rs`.

use std::fmt;

use crate::walk;

/// The most lines a source file may have (build guide H9 — raised from 400 to 750 to avoid artificial module fragmentation).
pub const MAX_SOURCE_LINES: usize = 750;

/// Words that must not be left in source. Each is written in two halves so that this file
/// does not find itself.
const LEFTOVERS: &[&str] = &[
    concat!("TO", "DO"),
    concat!("FIX", "ME"),
    concat!("dbg", "!("),
    concat!("todo", "!("),
];

/// One thing wrong with one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// The file has Windows line endings (build guide H13).
    CarriageReturn {
        /// The file.
        path: String,
    },
    /// A source file is longer than `MAX_SOURCE_LINES` (build guide H9).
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
            Self::TooLong { path, lines } => {
                write!(out, "{path}: {lines} lines, over {MAX_SOURCE_LINES} (H9)")
            }
            Self::Leftover { path, line, word } => {
                write!(out, "{path}:{line}: leftover `{word}` (H12)")
            }
        }
    }
}

/// Checks one file's text. Line endings are checked in every file; length and leftovers
/// only in Rust source.
pub fn check_file(path: &str, text: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    if text.contains(char::from(13_u8)) {
        found.push(Finding::CarriageReturn {
            path: path.to_owned(),
        });
    }
    if !walk::is_rust_source(path) {
        return found;
    }
    let lines = text.lines().count();
    if lines > MAX_SOURCE_LINES {
        found.push(Finding::TooLong {
            path: path.to_owned(),
            lines,
        });
    }
    for (index, line) in text.lines().enumerate() {
        let number = index.saturating_add(1);
        found.extend(leftovers_in(path, number, line));
    }
    found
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
