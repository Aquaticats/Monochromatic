//! The flight instruments.
//!
//! What:
//!     The instruments drawn over the picture during a flight.
//!     They show your planes and the side view,
//!     gold and buildings,
//!     the valley from above,
//!     news and advice.
//! Why:
//!     A player needs to read fuel,
//!     hull,
//!     shots,
//!     bombs,
//!     speed,
//!     height and the state of the valley while flying,
//!     and is taught the keys there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hud: build the HUD widgets once, then refresh them every frame from the game state.
//! ```
//!
//! The parts under `src/ui/hud/`,
//! each built on the ones before it:
//! `hud_nodes.rs` holds the node types and text slots every part names;
//! `news_line.rs` holds the news line and the room it and the advice need;
//! `plane_cards.rs` holds the plane cards,
//! sorted order,
//! spares and gauge bars;
//! `side_view.rs` holds the ground profile,
//! height line and speed bar;
//! `valley_map.rs` holds the map picture,
//! symbols,
//! plane icons and enemy dots;
//! `advice_line.rs` holds the advice line that reads the news;
//! `gold_popups.rs` holds the floating gold texts;
//! `purse.rs` holds the gold number,
//! wreck bar and pad line;
//! `show_hide.rs` holds showing and hiding the instruments;
//! `hud_tree.rs` holds the startup system that spawns every node of the HUD.

/// What:
///     `mod hud_nodes;` declares the HUD part `hud_nodes.rs` under `src/ui/hud/`.
/// Why:
///     The component types,
///     text slots and small enums that name every HUD node.
mod hud_nodes;
/// What:
///     `mod news_line;` declares the HUD part `news_line.rs` under `src/ui/hud/`.
/// Why:
///     The news line,
///     its queue,
///     and the room the news and advice lines need.
mod news_line;
/// What:
///     `mod plane_cards;` declares the HUD part `plane_cards.rs` under `src/ui/hud/`.
/// Why:
///     The plane cards,
///     spare icons and gauge bars,
///     and the order the planes are shown in.
mod plane_cards;
/// What:
///     `mod side_view;` declares the HUD part `side_view.rs` under `src/ui/hud/`.
/// Why:
///     The side view:
///     the ground ahead,
///     the height line and the speed bar.
mod side_view;
/// What:
///     `mod valley_map;` declares the HUD part `valley_map.rs` under `src/ui/hud/`.
/// Why:
///     The valley map,
///     its picture,
///     its building symbols and the dots of moving things.
mod valley_map;
/// What:
///     `mod advice_line;` declares the HUD part `advice_line.rs` under `src/ui/hud/`.
/// Why:
///     The one short piece of advice at the bottom of the screen.
mod advice_line;
/// What:
///     `mod gold_popups;` declares the HUD part `gold_popups.rs` under `src/ui/hud/`.
/// Why:
///     The floating "+gold" texts that rise where a payout happened.
mod gold_popups;
/// What:
///     `mod purse;` declares the HUD part `purse.rs` under `src/ui/hud/`.
/// Why:
///     The gold number,
///     the wrecked-building bar and the line of open pads.
mod purse;
/// What:
///     `mod show_hide;` declares the HUD part `show_hide.rs` under `src/ui/hud/`.
/// Why:
///     Showing and hiding the instruments with the game mode.
mod show_hide;
/// What:
///     `mod hud_tree;` declares the HUD part `hud_tree.rs` under `src/ui/hud/`.
/// Why:
///     The startup system that builds the HUD tree.
mod hud_tree;

