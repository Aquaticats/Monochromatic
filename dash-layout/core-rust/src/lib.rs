//! What:
//!     Lays out the dashes of a line so that no peak and no valley falls into a gap.
//! Why:
//!     Dashes are usually counted along a line whatever they hit.
//!     On a graph with sharp peaks a good part of the peaks is then in a gap,
//!     and a peak is what a person looks for.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `place_and_pattern.rs`:
//!   points,
//!   and what dashes look like
//! - `a_stretch.rs`:
//!   the gaps between one turn of the line and the next
//! - `dashed_line.rs`:
//!   a line that grows on the right
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { type Gap } from './a_stretch.ts';
//! export { DashedLine, Pen, TURN } from './dashed_line.ts';
//! export { type Pattern, type Place } from './place_and_pattern.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

// `mod name;` pulls the file `name.rs` into the crate; without it the file is not compiled.
/// The gaps of one stretch.
mod a_stretch;
/// A line that grows on the right.
mod dashed_line;
/// Points and patterns.
mod place_and_pattern;

// `pub use` hands an item on under this crate's own name, like `export { ... } from`.
/// A gap in the ink.
pub use crate::a_stretch::Gap;
/// The line and the pen that draws it.
pub use crate::dashed_line::{
    DashedLine,
    Pen,
    TURN,
};
/// Points and patterns.
pub use crate::place_and_pattern::{
    Pattern,
    Place,
};
