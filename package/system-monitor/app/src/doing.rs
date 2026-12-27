//! What:
//!     What the pointer is in the middle of:
//!     nothing,
//!     a click that may become a drag,
//!     a box,
//!     moving or resizing.
//! Why:
//!     A button that goes up means something else in each of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Doing = { kind: 'nothing' } | { kind: 'boxing'; from: Spot; to: Spot; earlier: Set<number> } | ...;
//! ```

/// A place on the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Spot } from './placing.ts';
/// ```
use crate::placing::Spot;
/// What:
///     `HashSet` remembers which numbers it holds,
///     like a `Set`.
/// Why:
///     A box adds to what was selected before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<number>()`.
/// ```
use std::collections::HashSet;

/// What:
///     What the pointer is in the middle of.
///     Each case carries what it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Doing =
///   | { kind: 'nothing' }
///   | { kind: 'pressed'; at: Spot; id: number; isOnlyThis: boolean; isMark: boolean }
///   | { kind: 'boxing'; from: Spot; to: Spot; earlier: Set<number> }
///   | { kind: 'moving'; at: Spot }
///   | { kind: 'resizing'; id: number; size: [number, number] };
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Doing {
    /// Nothing.
    #[default]
    Nothing,
    /// A button went down on a graph and nothing was dragged yet.
    Pressed {
        /// Where.
        at: Spot,
        /// On which graph.
        id: i32,
        /// Whether letting go here leaves only this graph selected.
        /// A graph out of several was pressed:
        /// the person wants to drag all of them,
        /// or means only this one.
        is_only_this: bool,
        /// Whether the mark was pressed,
        /// which changed the selection at once.
        /// Letting go elsewhere takes that back.
        is_mark: bool,
    },
    /// A box is being drawn.
    Boxing {
        /// Where it started.
        from: Spot,
        /// Where the pointer is.
        to: Spot,
        /// What was selected before.
        earlier: HashSet<i32>,
    },
    /// The selected graphs are being moved.
    Moving {
        /// Where the pointer is.
        at: Spot,
        /// Whether nothing was selected before,
        /// so nothing is afterwards either.
        is_selected_for_this: bool,
    },
    /// The selected graphs are being resized.
    Resizing {
        /// The graph whose corner is dragged.
        id: i32,
        /// Its size in twelfths if it were let go now.
        size: (u8, u8),
        /// Whether nothing was selected before,
        /// so nothing is afterwards either.
        is_selected_for_this: bool,
    },
}
