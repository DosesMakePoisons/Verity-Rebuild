//! Numbers: the whole numbers every other part of Verity is built on (build guide, section
//! 4, rules N1 to N8).
//!
//! It holds lengths, counts of child steps, unrounded counts, ratios, decimals, angles and
//! skews, the badness of a line and the sharing of a length by weights, and the named
//! rounding that every loss of value goes through, the rounding from a double's bits among
//! them. Everything here is worked in whole numbers: no double type comes in, goes out or
//! is used inside. Every operation is worked from its inputs alone; the part keeps no
//! state.
//!
//! A `saturating_` method is used in two kinds of place, and in neither does it ever clamp.
//! One is an operation that cannot refuse, such as a change of sign: a bound written beside
//! the step shows it cannot reach a limit, and an operation with no `Result` has nowhere
//! honest to send a failure. The other is a product or a sum that fits by the types of its
//! two numbers alone (`wide_product`, `places_sum`). Everywhere else a step that a bound
//! shows cannot fail is still checked, and its failure is the refusal `working_fault`
//! (ruling C16).
//!
//! It uses no other part and no outside code (build guide H8, H14).
//!
//! Used by: Document, Record, Shapes, Studio, Text Seam, the breaker, the stand-in and the
//! desktop host directly, and Door in tests.

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
#![deny(clippy::let_underscore_must_use)]

pub mod angle;
pub mod child_steps;
pub mod decimal;
pub mod double;
pub mod length;
pub mod line;
pub mod measure;
pub mod quarter_turn;
pub mod ratio;
pub mod refusal;
pub mod rounding;
pub mod skew;
pub mod unrounded;

mod bits;
mod fraction;
mod grid;
mod working;
