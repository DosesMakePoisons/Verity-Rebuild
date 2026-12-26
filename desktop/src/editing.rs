//! Editing decisions shared by input routes and presentation.
pub(crate) mod acceptance;
#[cfg(test)]
mod acceptance_tests;
pub(crate) mod completion;
pub(crate) mod docket;
pub(crate) mod gesture;
#[cfg(test)]
pub(crate) mod interruption;
#[cfg(test)]
mod ownership;
pub(crate) mod pending;
pub(crate) mod permission;
#[cfg(test)]
pub(crate) mod recovery_model;
#[cfg(test)]
mod recovery_tests;
#[cfg(test)]
mod tests;
