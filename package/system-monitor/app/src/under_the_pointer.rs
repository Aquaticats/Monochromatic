//! What:
//!     Finds what lies under the pointer:
//!     a gap,
//!     a graph,
//!     or one of its two corners.
//! Why:
//!     A press in the lower left corner selects,
//!     and one in the lower right corner resizes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Under = { kind: 'gap' } | { kind: 'graph' | 'mark' | 'corner'; graph: number };
//! ```

/// The graphs of the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Page } from './page.ts';
/// ```
use crate::page::Page;
/// Places on the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Area, type Spot } from './placing.ts';
/// ```
use crate::placing::{
    Area,
    Spot,
};

/// How large the marks in the two lower corners of a graph are for the pointer.
/// A graph can be 63 dots high,
/// and most of it has to stay for clicking and dragging.
pub const CORNER: f32 = 26.0;

/// What lies under the pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Under {
    /// The space between graphs and after the last one.
    #[default]
    Gap,
    /// A graph.
    Graph(
        /// Its name.
        i32,
    ),
    /// The mark that selects a graph,
    /// in its lower left corner.
    Mark(
        /// The name of the graph.
        i32,
    ),
    /// The corner that resizes a graph,
    /// at its lower right.
    Corner(
        /// The name of the graph.
        i32,
    ),
}

/// The methods of what lies under the pointer.
impl Under {
    /// The graph it belongs to.
    pub fn graph(&self) -> Option<i32> {
        return match self {
            Self::Gap => None,
            Self::Graph(id) | Self::Mark(id) | Self::Corner(id) => Some(*id),
        };
    }
}

/// Finding things on the page.
impl Page {
    /// What lies at a place.
    pub fn under(
        &self,
        spot: Spot,
    ) -> Under {
        for placed in self.places() {
            let area: Area = self.size.area(placed);
            if !area.holds(spot) {
                continue;
            }
            if spot.y < area.y + area.height - CORNER {
                return Under::Graph(placed.id);
            }
            if spot.x < area.x + CORNER {
                return Under::Mark(placed.id);
            }
            if spot.x >= area.x + area.width - CORNER {
                return Under::Corner(placed.id);
            }
            return Under::Graph(placed.id);
        }
        return Under::Gap;
    }
}
