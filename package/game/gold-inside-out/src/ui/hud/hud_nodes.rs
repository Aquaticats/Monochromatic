//! The types that name each node of the HUD and each text slot.
//!
//! What:
//!     `hud_nodes.rs` holds every Bevy component type that marks one instrument node,
//!     the `Word` enum that names the piece of text an entity shows,
//!     the `Bar` and `Lines` enums,
//!     the constants `FOE_MARKS` and `WORKS` that size and colour map symbols,
//!     and the `HudRoot`,
//!     `AirOnly`,
//!     `SparesPlate`,
//!     `WreckBar`,
//!     `SpeedBar`,
//!     `LevelLine` and `ValleyMap` markers.
//! Why:
//!     Every later HUD part and the startup system name these types,
//!     so they live together in one file that uses no other part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type HudRoot = {};
//! type Word = { kind: string; slot?: number };
//! type Bar = { kind: 'Hull' | 'Fuel' | 'Ammo'; slot: number };
//! // Each node type is a marker component or a small record; the file holds no functions.
//! ```

/// What:
///     `use super::*;` brings every name that `src/ui/hud.rs` holds or imports:
///     the parent `ui` module's colours and `words`,
///     `plate`,
///     `icon`,
///     `track` and `write` helpers,
///     the names it takes from `crate::game`,
///     `crate::tuning` and `crate::world`,
///     Bevy's prelude,
///     and the HUD node types and sibling parts that `hud.rs` passes on.
/// Why:
///     This file needs no import list of its own;
///     the parent already names every type and helper the instruments share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // See the import block at the top of src/ui/hud.rs.
/// ```
use super::*;

