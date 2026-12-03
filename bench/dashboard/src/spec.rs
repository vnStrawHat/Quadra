//! The spec of the dashboard (specs/14, "A dashboard that grows"): the benchmark's own, which
//! gives every measure, colour, text and number, so that the app here draws what the others do.

mod colors;
mod data;
mod geometry;
// The benchmark's code is kept as it is written there.
#[allow(clippy::unnecessary_sort_by)]
mod orders;

pub use colors::*;
pub use data::*;
pub use geometry::*;
pub use orders::*;
