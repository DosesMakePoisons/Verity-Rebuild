//! Shape integration cases share one test binary to avoid repeated linking during fault planting.
//! Used by: cargo test.

#[path = "cases/exact_angles.rs"]
mod exact_angles;
#[path = "cases/geometry.rs"]
mod geometry;
#[path = "cases/paths.rs"]
mod paths;
#[path = "cases/placement.rs"]
mod placement;
#[path = "cases/reverse.rs"]
mod reverse;
#[path = "cases/wrap.rs"]
mod wrap;
