//! The one error type of the gate program.
//!
//! Used by: every other file in this crate.

use std::fmt;

/// Why the gate program could not do its work.
///
/// A check that *fails* is not an error: it is the gate's answer. These are the cases where
/// the gate could not reach an answer at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateError {
    /// A file or folder could not be read or written.
    Io {
        /// The path that was being read or written.
        path: String,
        /// What the system said went wrong.
        cause: String,
    },
    /// The program was not started in the repository's top folder.
    NotAtRoot,
    /// The command line was not understood.
    Usage,
}

impl fmt::Display for GateError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, cause } => write!(out, "could not use {path}: {cause}"),
            Self::NotAtRoot => write!(out, "start this in the repository's top folder"),
            Self::Usage => write!(out, "usage: cargo xtask maps | gate quick|full|deep"),
        }
    }
}

impl std::error::Error for GateError {}