/// What:
///     `use super::*;` brings every name of the parent `ui` module,
///     which is `src/ui/mod.rs`.
///     That holds the shared UI colours `CREAM`,
///     `DIM`,
///     `GOLD`,
///     `TEAL`,
///     `ROSE` and `INK`,
///     the helper functions `words`,
///     `plate`,
///     `icon`,
///     `track` and `write`,
///     the `Icons` and `Pic` types,
///     and the names imported there from Bevy's prelude.
/// Why:
///     The HUD matches the menus and the shop because all three use the same palette and helpers.
///     A glob import keeps the instrument code from repeating those long import lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ui from './index';
/// import type { Icons, Pic } from '../render';
/// ```
use super::*;
/// What:
///     `Foe` is the Bevy component that holds one enemy machine's state:
///     its kind,
///     hull,
///     position,
///     aim and the rest of what the rules track for it.
/// Why:
///     The map needs only the kind and the body position of each machine,
///     so `foe_marks` reads this component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Foe } from '../game/foes';
/// ```
use crate::game::foes::Foe;
/// What:
///     Four names about your planes come from `src/game/planes.rs`:
///     `Plane` is the Bevy component with one plane's state,
///     `Status` says whether it is flying,
///     parked on a pad or lost,
///     `Load` is a record of whole hull,
///     fuel,
///     ammo and bomb counts,
///     and `full_hull` returns the hull a plane kind has with its hull upgrades.
/// Why:
///     The cards read hull and status,
///     the gauges compare against the most a plane can carry,
///     and the card text names a plane by its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Load, Plane, Status, fullHull } from '../game/planes';
/// ```
use crate::game::planes::{Load, Plane, Status, full_hull};
/// What:
///     `Order` is the message enum of what the player chooses in the shop:
///     buy an offer,
///     load a plane,
///     gild a plane,
///     take off or swap to the other plane.
/// Why:
///     The advice system notices `Order::FlyOther` so its swap tip counts a swap done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Order } from '../game/shop';
/// ```
use crate::game::shop::Order;
/// What:
///     `Sites` is the Bevy resource that holds the live state of every building site:
///     its hull,
///     fall and whether a pad is still open for landing.
/// Why:
///     The gold and pad panel asks how many pads are open and compares that with the planes in the air.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from '../game/sites';
/// ```
use crate::game::sites::Sites;
/// What:
///     `use crate::game::*;` brings the shared rule types from `src/game/mod.rs`:
///     the resources `Mode`,
///     `Pilot`,
///     `Scroll`,
///     `Wallet`,
///     `Upgrades`,
///     `Goals`,
///     `Hangar` and `Stage`,
///     the `Body` component,
///     and the message enums `Fx`,
///     with its `Short` warning kinds.
/// Why:
///     The HUD reads those resources and messages directly,
///     so it shows what the rules already decided and changes nothing itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '../game';
/// ```
use crate::game::*;
/// What:
///     `Hand` is the resource that says which controls the player is using:
///     keys and mouse,
///     a gamepad,
///     or a touch screen.
/// Why:
///     The advice text names the matching keys,
///     and the layout leaves room around the phone controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Hand } from '../input';
/// ```
use crate::input::Hand;
/// What:
///     `Auto` is a Bevy resource holding one Boolean:
///     true when the computer flies your plane too.
/// Why:
///     The advice line then tells the player which key or button takes the stick back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Auto } from '../settings';
/// ```
use crate::settings::Auto;
/// What:
///     `plane_pic` maps a plane kind to the `Pic` name of its side picture,
///     the one used for a card or a plane seen from the side.
/// Why:
///     A card shows the side picture of whichever plane fills its slot,
///     so `cards` asks for the picture by kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planePic } from '../show';
/// ```
use crate::show::plane_pic;
/// What:
///     `t` is the game's tuning module `src/tuning.rs`,
///     renamed to a short alias.
///     It holds every number worth changing:
///     distances in game units (a plane is 15 units wide),
///     times in seconds,
///     and speeds in units per second.
/// Why:
///     The instruments share those limits,
///     such as the fastest and slowest speed,
///     the low-shots share and which buildings count toward the goal,
///     rather than repeating numbers of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `Built` is another name for the `Kind` enum of buildings in `src/world/buildings.rs`.
///     Its variants name every building kind,
///     including `Pad` and the factory kinds.
/// Why:
///     `Kind` is used here only to ask what stands on the land,
///     and the alias makes `Built::Pad` read as a building test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
/// What:
///     Four names describe the land in `src/world/terrain.rs`:
///     `Terrain` is the height map resource,
///     `MAP_W` is its width in cells,
///     `WATER` is the height of the water surface in game units,
///     and `SUN` is the light direction for the map picture.
/// Why:
///     The valley picture samples the height map and colours water,
///     and the side view reads the ground heights and water level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAP_W, SUN, Terrain, WATER } from '../world/terrain';
/// ```
use crate::world::terrain::{MAP_W, SUN, Terrain, WATER};
/// What:
///     `RenderAssetUsages` is a set of bit flags that says which worlds keep an asset:
///     the main world,
///     the render world,
///     or both.
/// Why:
///     The valley map is a GPU texture only,
///     so the image asks for `RENDER_WORLD` and need not stay on the processor side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // enum AssetUsage { RenderWorld, MainWorld }
/// ```
use bevy::asset::RenderAssetUsages;
/// What:
///     Three types describe a GPU picture to Bevy:
///     `Extent3d` is its width,
///     height and depth in pixels,
///     `TextureDimension` says whether it is a 2D or 3D texture,
///     and `TextureFormat::Rgba8UnormSrgb` is four 8-bit channels with sRGB colour.
/// Why:
///     `valley_picture` builds one RGBA image from the height map and hands these details to `Image::new`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Extent3d = { width: number; height: number; depthOrArrayLayers: number };
/// type TextureDimension = 'D2' | 'D3';
/// type TextureFormat = 'Rgba8UnormSrgb';
/// ```
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// What:
///     `use hud_nodes::*;` brings every component type and small enum of `src/ui/hud/hud_nodes.rs` into this module:
///     `HudRoot`,
///     `AirOnly`,
///     `Word`,
///     `Card`,
///     `CardIcon`,
///     `Bar`,
///     `ShotsOf`,
///     `SparesPlate`,
///     `SpareIcon`,
///     `WreckBar`,
///     `SpeedBar`,
///     `Column`,
///     `LevelLine`,
///     `ValleyMap`,
///     `FoeMark`,
///     `SiteMark`,
///     `PlaneMark`,
///     `NewsPlate`,
///     `TipPlate`,
///     `Lines`,
///     `FOE_MARKS` and `WORKS`.
/// Why:
///     Every instrument part names those types,
///     and each part's `use super::*;` finds them here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/hud_nodes';
/// ```
use hud_nodes::*;
/// What:
///     `use news_line::*;` brings the `News` resource,
///     `hear` and `make_room` from `src/ui/hud/news_line.rs`.
/// Why:
///     `plug` adds `News`,
///     chains `hear` and `make_room`,
///     and `advice_line` reads `News` through `super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/news_line';
/// ```
use news_line::*;
/// What:
///     `use plane_cards::*;` brings `sorted`,
///     `no_shots` and `cards` from `src/ui/hud/plane_cards.rs`.
/// Why:
///     `plug` chains `cards` and `no_shots`,
///     and the side view,
///     map and advice parts sort planes with `sorted`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/plane_cards';
/// ```
use plane_cards::*;
/// What:
///     `use side_view::*;` brings the side view constants `SIDE_FROM`,
///     `SIDE_TO`,
///     `SIDE_W`,
///     `SIDE_H`,
///     `SIDE_TOP` and `COLUMNS`,
///     and the `side_view` system,
///     from `src/ui/hud/side_view.rs`.
/// Why:
///     `plug` chains `side_view`,
///     and `hud_tree` builds the side view nodes from those constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/side_view';
/// ```
use side_view::*;
/// What:
///     `use valley_map::*;` brings `MAP_WIDE`,
///     `MAP_TALL`,
///     `on_map`,
///     `valley_picture`,
///     `valley` and `foe_marks` from `src/ui/hud/valley_map.rs`.
/// Why:
///     `plug` chains `valley` and `foe_marks`,
///     and `hud_tree` places the map symbols and picture with the map size,
///     `on_map` and `valley_picture`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/valley_map';
/// ```
use valley_map::*;
/// What:
///     `use advice_line::*;` brings the `tips` system from `src/ui/hud/advice_line.rs`.
/// Why:
///     `plug` chains `tips` in the HUD update systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/advice_line';
/// ```
use advice_line::*;
/// What:
///     `use gold_popups::*;` brings the `pops` system from `src/ui/hud/gold_popups.rs`.
/// Why:
///     `plug` chains `pops` in the HUD update systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/gold_popups';
/// ```
use gold_popups::*;
/// What:
///     `use purse::*;` brings the `purse` system from `src/ui/hud/purse.rs`.
/// Why:
///     `plug` chains `purse` in the HUD update systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/purse';
/// ```
use purse::*;
/// What:
///     `use show_hide::*;` brings the `show_hide` system from `src/ui/hud/show_hide.rs`.
/// Why:
///     `plug` chains `show_hide` in the HUD update systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/show_hide';
/// ```
use show_hide::*;
/// What:
///     `use hud_tree::*;` brings the `build` startup system from `src/ui/hud/hud_tree.rs`.
/// Why:
///     `plug` registers `build` as a startup system that runs after `crate::render::setup`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './hud/hud_tree';
/// ```
use hud_tree::*;

/// What:
///     `plug` registers the HUD with a Bevy app.
///     It adds the `News` resource,
///     one startup system `build` that runs after `crate::render::setup`,
///     and a chain of update systems that refresh the instruments every frame.
/// Why:
///     The game needs one place that attaches all HUD systems,
///     and the chain fixes their order so each frame draws from the current state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   app.resource(News);
///   app.startup(build, { after: renderSetup });
///   app.update([showHide, makeRoom, hear, cards, noShots, purse, sideView, valley, foeMarks, pops, tips]);
/// }
/// ```
pub fn plug(app: &mut App) {
    app.init_resource::<News>()
        .add_systems(Startup, build.after(crate::render::setup))
        .add_systems(Update, (show_hide, make_room, hear, cards, no_shots, purse, side_view, valley, foe_marks, pops, tips).chain());
}
