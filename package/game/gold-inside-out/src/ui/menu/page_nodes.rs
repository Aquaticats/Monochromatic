//! The markers on the nodes of a menu page.
//!
//! What:
//!     `page_nodes.rs` holds the Bevy marker components that tie a node to the part of a page it shows:
//!     `MenuRoot` for the root of the open page,
//!     `RowMark` and `BarMark` for one row and its bar,
//!     `Slide` for the scrollable list and `Thumb` for the bar that shows how much more of it there is.
//! Why:
//!     The systems that press and draw pages find nodes by these markers and the indices they carry;
//!     the file uses no other menu part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type MenuRoot = Record<string, never>;
//! type RowMark = { row: number };
//! type BarMark = { row: number };
//! type Slide = Record<string, never>;
//! type Thumb = Record<string, never>;
//! ```
/// What:
///     `use super::*;` brings the only name it needs from the parent `src/ui/menu.rs`:
///     `Component`.
/// Why:
///     Each marker derives `Component` so Bevy can store it on a node,
///     and its index field is a plain `usize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Component } from './index';
/// ```
use super::*;

/// What:
///     `struct MenuRoot;` is an empty marker component on the root node of the open menu page.
/// Why:
///     `build` despawns the old page's nodes by this marker before it spawns the next sheet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MenuRoot = Record<string, never>; // marker on the root entity
/// ```
#[derive(Component)]
pub(super) struct MenuRoot;
/// What:
///     `struct RowMark(usize)` is a component on one row of the open page;
///     its field is the index of that row in `Sheet.rows`,
///     counted from the top.
/// Why:
///     `press` finds the row under the mouse,
///     a finger or the gamepad by this index,
///     and `paint` lights the background and edge of the row it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RowMark = { row: number };
/// ```
#[derive(Component)]
pub(super) struct RowMark(/** Index of this row in the page's list from top to bottom. */ pub(super) usize);
/// The bar of a row,
/// for the mouse.
#[derive(Component)]
pub(super) struct BarMark(/** Index of this row's bar in the page's list from top to bottom. */ pub(super) usize);
/// The part of a page that can be dragged up and down.
#[derive(Component)]
pub(super) struct Slide;
/// Shows how much more of the list there is.
#[derive(Component)]
pub(super) struct Thumb;
