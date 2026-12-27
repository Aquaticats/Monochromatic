//! What:
//!     One graph of the page:
//!     its lines,
//!     its size and everything else a person can set.
//! Why:
//!     The page,
//!     the settings file and the drawing all speak of the same graph.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Graph = { id: number; name: string; lines: string[]; isStacked: boolean; ... };
//! ```

/// How wide a graph is at first,
/// in twelfths of the page.
pub const FIRST_WIDTH: u8 = 2;

/// How high a graph is at first,
/// in twelfths of the page.
pub const FIRST_HEIGHT: u8 = 1;

/// The widest and highest a graph can be:
/// the whole page.
pub const WHOLE_PAGE: u8 = 12;

/// What:
///     One graph of the page.
///     `u8` is a whole number up to 255.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Graph = {
///   id: number; name: string; lines: string[]; merged: Graph[]; isTotal: boolean; isStacked: boolean;
///   width: number; height: number; isHidden: boolean; span?: number;
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    /// The number of the graph while the program runs.
    /// Its position is no such number,
    /// because a person moves graphs around.
    pub id: i32,
    /// What:
    ///     The name of the graph in the settings file,
    ///     like `processor`,
    ///     `processor#2` for a copy or `merged/1`.
    /// Why:
    ///     It is the same after a restart,
    ///     which `id` is not.
    pub name: String,
    /// The keys of its lines,
    /// or none when it is a merged graph.
    /// A graph without lines that was never merged only keeps the place of one whose lines were not found yet,
    /// like those of a disk that is not plugged in.
    pub lines: Vec<String>,
    /// What:
    ///     The graphs it was made of,
    ///     or none when it was never merged.
    /// Why:
    ///     Un-merging gives back the graphs a person merged,
    ///     with everything they had set for each.
    pub merged: Vec<Graph>,
    /// Whether one line with their sum stands for its lines.
    pub is_total: bool,
    /// Whether its lines are drawn on top of each other.
    pub is_stacked: bool,
    /// The width in twelfths of the page.
    pub width: u8,
    /// The least height in twelfths of the page.
    /// A higher neighbour in the same row stretches it.
    pub height: u8,
    /// Whether a person put it away.
    pub is_hidden: bool,
    /// How many seconds it shows,
    /// or `None` for as many as all others.
    pub span: Option<u32>,
}

/// The methods of a graph.
impl Graph {
    /// What:
    ///     The graphs inside of it that hold lines themselves,
    ///     which is only itself when it was never merged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// leaves(): Graph[]
    /// ```
    pub fn leaves(&self) -> Vec<&Self> {
        if self.merged.is_empty() {
            return vec![self];
        }
        return self.merged.iter().flat_map(Self::leaves).collect();
    }

    /// The keys of all its lines,
    /// also of the graphs it was made of.
    pub fn keys(&self) -> Vec<&String> {
        let mut keys: Vec<&String> = Vec::new();
        for leaf in self.leaves() {
            keys.extend(&leaf.lines);
        }
        return keys;
    }
}
