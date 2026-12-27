//! What:
//!     The names of the settings,
//!     as they stand in the file.
//! Why:
//!     One file reads them and another one writes them,
//!     and the two must never disagree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const SPAN = 'span_seconds';
//! ```

/// How many seconds graphs show.
/// The same word is used for all graphs and for a single one.
pub const SPAN: &str = "span_seconds";

/// How used space is shown.
pub const USED_SPACE: &str = "used_space";

/// Used space as a share of the whole.
pub const PERCENT: &str = "percent";

/// Used space in bytes.
pub const AMOUNT: &str = "amount";

/// The graphs that come first.
pub const ORDER: &str = "order";

/// The graphs that were put away.
pub const HIDDEN: &str = "hidden";

/// The graphs that start hidden and were brought back.
pub const SHOWN: &str = "shown";

/// What was changed about single graphs.
pub const GRAPHS: &str = "graphs";

/// The names of the graphs in a merged one.
pub const MADE_OF: &str = "made_of";

/// Whether each line of a graph has a graph of its own.
pub const SPLIT: &str = "split";

/// The width of a graph.
pub const WIDTH: &str = "width_twelfths";

/// The height of a graph.
pub const HEIGHT: &str = "height_twelfths";

/// Whether lines are drawn on top of each other.
pub const STACKED: &str = "stacked";

/// Whether one line with their sum stands for the lines.
pub const TOTAL: &str = "total";

/// What:
///     The settings in the order in which new ones are written.
///     `&[&str]` is a list that is part of the program.
pub const ALL_SETTINGS: &[&str] = &[SPAN, USED_SPACE, ORDER, HIDDEN, SHOWN, GRAPHS];

/// What can be said about one graph,
/// in the order in which it is written.
pub const ALL_ABOUT_A_GRAPH: &[&str] = &[MADE_OF, SPLIT, WIDTH, HEIGHT, STACKED, TOTAL, SPAN];
