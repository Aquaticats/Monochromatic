//! The pages,
//! the rows on them,
//! and the text a sheet holds.
//!
//! What:
//!     `pages_and_rows.rs` holds the `Page` enum of menu pages,
//!     the `Act` enum of what picking a row does,
//!     the `Row` struct with its builder methods,
//!     the `Side` enum of where a panel stands,
//!     the `Sheet` struct that is everything one page shows,
//!     and the small helpers `pads`,
//!     `clock`,
//!     `pinned` and `side_of` that write or judge a sheet.
//! Why:
//!     Every later menu part builds,
//!     reads or draws a sheet;
//!     keeping these types in one place lets them agree on one shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Page = 'Title' | 'Pause' | 'Shop' | 'Won' | 'Lost' | 'Keys' | 'Settings' |
//!   'Gear' | { weapon: Kind } | 'Planes' | 'Gold';
//! type Act = { kind: 'Start' } | { kind: 'Open'; page: Page } | ...;
//! type Row = { act: Act; name: string; note: string; right: string; /* ... */ };
//! type Side = 'Left' | 'Middle' | 'Right';
//! type Sheet = { page: Page; title: string; rows: Row[]; /* ... */ };
//! ```
/// What:
///     `use super::*;` brings every name that `src/ui/menu.rs` holds or imports:
///     the parent `ui` module's colours and its `words`,
///     `plate`,
///     `icon`,
///     `track` and `write` helpers,
///     the names taken from `crate::game`,
///     `crate::render`,
///     `crate::settings`,
///     `crate::show`,
///     `crate::tuning` and Bevy,
///     and the menu types and sibling parts that `menu.rs` passes on.
/// Why:
///     This file needs no import list of its own;
///     the parent already names every type and helper the menu pages share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // See the import block at the top of src/ui/menu.rs.
/// ```
use super::*;

/// What:
///     `enum Page` names which page of the menu is open.
///     A page is a short list of rows worked with keys,
///     a gamepad,
///     the mouse or a finger.
/// Why:
///     `turn` opens the page of the game mode,
///     `press` and `act` open and close pages from rows,
///     `sheet_of` builds a page's sheet from it,
///     and `build` draws the sheet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Page = 'Title' | 'Pause' | 'Shop' | 'Won' | 'Lost' | 'Keys' | 'Settings'
///   | 'Gear' | 'Planes' | 'Gold' | { weapon: Kind };
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Page {
    /// The title screen:
    /// fly,
    /// keys,
    /// settings and quit.
    Title,
    /// The pause screen over a flight.
    Pause,
    /// The shop on a pad:
    /// planes,
    /// loads,
    /// gear and gold paint.
    Shop,
    /// The screen after the valley is broken and a plane has landed.
    Won,
    /// The screen when no plane is left to fly.
    Lost,
    /// The controls as a table of keys,
    /// gamepad buttons and touch gestures.
    Keys,
    /// Picture settings and the computer flying.
    Settings,
    /// Better gear,
    /// from the shop.
    Gear,
    /// The weapon of one kind of plane,
    /// from there.
    Weapon(/** The plane kind whose weapon page to open. */ Kind),
    /// More planes,
    /// from the shop.
    Planes,
    /// Gold paint,
    /// from the shop.
    Gold,
}
/// What:
///     `enum Act` is one choice the player made on a page,
///     such as starting,
///     going on,
///     opening a page,
///     sending a shop order or changing a setting.
///     Some variants carry the row or direction that tells them apart.
/// Why:
///     `press` only records an action and `act` carries it out on the world,
///     so the keys,
///     gamepad,
///     mouse and finger all go through the same code path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Act = { kind: 'Start' } | { kind: 'GoOn' } | { kind: 'Open'; page: Page }
///   | { kind: 'Order'; order: Order } | { kind: 'Part'; who: number; part: number } | ...;
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Act {
    /// Start or restart a flight.
    Start,
    /// Close the pause page and fly on.
    GoOn,
    /// Open a page on top of the open pages.
    Open(/** The page to put on top of the open pages. */ Page),
    /// Close the top page and go back.
    Back,
    /// Go back to the title screen.
    ToTitle,
    /// Ask the application to quit.
    Quit,
    /// Send one shop order to the rules.
    Order(/** The shop order to send to the rules. */ Order),
    /// Who flies:
    /// goes round for one plane.
    Role(/** Slot of this plane in the sorted plane list. */ usize),
    /// One part of the load of one plane:
    /// fuel,
    /// shots,
    /// bombs or repairs.
    Part(/** Slot of the plane in the sorted plane list. */ usize, /** Index of the part in `PARTS`. */ usize),
    /// Buy the loads and go,
    /// with the plane on the pad or with the other one.
    Leave(/** True to fly the plane that is already in the air. */ bool),
    /// Switch the computer flying on or off.
    Auto,
    /// Step through the land-detail sizes.
    Size,
    /// Step through the water reflection settings.
    Reflections,
    /// Switch smooth edges on or off.
    Smooth,
    /// Switch steady ground on or off.
    Steady,
    /// Step through the glow settings.
    Glow,
    /// Switch full screen on or off.
    Full,
}
/// What:
///     `struct Row` is one row of a page:
///     the action it performs,
///     its name and note,
///     its price or setting text,
///     whether a coin stands before that text,
///     the upgrade steps done out of all,
///     its picture,
///     its bar shares,
///     whether it is open and whether it has room above it.
/// Why:
///     `sheet_of` writes the rows of a page,
///     `build` draws each row from these fields,
///     and `press` reads the action back when the row is picked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Row = { act: Act; name: string; note: string; right: string; coin: boolean;
///   steps: [number, number] | undefined; pic: Picture | undefined;
///   bar: [number, number] | undefined; open: boolean; gap: boolean };
/// ```
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Row {
    /// The action this row performs when it is picked.
    pub(super) act: Act,
    /// The label of the row,
    /// shown in cream or dim when the row is closed.
    pub(super) name: String,
    /// The second line under the name,
    /// empty when the row has none.
    pub(super) note: String,
    /// A price,
    /// a setting or nothing.
    pub(super) right: String,
    /// Whether a coin icon stands before the price or setting text.
    pub(super) coin: bool,
    /// Steps taken,
    /// and how many there are.
    pub(super) steps: Option<(usize, usize)>,
    /// The side picture shown before the name,
    /// if the row has one.
    pub(super) pic: Option<Pic>,
    /// What is on board and what it will be,
    /// as shares of what fits.
    pub(super) bar: Option<(f32, f32)>,
    /// Whether the row can be used;
    /// a closed row is drawn dim and has no price in gold.
    pub(super) open: bool,
    /// Room above,
    /// to set a group apart.
    pub(super) gap: bool,
}
/// What:
///     `impl Row` holds the builder methods that set one field of a row and hand the row back.
/// Why:
///     `sheet_of` writes each row as one expression that starts at `Row::new` and adds what the row needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Row { new(act: Act, name: string): Row; note(text: string): Row; right(text: string): Row; gap(): Row; }
/// ```
impl Row {
    /// What:
    ///     `fn new(act: Act, name: impl Into<String>) -> Self` makes a row for `act` with that label,
    ///     an empty note and right text,
    ///     no coin,
    ///     steps,
    ///     picture or bar,
    ///     `open` true and `gap` false.
    /// Why:
    ///     `sheet_of` starts every row here and adds the few fields the row needs on top.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newRow(act: Act, name: string): Row;
    /// ```
    pub(super) fn new(act: Act, name: impl Into<String>) -> Self {
        Row { act, name: name.into(), note: String::new(), right: String::new(), coin: false, steps: None, pic: None, bar: None, open: true, gap: false }
    }
    /// What:
    ///     `fn note(mut self, s: impl Into<String>) -> Self` sets the note line under the name and returns the row.
    /// Why:
    ///     It lets `sheet_of` chain the note onto a new row without a separate statement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function withNote(row: Row, s: string): Row;
    /// ```
    pub(super) fn note(mut self, s: impl Into<String>) -> Self {
        self.note = s.into();
        self
    }
    /// What:
    ///     `fn right(mut self, s: impl Into<String>) -> Self` sets the right-hand price or setting text and returns the row.
    /// Why:
    ///     It lets `sheet_of` chain the price or setting onto a new row without a separate statement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function withRight(row: Row, s: string): Row;
    /// ```
    pub(super) fn right(mut self, s: impl Into<String>) -> Self {
        self.right = s.into();
        self
    }
    /// What:
    ///     `fn gap(mut self) -> Self` sets `gap` so the row starts a group with room above it,
    ///     and returns the row.
    /// Why:
    ///     `sheet_of` sets it on the first row of a group of offers or settings.
    ///     It lets `sheet_of` chain the gap onto a new row without a separate statement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function withGap(row: Row): Row;
    /// ```
    pub(super) fn gap(mut self) -> Self {
        self.gap = true;
        self
    }
}