/// What:
///     `HudRoot` is an empty marker component on the root node that holds every instrument.
/// Why:
///     `show_hide` finds that node by this marker and hides the whole HUD on the title and end screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HudRoot = Record<string, never>; // marker on the root entity
/// ```
#[derive(Component)]
pub(super) struct HudRoot;
/// Your planes and the side view:
/// hidden while the shop may stand in the same place.
#[derive(Component)]
pub(super) struct AirOnly;
/// What:
///     `Word` is the component that names which piece of HUD text an entity shows.
///     Its variants cover the gold number,
///     the wreck and pad lines,
///     the per-card texts,
///     the spares label,
///     the speed and height numbers,
///     the news line and the tip line.
/// Why:
///     One text update system can find each text entity by its `Word` and write only the changing value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Word = { kind: 'Gold' | 'Wrecks' | 'Pads' | 'Spares' | 'Key' | 'Speed' | 'Height' | 'News' | 'Tip' }
///   | { kind: 'Name' | 'Weapon' | 'Ammo' | 'Bombs'; plane: number };
/// ```
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Word {
    /// The player's gold on hand,
    /// shown with a coin icon.
    Gold,
    /// How many goal buildings are wrecked,
    /// or that all are wrecked and the player must land.
    Wrecks,
    /// How many pads can still be used.
    Pads,
    /// The kind name of the plane in card slot `i`.
    Name(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize),
    /// The weapon name and total upgrade steps plus one of the plane in card slot `i`.
    Weapon(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize),
    /// The shots left on the plane in card slot `i`.
    Ammo(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize),
    /// The bombs left on the plane in card slot `i`.
    Bombs(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize),
    /// The Spares label on the plate of planes that wait on the ground.
    Spares,
    /// The key or button hint for the second plane,
    /// or the word Parked when that plane is far ahead on the ground.
    Key,
    /// The plane's speed in the side view.
    Speed,
    /// The plane's height over the ground in the side view.
    Height,
    /// The line of news at the top of the screen.
    News,
    /// The one short piece of advice at the bottom.
    Tip,
}
/// What:
///     `Card` is an empty marker with the card slot index of one plane card node.
/// Why:
///     `cards` shows or hides each card according to how many planes are in the sorted list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Card = { slot: number };
/// ```
#[derive(Component)]
pub(super) struct Card(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ pub(super) usize);
/// What:
///     `CardIcon` marks the picture node on the card of slot `i`.
/// Why:
///     `cards` swaps that picture when the plane in the slot changes kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CardIcon = { slot: number };
/// ```
#[derive(Component)]
pub(super) struct CardIcon(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ pub(super) usize);
/// What:
///     `Bar` marks a coloured gauge bar and says which quantity it shows:
///     hull,
///     fuel or ammo,
///     together with the card slot `i` of its plane.
/// Why:
///     `cards` sets each bar's width to the remaining share and picks its colour from the same share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bar = { kind: 'Hull' | 'Fuel' | 'Ammo'; slot: number };
/// ```
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Bar {
    /// Share of the plane's full hull that remains.
    Hull(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize),
    /// Share of the plane's full fuel that remains.
    Fuel(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize),
    /// Share of the plane's full shots that remains.
    Ammo(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize),
}
/// The gauge for the shots of a plane.
/// A plane that fires none has more room for its fuel.
#[derive(Component)]
pub(super) struct ShotsOf(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ pub(super) usize);
/// What:
///     `SparesPlate` is an empty marker on the plate that holds the spare plane icons.
/// Why:
///     `cards` hides that plate while no plane waits on the ground.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SparesPlate = Record<string, never>;
/// ```
#[derive(Component)]
pub(super) struct SparesPlate;
/// What:
///     `SpareIcon` marks one spare plane icon and holds its index in the hangar list.
/// Why:
///     `cards` shows the icons that match the spares on the ground and sets each picture to that plane kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpareIcon = { spare: number };
/// ```
#[derive(Component)]
pub(super) struct SpareIcon(/** Index in the hangar list of planes waiting on the ground. */ pub(super) usize);
/// What:
///     `WreckBar` is an empty marker on the progress bar of wrecked goal buildings.
/// Why:
///     `purse` sets its width to the wrecked share and turns it teal once the goal is met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WreckBar = Record<string, never>;
/// ```
#[derive(Component)]
pub(super) struct WreckBar;
/// What:
///     `SpeedBar` is an empty marker on the movable bar of the speed gauge.
/// Why:
///     `side_view` places its left edge at zero speed and makes it reach the current speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeedBar = Record<string, never>;
/// ```
#[derive(Component)]
pub(super) struct SpeedBar;
/// What:
///     `Column` marks one ground column of the side view and holds its index along the way ahead.
/// Why:
///     `side_view` gives each column the height and colour of its slice of terrain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Column = { index: number };
/// ```
#[derive(Component)]
pub(super) struct Column(/** Index of the column along the way ahead from the far left to the far right. */ pub(super) usize);
/// What:
///     `LevelLine` is an empty marker on the line in the side view that stands for the plane's height.
/// Why:
///     `side_view` moves that line up and down as the plane climbs or dives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LevelLine = Record<string, never>;
/// ```
#[derive(Component)]
pub(super) struct LevelLine;
/// What:
///     `ValleyMap` is an empty marker on the image node that shows the valley in a top-down view.
/// Why:
///     It names that map node among the HUD nodes,
///     so any system that needs the map node can find it by marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ValleyMap = Record<string, never>;
/// ```
#[derive(Component)]
pub(super) struct ValleyMap;
/// A dot on the map for one of the enemy's machines.
#[derive(Component)]
pub(super) struct FoeMark(/** Index in the fixed pool of map dots. */ pub(super) usize);
/// What:
///     `FOE_MARKS` is the number of dots reserved on the map for the enemy's moving machines.
/// Why:
///     A fixed pool is created once with the map and reused as machines appear and fall,
///     so the map needs no spawning during a flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOE_MARKS = 90;
/// ```
pub(super) const FOE_MARKS: usize = 90;
/// Factories on the map.
pub(super) const WORKS: Color = Color::srgb(1.0, 0.50, 0.08);
/// What:
///     `SiteMark` marks the map symbol of one building site and holds its index in the terrain site list.
/// Why:
///     `valley` recolours each symbol as its building stands,
///     falls or is a pad that is open,
///     taken or used up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SiteMark = { site: number };
/// ```
#[derive(Component)]
pub(super) struct SiteMark(/** Index in the terrain's list of building sites. */ pub(super) usize);
/// What:
///     `PlaneMark` marks the map icon of one of your planes and holds its slot in the sorted plane list.
/// Why:
///     `valley` moves each icon to the plane's place on the map and shows the plane's kind as a top view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaneMark = { slot: number };
/// ```
#[derive(Component)]
pub(super) struct PlaneMark(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ pub(super) usize);
/// What:
///     `NewsPlate` is an empty marker on the plate behind the news line.
/// Why:
///     `hear` shows or hides that plate and fades its dark background with the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NewsPlate = Record<string, never>;
/// ```
#[derive(Component)]
pub(super) struct NewsPlate;
/// What:
///     `TipPlate` is an empty marker on the plate behind the advice line.
/// Why:
///     `tips` shows that plate only while there is advice to give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TipPlate = Record<string, never>;
/// ```
#[derive(Component)]
pub(super) struct TipPlate;
/// Where news and advice stand:
/// on a touched screen,
/// clear of the buttons and of the shop.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Lines {
    /// The news line at the top of the screen.
    News,
    /// The advice line at the bottom of the screen.
    Tip,
}
