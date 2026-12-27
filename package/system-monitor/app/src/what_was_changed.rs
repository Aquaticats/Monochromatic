//! What:
//!     What a person changed on the page,
//!     and nothing else.
//! Why:
//!     This is all the settings file says about graphs.
//!     A graph nobody touched is not in it,
//!     so it follows when a new version of the program arranges the page better.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Changes = { order: string[]; hidden: string[]; shown: string[]; graphs: [string, GraphChanges][] };
//! ```

/// What:
///     What was changed about one graph.
///     `Option` is a value or `None`,
///     and `None` stands for "as at the first start".
///     `#[derive(Default)]` makes the value in which nothing was changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GraphChanges = { madeOf: string[]; isSplit: boolean; width?: number; height?: number; ... };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphChanges {
    /// The names of the graphs that were merged into this one,
    /// or none when it is no merged graph.
    pub made_of: Vec<String>,
    /// Whether each of its lines has a graph of its own in its place.
    pub is_split: bool,
    /// The width in twelfths of the page.
    pub width: Option<u8>,
    /// The height in twelfths of the page.
    pub height: Option<u8>,
    /// Whether its lines are drawn on top of each other.
    pub is_stacked: Option<bool>,
    /// Whether one line with their sum stands for its lines.
    pub is_total: Option<bool>,
    /// How many seconds it shows.
    pub span: Option<u32>,
}

/// What:
///     Everything that was changed about graphs.
/// Why:
///     `graphs` is a list and no `HashMap`,
///     because the file keeps the order in which a person wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Changes = { order: string[]; hidden: string[]; shown: string[]; graphs: [string, GraphChanges][] };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// The graphs that come first.
    /// All others follow in their usual order.
    pub order: Vec<String>,
    /// The graphs that were put away.
    pub hidden: Vec<String>,
    /// The graphs that start hidden and were brought back.
    pub shown: Vec<String>,
    /// What was changed about single graphs,
    /// by their names.
    pub graphs: Vec<(String, GraphChanges)>,
}