/// What:
///     `enum Side` names which side of the screen a page panel stands on.
/// Why:
///     `sheet_of` picks the side away from the pad,
///     and `build` aligns the panel to it,
///     so the panel never covers the pad and the plane on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Side = 'Left' | 'Middle' | 'Right';
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Side {
    /// The panel stands on the left of the screen.
    Left,
    /// The panel stands in the middle over a dark backdrop.
    Middle,
    /// The panel stands on the right of the screen.
    Right,
}
/// Everything a page shows.
/// The page is built again only when this changes.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Sheet {
    /// The page this sheet was built for.
    pub(super) page: Page,
    /// The heading at the top of the page.
    pub(super) title: String,
    /// The one sentence under the heading,
    /// empty when the page has none.
    pub(super) line: String,
    /// Rows of up to three strings shown above the rows,
    /// such as keys or totals.
    pub(super) facts: Vec<[String; 3]>,
    /// The pickable rows of the page from top to bottom.
    pub(super) rows: Vec<Row>,
    /// The sentence under the facts,
    /// empty when the page has none.
    pub(super) foot: String,
    /// Which side of the screen the panel stands on.
    pub(super) side: Side,
    /// Lower rows,
    /// so that many planes fit.
    pub(super) tight: bool,
    /// Rows as high as a finger is wide.
    /// What does not fit is dragged into view.
    pub(super) touch: bool,
}
/// How many pads.
pub(super) fn pads(n: usize) -> String {
    if n == 1 { "1 pad is".into() } else { format!("{n} pads are") }
}
/// What:
///     `fn clock(s: f32) -> String` turns a number of seconds into minutes and two-digit seconds,
///     such as `1:05`.
/// Why:
///     The pause,
///     won and lost pages show the flight time in this form,
///     and `sheet_of` builds those rows with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clock(seconds: number): string; // `${Math.floor(seconds / 60)}:${pad2(seconds % 60)}`
/// ```
pub(super) fn clock(s: f32) -> String {
    format!("{}:{:02}", s as u32 / 60, s as u32 % 60)
}
/// On a touched page these stay below the list,
/// always in reach.
pub(super) fn pinned(r: &Row) -> bool {
    matches!(r.act, Act::Back | Act::Leave(_))
}
/// Panels stand where the pad is not.
pub(super) fn side_of(planes: &[(Entity, Plane, Vec3)]) -> Side {
    if planes.iter().any(|x| x.1.lead && x.2.x > 0.0) { Side::Left } else { Side::Right }
}
