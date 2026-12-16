//! The gate program for the Verity rebuild.
//!
//! It holds the checks a change must pass before it is committed: layout, lints, which part
//! may use which, file hygiene, and whether the saved maps are up to date. The rules it
//! enforces are in `docs/BUILD_GUIDE.md` (sections 9, 19, 21 and 22) and
//! `docs/CODE_STANDARD.md`.
//!
//! Used by: `main.rs`, and the test cases in `tests/cases.rs`.

pub mod budget;
pub mod error;
pub mod exemptions;
pub mod faults;
pub mod gate;
pub mod hook;
pub mod hygiene;
pub mod manifest;
pub mod maps;
pub mod parts;
pub mod proofs;
pub mod report;
pub mod steps;
pub mod walk;
