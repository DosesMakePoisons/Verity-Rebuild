//! The search: the fixed part that walks a paragraph's break points, asks the scheme its
//! questions and counts the work (the brief, section 6; the task list, section 4.4). It holds
//! the two ways of searching, the walk they share and the measuring of a line.
//!
//! Used by: `lib.rs`, `set.rs`.

pub(crate) mod first_fit;
pub(crate) mod line;
pub(crate) mod walk;
pub(crate) mod whole_paragraph;
