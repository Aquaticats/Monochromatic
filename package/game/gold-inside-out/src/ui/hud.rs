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
struct HudRoot;
/// Your planes and the side view:
/// hidden while the shop may stand in the same place.
#[derive(Component)]
struct AirOnly;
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
enum Word {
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
struct Card(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize);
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
struct CardIcon(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize);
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
enum Bar {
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
struct ShotsOf(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize);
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
struct SparesPlate;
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
struct SpareIcon(/** Index in the hangar list of planes waiting on the ground. */ usize);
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
struct WreckBar;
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
struct SpeedBar;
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
struct Column(/** Index of the column along the way ahead from the far left to the far right. */ usize);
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
struct LevelLine;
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
struct ValleyMap;
/// A dot on the map for one of the enemy's machines.
#[derive(Component)]
struct FoeMark(/** Index in the fixed pool of map dots. */ usize);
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
const FOE_MARKS: usize = 90;
/// Factories on the map.
const WORKS: Color = Color::srgb(1.0, 0.50, 0.08);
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
struct SiteMark(/** Index in the terrain's list of building sites. */ usize);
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
struct PlaneMark(/** Card slot in the sorted plane list where slot zero is the plane you fly. */ usize);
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
struct NewsPlate;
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
struct TipPlate;
/// Where news and advice stand:
/// on a touched screen,
/// clear of the buttons and of the shop.
#[derive(Component, Clone, Copy, PartialEq)]
enum Lines {
    /// The news line at the top of the screen.
    News,
    /// The advice line at the bottom of the screen.
    Tip,
}
/// What:
///     `make_room` moves the news and advice lines to suit the controls in use and the current mode.
///     On a touched screen the news line sits 74 pixels from the top instead of 14,
///     and during the shop the advice line moves left of the shop panel with 40 pixels of padding.
///     On a touched screen outside the shop the advice line has 280 pixels of horizontal padding,
///     while a desktop screen has none.
/// Why:
///     The touch controls live at the screen edges,
///     and the shop covers the middle,
///     so news and advice must not hide under them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeRoom(hand: Hand, mode: Mode, lines: Query<[Lines, Node]>): void {
///   for (const [line, node] of lines) { ... }
/// }
/// ```
fn make_room(hand: Res<Hand>, mode: Res<State<Mode>>, mut lines: Query<(&Lines, &mut Node)>) {
    let touch = *hand == Hand::Touch;
    for (l, mut n) in &mut lines {
        let mut to = n.clone();
        match l {
            Lines::News => to.top = px(if touch { 74 } else { 14 }),
            Lines::Tip => {
                let aside = touch && *mode.get() == Mode::Shop;
                to.justify_content = if aside { JustifyContent::FlexStart } else { JustifyContent::Center };
                to.padding = if aside { UiRect::left(px(40)) } else { UiRect::horizontal(px(if touch { 280 } else { 0 })) };
            }
        }
        n.set_if_neq(to);
    }
}

/// What:
///     `SIDE_FROM` is how far behind the plane,
///     in game units,
///     the side view starts.
/// Why:
///     It lets the plane's own height line stand a little in from the left edge of the side view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_FROM = -26.0;
/// ```
const SIDE_FROM: f32 = -26.0;
/// What:
///     `SIDE_TO` is how far ahead of the plane,
///     in game units,
///     the side view reaches.
/// Why:
///     The side view shows the ground the plane is about to meet,
///     far enough ahead to plan a climb or dive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_TO = 190.0;
/// ```
const SIDE_TO: f32 = 190.0;
/// What:
///     `SIDE_W` is the width of the side view box in pixels.
/// Why:
///     The side view panel and its contents share one width so the height numbers sit over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_W = 250.0;
/// ```
const SIDE_W: f32 = 250.0;
/// What:
///     `SIDE_H` is the height of the ground area of the side view in pixels.
/// Why:
///     Ground heights are mapped into this height so the profile fits the panel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_H = 78.0;
/// ```
const SIDE_H: f32 = 78.0;
/// What:
///     `SIDE_TOP` is the height in game units that fills the side view from bottom to top.
/// Why:
///     It is a little higher than the highest a plane can fly,
///     so the top of the side view still has room over a plane at the ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_TOP = 62.0;
/// ```
const SIDE_TOP: f32 = 62.0;
/// What:
///     `COLUMNS` is the number of terrain columns drawn across the side view.
/// Why:
///     One narrow bar per column can follow the ground profile closely enough without drawing a curve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COLUMNS = 78;
/// ```
const COLUMNS: usize = 78;
/// What:
///     `MAP_WIDE` is the width of the valley map on the HUD in pixels.
/// Why:
///     The map plate and the map picture share this width,
///     and the map picture is drawn twice as wide in image pixels for sharpness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAP_WIDE = 46.0;
/// ```
const MAP_WIDE: f32 = 46.0;
/// What:
///     `MAP_TALL` is the height of the valley map on the HUD in pixels.
/// Why:
///     The map plate and the map picture share this height,
///     and the map picture is drawn twice as tall in image pixels for sharpness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAP_TALL = 310.0;
/// ```
const MAP_TALL: f32 = 310.0;

/// What:
///     `build` is the startup system that creates the whole HUD hierarchy.
///     It makes the root node,
///     two plane cards with their pictures,
///     gauges and texts,
///     the spares plate,
///     the side view with its terrain columns and speed bar,
///     the gold and wreck panel,
///     the valley map with its building symbols,
///     enemy dots and plane icons,
///     and the news and advice plates.
///     The lead plane card is 268 pixels wide with a 58 pixel picture,
///     and the second card is 226 pixels wide with a 42 pixel picture.
/// Why:
///     Every instrument exists once in the UI tree,
///     so the update systems only change values each frame.
///     The map picture is added to the image assets and referenced by its handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function build(commands: Commands, icons: Icons, terrain: Terrain, stage: Stage, images: Assets<Image>): void {
///   commands.spawn(HudRoot).withChildren(...);
/// }
/// ```
fn build(mut commands: Commands, icons: Res<Icons>, terrain: Res<Terrain>, stage: Res<crate::game::Stage>, mut images: ResMut<Assets<Image>>) {
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    commands.spawn((HudRoot, Node { width: percent(100), height: percent(100), ..abs.clone() })).with_children(|p| {
        // Your planes.
        p.spawn((AirOnly, Node { left: px(20), top: px(18), flex_direction: FlexDirection::Column, row_gap: px(8), ..abs.clone() })).with_children(|p| {
            for i in 0..2 {
                let big = i == 0;
                p.spawn((Card(i), plate(Node { width: px(if big { 268 } else { 226 }), padding: UiRect::axes(px(10), px(7)), column_gap: px(10), align_items: AlignItems::Center, ..default() }, INK))).with_children(|p| {
                    p.spawn((CardIcon(i), icon(&icons, Pic::Kestrel, if big { 58.0 } else { 42.0 })));
                    p.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, row_gap: px(4), ..default() }).with_children(|p| {
                        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, ..default() }).with_children(|p| {
                            p.spawn((Word::Name(i), words("Kestrel", if big { 19.0 } else { 15.0 }, CREAM)));
                            if big {
                                p.spawn((Word::Weapon(i), words("", 12.0, DIM)));
                            } else {
                                p.spawn((Word::Key, words("", 12.0, TEAL)));
                            }
                        });
                        p.spawn(track(percent(100), if big { 9.0 } else { 6.0 })).with_children(|p| {
                            p.spawn((Bar::Hull(i), Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(TEAL)));
                        });
                        // Fuel and shots, side by side, and the bombs left.
                        let small = if big { 12.0 } else { 11.0 };
                        p.spawn(Node { align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|p| {
                            for (k, name) in ["Fuel", "Shots"].iter().enumerate() {
                                let mut half = p.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(2), ..default() });
                                if k == 1 {
                                    half.insert(ShotsOf(i));
                                }
                                half.with_children(|p| {
                                    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|p| {
                                        p.spawn(words(*name, small, DIM));
                                        if k == 1 {
                                            p.spawn((Word::Ammo(i), words("", small, CREAM)));
                                        }
                                    });
                                    p.spawn(track(percent(100), if big { 5.0 } else { 4.0 })).with_children(|p| {
                                        p.spawn((if k == 0 { Bar::Fuel(i) } else { Bar::Ammo(i) }, Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(GOLD)));
                                    });
                                });
                            }
                            p.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(0), min_width: px(if big { 38 } else { 34 }), ..default() }).with_children(|p| {
                                p.spawn(words("Bombs", small, DIM));
                                p.spawn((Word::Bombs(i), words("", small + 1.0, CREAM)));
                            });
                        });
                    });
                });
            }
            // Planes that wait on the ground.
            p.spawn((SparesPlate, plate(Node { padding: UiRect::axes(px(10), px(3)), column_gap: px(6), align_items: AlignItems::Center, display: Display::None, ..default() }, INK))).with_children(|p| {
                p.spawn((Word::Spares, words("Spares", 13.0, DIM)));
                for k in 0..crate::game::shop::MOST_SPARES {
                    p.spawn((SpareIcon(k), icon(&icons, Pic::Kestrel, 24.0)));
                }
            });
            // The way ahead from the side, with speed and height.
            p.spawn(plate(Node { flex_direction: FlexDirection::Column, padding: UiRect::all(px(8)), row_gap: px(5), ..default() }, INK)).with_children(|p| {
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, width: px(SIDE_W), ..default() }).with_children(|p| {
                    p.spawn((Word::Height, words("", 14.0, CREAM)));
                    p.spawn((Word::Speed, words("", 14.0, CREAM)));
                });
                p.spawn((Node { width: px(SIDE_W), height: px(SIDE_H), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(0.30, 0.22, 0.52, 0.30)))).with_children(|p| {
                    for i in 0..COLUMNS {
                        let w = SIDE_W / COLUMNS as f32;
                        p.spawn((Column(i), Node { left: px(i as f32 * w), bottom: px(0), width: px(w + 0.3), height: px(4), ..abs.clone() }, BackgroundColor(DIM)));
                    }
                    let x = -SIDE_FROM / (SIDE_TO - SIDE_FROM) * SIDE_W;
                    p.spawn((LevelLine, Node { left: px(x - 5.0), bottom: px(20), width: px(SIDE_W - x + 5.0), height: px(1), ..abs.clone() }, BackgroundColor(Color::srgba(0.435, 0.905, 0.815, 0.65)))).with_children(|p| {
                        p.spawn((Node { left: px(0), top: px(-2.5), width: px(11), height: px(5), border_radius: BorderRadius { top_right: px(4).into(), bottom_right: px(2).into(), top_left: px(1).into(), bottom_left: px(1).into() }, ..abs.clone() }, BackgroundColor(CREAM)));
                    });
                });
                p.spawn((Node { width: px(SIDE_W), height: px(5), border_radius: BorderRadius::all(px(2)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.13)))).with_children(|p| {
                    p.spawn((SpeedBar, Node { height: percent(100), ..abs.clone() }, BackgroundColor(GOLD)));
                });
            });
        });

        // Gold and buildings.
        p.spawn((AirOnly, Node { right: px(92), top: px(18), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(6), ..abs.clone() })).with_children(|p| {
            p.spawn(Node { align_items: AlignItems::Center, column_gap: px(7), ..default() }).with_children(|p| {
                p.spawn(icon(&icons, Pic::Coin, 28.0));
                p.spawn((Word::Gold, words("0", 27.0, GOLD)));
            });
            p.spawn((Word::Wrecks, words("", 14.0, CREAM)));
            p.spawn((Node { height: px(5), width: px(150), border_radius: BorderRadius::all(px(2)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.16)))).with_children(|p| {
                p.spawn((WreckBar, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(ROSE)));
            });
            p.spawn((Word::Pads, words("", 14.0, CREAM)));
        });

        // The valley from above.
        let map = images.add(valley_picture(&terrain, &stage.0));
        p.spawn(plate(Node { right: px(20), top: px(18), width: px(MAP_WIDE + 2.0), height: px(MAP_TALL + 2.0), ..abs.clone() }, INK)).with_children(|p| {
            p.spawn((ValleyMap, Node { width: percent(100), height: percent(100), ..abs.clone() }, ImageNode::new(map)));
            for (i, s) in terrain.sites.iter().enumerate() {
                let pad = s.kind == Built::Pad;
                if !pad && !t::site_stats(s.kind).goal {
                    continue;
                }
                let at = on_map(s.pos, &stage.0);
                let works = s.kind.factory();
                let r = if pad { 9.0 } else if works { 8.0 } else { 6.0 };
                p.spawn((
                    SiteMark(i),
                    Node { left: px(at.x - r * 0.5), top: px(at.y - r * 0.5), width: px(r), height: px(r), border: UiRect::all(px(if pad { 2 } else { 1 })), border_radius: if pad { BorderRadius::MAX } else { BorderRadius::ZERO }, ..abs.clone() },
                    UiTransform::from_rotation(Rot2::degrees(if pad || works { 0.0 } else { 45.0 })),
                    BackgroundColor(if pad { Color::NONE } else if works { WORKS } else { ROSE }),
                    BorderColor::all(if pad { GOLD } else { Color::srgba(0.1, 0.0, 0.1, 0.8) }),
                ));
            }
            // The machines that are after you.
            for i in 0..FOE_MARKS {
                p.spawn((FoeMark(i), Node { width: px(3), height: px(3), display: Display::None, ..abs.clone() }, BackgroundColor(Color::srgb(1.0, 0.86, 0.78))));
            }
            for i in (0..2).rev() {
                p.spawn((PlaneMark(i), icon(&icons, Pic::Kestrel, 24.0)));
            }
        });

        // News and advice.
        p.spawn((Lines::News, Node { width: percent(100), top: px(14), justify_content: JustifyContent::Center, ..abs.clone() })).with_children(|p| {
            p.spawn((NewsPlate, Visibility::Hidden, Node { padding: UiRect::axes(px(22), px(9)), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(INK))).with_children(|p| {
                p.spawn((Word::News, words("", 23.0, CREAM)));
            });
        });
        p.spawn((Lines::Tip, Node { width: percent(100), bottom: px(8), justify_content: JustifyContent::Center, ..abs.clone() })).with_children(|p| {
            p.spawn((TipPlate, Visibility::Hidden, Node { padding: UiRect::axes(px(14), px(4)), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(INK))).with_children(|p| {
                p.spawn((Word::Tip, words("", 15.0, CREAM)));
            });
        });
    });
}

/// What:
///     `on_map` turns a place in the valley into a pixel position on the HUD map.
///     The x coordinate runs from -62 to 62 game units across the map width,
///     and the y coordinate runs from the level start at the bottom to the level end at the top.
/// Why:
///     Building symbols,
///     plane icons and enemy dots all use this projection,
///     so they line up on the map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onMap(p: Vec2, level: Level): Vec2 {
///   const x = (p.x / 62 * 0.5 + 0.5) * MAP_WIDE;
///   const y = (1 - (p.y - level.start) / (level.end - level.start)) * MAP_TALL;
///   return new Vec2(x, y);
/// }
/// ```
fn on_map(p: Vec2, level: &crate::world::level::Level) -> Vec2 {
    Vec2::new((p.x / 62.0 * 0.5 + 0.5) * MAP_WIDE, (1.0 - (p.y - level.start) / (level.end - level.start)) * MAP_TALL)
}

/// What:
///     A small picture of the whole valley,
///     start at the bottom.
///     `valley_picture` samples the height map into an RGBA image twice the pixel size of its HUD slot:
///     one sample per image pixel,
///     with x from -62 to 62 game units and y from the level start to the level end.
///     Each sample takes the terrain colour,
///     works out a surface normal from heights 1.5 units to the east and north,
///     and shades it with 0.35 ambient light plus 0.95 times the sun's share.
///     Water within 0.01 units of the water level is blue,
///     land is dimmed to 0.80 of its colour,
///     and the alpha is opaque.
/// Why:
///     The map shows the valley's shape and buildings at a glance,
///     and shading makes the ridges stand out without drawing a second terrain mesh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valleyPicture(terrain: Terrain, level: Level): Image {
///   // for each pixel: sample height, normal, sun light and colour, then return Image RGBA8.
/// }
/// ```
fn valley_picture(terrain: &Terrain, level: &crate::world::level::Level) -> Image {
    let (w, h) = (MAP_WIDE as usize * 2, MAP_TALL as usize * 2);
    let mut px = Vec::with_capacity(w * h * 4);
    for j in 0..h {
        for i in 0..w {
            let x = (i as f32 + 0.5) / w as f32 * 124.0 - 62.0;
            let y = level.start + (1.0 - (j as f32 + 0.5) / h as f32) * (level.end - level.start);
            let (mx, my) = (((x + 256.0) * 4.0) as usize, (y * 4.0) as usize);
            let c = terrain.col[(my / 2).min(terrain.rows / 2 - 1) * (MAP_W / 2) + mx / 2];
            let z = terrain.surface(Vec2::new(x, y));
            let (dx, dy) = (terrain.surface(Vec2::new(x + 1.5, y)) - z, terrain.surface(Vec2::new(x, y + 1.5)) - z);
            let n = Vec3::new(-dx, -dy, 1.5).normalize();
            let l = 0.35 + 0.95 * n.dot(SUN.normalize()).max(0.0);
            let col = if z <= WATER + 0.01 { Vec3::new(0.16, 0.33, 0.50) } else { Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0 * l };
            for v in [col.x, col.y, col.z] {
                px.push((v * 0.80 * 255.0).clamp(0.0, 255.0) as u8);
            }
            px.push(255);
        }
    }
    Image::new(Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// What:
///     `show_hide` sets the visibility of the HUD root and the `AirOnly` nodes from the current game mode.
///     The root shows in `Fly`,
///     `Shop` and `Paused`,
///     and hides on the title,
///     won and lost screens.
///     `AirOnly` nodes hide in the shop and show in every other mode.
/// Why:
///     The shop covers the same screen area as the plane cards and the map,
///     so those hide while shopping,
///     while the title and end screens hide every instrument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showHide(mode: Mode, root: Query<Visibility, HudRoot>, left: Query<Visibility, AirOnly>): void {
///   // set Visibility.Hidden or Visibility.Inherited from the mode.
/// }
/// ```
fn show_hide(mode: Res<State<Mode>>, mut root: Query<&mut Visibility, With<HudRoot>>, mut left: Query<&mut Visibility, (With<AirOnly>, Without<HudRoot>)>) {
    for mut v in &mut left {
        v.set_if_neq(if *mode.get() == Mode::Shop { Visibility::Hidden } else { Visibility::Inherited });
    }
    let on = !matches!(mode.get(), Mode::Title | Mode::Won | Mode::Lost);
    for mut v in &mut root {
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// What:
///     The line of news on screen,
///     and what the player has already done once.
///     `News` is a Bevy resource that holds the current line,
///     the waiting lines,
///     the announced part of the valley,
///     and the first-time hints already seen.
/// Why:
///     Several systems add messages,
///     and one system shows them one at a time and remembers which hints are no longer needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class News {
///   line = ''; age = 0; queue: string[] = []; part = 0;
///   flown = 0; fired = false; bombed = false; landed = false; swapped = false;
/// }
/// ```
#[derive(Resource, Default)]
struct News {
    /// Text of the news line being shown,
    /// or an empty string when nothing is shown.
    line: String,
    /// Seconds the current line has been on screen,
    /// used to fade it in,
    /// keep it a while and fade it out.
    age: f32,
    /// Messages waiting to be shown in order,
    /// with the newest added at the end.
    queue: Vec<String>,
    /// How many named parts of the valley have already been announced.
    part: usize,
    /// Seconds the lead plane has flown in this game,
    /// used to decide when the first controls hint is due.
    flown: f32,
    /// True once the player has fired the guns while flying.
    fired: bool,
    /// True once the player has dropped a bomb while flying.
    bombed: bool,
    /// True once the player has landed on a pad and taken it.
    landed: bool,
    /// True once the player has swapped planes by key or by a shop order.
    swapped: bool,
}

/// What:
///     `hear` reads this frame's `Fx` messages and keeps the news line and its queue up to date.
///     It queues short messages from the rules,
///     urgent fuel and shots warnings ahead of older news,
///     pad count lines when a pad shuts,
///     the valley part names as the player passes them,
///     and the message that the valley is broken once the goal is met.
///     It also fades the line and its plate in and out.
///     A line stays for 1.6 seconds plus 0.045 seconds per character,
///     or 1.6 seconds when another line waits,
///     fades in over 0.2 seconds,
///     fades out over 0.4 seconds,
///     and its plate peaks at 0.66 alpha.
///     An urgent fuel warning raises the current line's age to at least 9 seconds so the warning comes next,
///     and while the game is under 5 seconds old a pad message explains that each pad takes one landing.
/// Why:
///     The player must hear about running dry without waiting behind older messages,
///     and the first landing,
///     firing and bombing hints must not repeat once done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hear(time: Time, mode: State<Mode>, fx: MessageReader<Fx>, news: ResMut<News>, ...): void {
///   for (const f of fx.read()) { ... }
/// }
/// ```
fn hear(
    time: Res<Time>,
    mode: Res<State<Mode>>,
    mut fx: MessageReader<Fx>,
    mut news: ResMut<News>,
    hand: Res<Hand>,
    stage: Res<crate::game::Stage>,
    scroll: Res<Scroll>,
    goals: Res<Goals>,
    mut was_met: Local<bool>,
    mut plate: Query<&mut Visibility, With<NewsPlate>>,
    mut text: Query<(&Word, &mut Text, &mut TextColor)>,
    mut back: Query<&mut BackgroundColor, With<NewsPlate>>,
) {
    for f in fx.read() {
        match f {
            Fx::Say(s) => news.queue.push(s.clone()),
            Fx::Low { kind, lead, what } => {
                let name = kind.name();
                let swap = hand.word("Tab", "Y", "Swap plane");
                // Running dry cannot wait for older news.
                let line = match (what, lead) {
                    (Short::Fuel, true) => "Fuel is low. Head for a pad and buy some.".to_string(),
                    (Short::Fuel, false) => format!("The {name} is low on fuel. Take over with {swap} and land it."),
                    (Short::FuelNow, true) => "Just enough fuel for the nearest pad. Land now.".into(),
                    (Short::FuelNow, false) => format!("The {name} has just enough fuel for the nearest pad. {swap}, then land it."),
                    (Short::NoFuel, true) => "No fuel. Keep your speed and glide to a pad.".into(),
                    (Short::NoFuel, false) => format!("The {name} is out of fuel and gliding for a pad. {swap}!"),
                    (Short::Shots, true) => "Shots are running low.".into(),
                    (Short::Shots, false) => format!("The {name} is saving its last shots."),
                    (Short::Leak, true) => "You are leaking fuel. Only repairs on a pad stop it.".into(),
                    (Short::Leak, false) => format!("The {name} is leaking fuel. Only repairs on a pad stop it."),
                    (Short::NoShots, true) => "No shots left. Use bombs, or buy more on a pad.".into(),
                    (Short::NoShots, false) => format!("The {name} has no shots left."),
                };
                if matches!(what, Short::FuelNow | Short::NoFuel) {
                    news.queue.insert(0, line);
                    news.age = news.age.max(9.0);
                } else {
                    news.queue.push(line);
                }
            }
            Fx::Capture { .. } => news.landed = true,
            Fx::Shut { left, .. } => {
                let line = match left {
                    0 => String::new(),
                    1 => "That pad is used up. One is left: keep it for the end.".into(),
                    n if goals.seconds < 5.0 => format!("Each pad takes one landing. {n} are left."),
                    n => format!("That pad is used up. {n} are left."),
                };
                if !line.is_empty() {
                    news.queue.push(line);
                }
            }
            _ => {}
        }
    }
    if *mode.get() == Mode::Title {
        *news = News::default();
        *was_met = false;
        return;
    }
    let part = stage.0.parts.iter().rposition(|p| scroll.y >= p.0).map_or(0, |i| i + 1);
    if part > news.part {
        news.part = part;
        news.queue.push(stage.0.parts[part - 1].1.to_string());
    }
    if goals.met() && !*was_met {
        news.queue.push("The valley is broken".into());
    }
    *was_met = goals.met();
    news.age += time.delta_secs();
    let long = 1.6 + news.line.len() as f32 * 0.045;
    if (news.line.is_empty() || news.age > if news.queue.is_empty() { long } else { 1.6 }) && *mode.get() == Mode::Fly {
        news.line = if news.queue.is_empty() { String::new() } else { news.queue.remove(0) };
        news.age = 0.0;
    }
    let a = if news.line.is_empty() || *mode.get() != Mode::Fly { 0.0 } else { (news.age * 5.0).min((long - news.age) * 2.5).clamp(0.0, 1.0) };
    for mut v in &mut plate {
        v.set_if_neq(if a > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut b in &mut back {
        b.0 = INK.with_alpha(0.66 * a);
    }
    for (w, mut t, mut c) in &mut text {
        if *w == Word::News && !news.line.is_empty() {
            write(&mut t, &news.line);
            c.0 = CREAM.with_alpha(a);
        }
    }
}

/// What:
///     `sorted` takes an iterator over planes and returns a vector of every plane that is not lost,
///     with the plane you fly first and the rest in body id order.
///     The lifetime `'a` says the returned references borrow the input planes for as long as the caller keeps them.
/// Why:
///     Cards,
///     map icons and gauge bars all read one order,
///     so slot zero is always the plane the player flies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sorted(planes: Iterable<[Entity, Plane, Body]>): [Entity, Plane, Body][] {
///   return [...planes].filter(([, p]) => p.status !== Status.Lost).sort((a, b) => ...);
/// }
/// ```
fn sorted<'a>(planes: impl Iterator<Item = (Entity, &'a Plane, &'a Body)>) -> Vec<(Entity, &'a Plane, &'a Body)> {
    let mut v: Vec<_> = planes.filter(|x| x.1.status != Status::Lost).collect();
    v.sort_by_key(|x| (!x.1.lead, x.2.id));
    v
}

/// What:
///     `no_shots` hides or shows the shots gauge on each plane card.
///     A plane kind with no shots to load hides its shots half,
///     and a plane that fires shots shows it.
/// Why:
///     A plane that fires none has more room for its fuel,
///     because that gauge is the one it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noShots(planes: Query<[Entity, Plane, Body]>, up: Upgrades, boxes: Query<[ShotsOf, Node]>): void {
///   const list = sorted(planes.iter());
///   for (const [b, node] of boxes) { node.display = list[b.slot]?.maxAmmo === 0 ? 'None' : 'Flex'; }
/// }
/// ```
fn no_shots(planes: Query<(Entity, &Plane, &Body)>, up: Res<Upgrades>, mut boxes: Query<(&ShotsOf, &mut Node)>) {
    let list = sorted(planes.iter());
    for (b, mut n) in &mut boxes {
        let none = list.get(b.0).is_some_and(|(_, p, _)| Load::most(p.kind, &up).ammo == 0);
        let d = if none { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
}

/// What:
///     `cards` refreshes every plane card,
///     spare icon,
///     gauge bar and card text from the current planes and upgrades.
///     It shows only the cards that have a plane,
///     sets each picture to the plane kind,
///     shows the spare plate while the hangar has planes,
///     and sets bar widths and colours from the remaining shares.
///     A hull bar is teal when the share is greater than 0.55 of full hull,
///     gold when greater than 0.28,
///     and rose otherwise.
///     A fuel bar is gold until a fuel warning is given,
///     then alternates between rose and dim rose.
///     An ammo bar is gold when its share is greater than the tuning low share,
///     alternates between rose and dim rose while low,
///     and is solid rose at empty.
///     The blink runs five cycles per second and is on for 0.6 of each cycle.
///     Bombs turn rose when at most one fifth of the full rack is left.
///     The key hint shows `Parked` in dim colour when the second plane is parked and lies outside the band
///     from 70 units behind to 150 units ahead of the view,
///     and else it shows the swap key in teal.
/// Why:
///     One system writes every changing plane readout,
///     so the cards show the same state the rules hold and cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cards(planes, up, hangar, time, icons, hand, scroll, cards, pics, bars, spares, shelf, text): void {
///   // update display, images, widths, colours and words from sorted(planes).
/// }
/// ```
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn cards(
    planes: Query<(Entity, &Plane, &Body)>,
    up: Res<Upgrades>,
    hangar: Res<Hangar>,
    time: Res<Time>,
    icons: Res<Icons>,
    hand: Res<Hand>,
    scroll: Res<Scroll>,
    mut cards: Query<(&Card, &mut Node), (Without<Bar>, Without<CardIcon>)>,
    mut pics: Query<(&CardIcon, &mut ImageNode), Without<SpareIcon>>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor), (Without<Card>, Without<CardIcon>)>,
    mut spares: Query<(&SpareIcon, &mut ImageNode, &mut Node), (Without<Bar>, Without<Card>, Without<CardIcon>)>,
    mut shelf: Query<&mut Node, (With<SparesPlate>, Without<Bar>, Without<Card>, Without<CardIcon>, Without<SpareIcon>)>,
    mut text: Query<(&Word, &mut Text, &mut TextColor)>,
) {
    let list = sorted(planes.iter());
    for (c, mut n) in &mut cards {
        let d = if c.0 < list.len() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    for (c, mut i) in &mut pics {
        if let Some((_, p, _)) = list.get(c.0) {
            let h = icons.get(plane_pic(p.kind));
            let col = Color::WHITE;
            if i.image != h {
                i.image = h;
            }
            if i.color != col {
                i.color = col;
            }
        }
    }
    for mut n in &mut shelf {
        let d = if hangar.0.is_empty() { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
    for (s, mut i, mut n) in &mut spares {
        let d = if s.0 < hangar.0.len() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
        if let Some(k) = hangar.0.get(s.0) {
            let h = icons.above(k.kind);
            if i.image != h {
                i.image = h;
            }
        }
    }
    // What is nearly gone blinks.
    let blink = (time.elapsed_secs() * 5.0).fract() < 0.6;
    for (b, mut n, mut c) in &mut bars {
        let (Bar::Hull(i) | Bar::Fuel(i) | Bar::Ammo(i)) = *b;
        let Some((_, p, _)) = list.get(i) else { continue };
        let (k, col) = match b {
            Bar::Hull(_) => {
                let k = p.hull / full_hull(p.kind, &up);
                (k, if k > 0.55 { TEAL } else if k > 0.28 { GOLD } else { ROSE })
            }
            Bar::Fuel(_) => {
                let k = p.fuel / Load::most(p.kind, &up).fuel as f32;
                (k, if p.told.0 == 0 { GOLD } else if blink { ROSE } else { ROSE.with_alpha(0.35) })
            }
            Bar::Ammo(_) => {
                let k = p.ammo as f32 / Load::most(p.kind, &up).ammo.max(1) as f32;
                (k, if k > t::LOW { GOLD } else if blink || p.ammo == 0 { ROSE } else { ROSE.with_alpha(0.35) })
            }
        };
        let w = percent(k.clamp(0.0, 1.0) * 100.0);
        if n.width != w {
            n.width = w;
        }
        if c.0 != col {
            c.0 = col;
        }
    }
    for (w, mut t, mut c) in &mut text {
        match *w {
            Word::Name(i) => {
                if let Some((_, p, _)) = list.get(i) {
                    write(&mut t, p.kind.name());
                    c.0 = CREAM;
                }
            }
            Word::Weapon(i) => {
                if let Some((_, p, _)) = list.get(i) {
                    write(&mut t, &format!("{} {}", p.kind.arm().name(), up.of(p.kind).iter().sum::<usize>() + 1));
                }
            }
            Word::Ammo(i) => {
                if let Some((_, p, _)) = list.get(i) {
                    write(&mut t, &p.ammo.to_string());
                    c.0 = if p.ammo == 0 { ROSE } else { CREAM };
                }
            }
            Word::Bombs(i) => {
                if let Some((_, p, _)) = list.get(i) {
                    write(&mut t, &p.bombs.to_string());
                    c.0 = if p.bombs * 5 <= Load::most(p.kind, &up).bombs { ROSE } else { CREAM };
                }
            }
            Word::Spares => write(&mut t, if hangar.0.len() == 1 { "Spare" } else { "Spares" }),
            Word::Key => {
                if let Some((_, p, b)) = list.get(1) {
                    let near = (-70.0..150.0).contains(&(b.pos.y - scroll.y));
                    let (s, col) = match p.status {
                        Status::Parked(_) if !near => ("Parked", DIM),
                        _ => (hand.word("Tab", "Y", ""), TEAL),
                    };
                    write(&mut t, s);
                    c.0 = col;
                }
            }
            _ => {}
        }
    }
}

/// What:
///     `purse` refreshes the gold number,
///     the wrecked-building bar and text,
///     and the open-pads line.
///     The shown gold eases toward the wallet total at a rate of 7 per second,
///     with a 0.4 gold nudge each call,
///     and snaps to the total within one gold.
///     while the wreck bar shows the wrecked share of the goal,
///     turning teal once the goal is met.
///     The pad line turns rose when fewer pads are open than planes in the air,
///     gold when they match,
///     and cream when there are spare pads.
/// Why:
///     The player must see gold add up and know when landing on the goal is all that remains,
///     or when a landing option is running out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function purse(time, wallet, goals, sites, terrain, planes, shown, bar, text): void {
///   // ease shown toward wallet.gold, update the wreck bar and the gold, wrecks and pads words.
/// }
/// ```
#[allow(clippy::too_many_arguments)]
fn purse(time: Res<Time>, wallet: Res<Wallet>, goals: Res<Goals>, sites: Res<Sites>, terrain: Res<Terrain>, planes: Query<&Plane>, mut shown: Local<f32>, mut bar: Query<(&mut Node, &mut BackgroundColor), With<WreckBar>>, mut text: Query<(&Word, &mut Text, &mut TextColor)>) {
    // The number runs up to what you have.
    let want = wallet.gold as f32;
    let d = want - *shown;
    *shown = if d.abs() < 1.0 { want } else { *shown + d * (1.0 - (-time.delta_secs() * 7.0).exp()) + d.signum() * 0.4 };
    let k = (goals.wrecked as f32 / goals.needed.max(1) as f32).min(1.0);
    for (mut n, mut c) in &mut bar {
        let w = percent(k * 100.0);
        if n.width != w {
            n.width = w;
            c.0 = if goals.met() { TEAL } else { ROSE };
        }
    }
    for (w, mut t, mut c) in &mut text {
        match w {
            Word::Gold => write(&mut t, &format!("{}", shown.round() as u32)),
            Word::Wrecks => {
                write(&mut t, &if goals.met() { "All wrecked, now land".to_string() } else { format!("Wrecked {} of {}", goals.wrecked, goals.needed) });
                c.0 = if goals.met() { TEAL } else { CREAM };
            }
            Word::Pads => {
                // One is needed for every plane in the air.
                let (open, air) = (sites.open_pads(&terrain), planes.iter().filter(|p| p.flying()).count());
                write(&mut t, &if open == 1 { "1 pad open".to_string() } else { format!("{open} pads open") });
                c.0 = if open < air { ROSE } else if open == air { GOLD } else { CREAM };
            }
            _ => {}
        }
    }
}

/// What:
///     `side_view` draws the ground profile ahead of the lead plane and its height markers.
///     Each of the `COLUMNS` columns samples the ground along the way from `SIDE_FROM` behind to `SIDE_TO` ahead,
///     and takes the highest ground across the wing span from 6 units left to 6 units right of the plane.
///     Ground is rose when it comes within 1 unit of the plane's height at least 4 units ahead while flying,
///     blue at water height plus 0.02 units,
///     and purple on dry land.
///     Bars have a minimum height of 3 pixels,
///     and heights map through `SIDE_TOP` to the box height.
///     The level line shows the plane's height,
///     the speed bar grows right of zero for forward flight and left for tail-first flight,
///     adding 0.8 percent width so it stays visible at zero,
///     and the text shows height over the ground and speed rounded to whole units.
/// Why:
///     The side view lets the player judge a climb or dive over ridges and water without looking away from the plane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sideView(planes, terrain, scroll, columns, line, bar, text): void {
///   // for each column sample terrain, set height and colour; move level line and speed bar; write height and speed.
/// }
/// ```
#[allow(clippy::type_complexity)]
fn side_view(
    planes: Query<(Entity, &Plane, &Body)>,
    terrain: Res<Terrain>,
    scroll: Res<Scroll>,
    mut columns: Query<(&Column, &mut Node, &mut BackgroundColor), (Without<LevelLine>, Without<SpeedBar>)>,
    mut line: Query<&mut Node, (With<LevelLine>, Without<Column>, Without<SpeedBar>)>,
    mut bar: Query<&mut Node, (With<SpeedBar>, Without<Column>, Without<LevelLine>)>,
    mut text: Query<(&Word, &mut Text)>,
) {
    let list = sorted(planes.iter());
    let Some((_, p, b)) = list.first() else { return };
    let tall = |z: f32| (z / SIDE_TOP * SIDE_H).clamp(0.0, SIDE_H - 2.0);
    for (c, mut n, mut col) in &mut columns {
        let y = b.pos.y + SIDE_FROM + (SIDE_TO - SIDE_FROM) * (c.0 as f32 + 0.5) / COLUMNS as f32;
        // What the whole wing would meet.
        let z = [-6.0, -3.0, 0.0, 3.0, 6.0].iter().map(|dx| terrain.surface(Vec2::new(b.pos.x + dx, y))).fold(0.0, f32::max);
        n.height = px(tall(z).max(3.0));
        col.0 = if z + 1.0 > b.pos.z && y > b.pos.y + 4.0 && p.flying() {
            ROSE
        } else if z <= WATER + 0.02 {
            Color::srgb(0.25, 0.50, 0.68)
        } else {
            Color::srgb(0.56, 0.49, 0.70)
        };
    }
    for mut n in &mut line {
        n.bottom = px(tall(b.pos.z));
    }
    // Forward to the right of the mark, backward to the left.
    let zero = -t::SPEED_MIN / (t::SPEED_MAX - t::SPEED_MIN);
    let k = scroll.speed / (t::SPEED_MAX - t::SPEED_MIN);
    for mut n in &mut bar {
        n.left = percent((zero + k.min(0.0)) * 100.0);
        n.width = percent(k.abs() * 100.0 + 0.8);
    }
    let room = (b.pos.z - terrain.surface(b.pos.truncate())).max(0.0);
    for (w, mut t) in &mut text {
        match w {
            Word::Height => write(&mut t, &format!("Height {:.0}", room)),
            Word::Speed => write(&mut t, &format!("Speed {:.0}", scroll.speed).replace('-', "\u{2212}")),
            _ => {}
        }
    }
}

/// What:
///     `valley` refreshes the valley map's building symbols and your plane icons.
///     An open pad is a gold ring,
///     a pad that holds your plane is teal,
///     and a used pad is dim.
///     A standing factory is orange `WORKS`,
///     a standing goal building is rose,
///     and a fallen building is dark.
///     A plane icon is 24 pixels for the plane you fly and 18 pixels for the other,
///     is placed by `on_map`,
///     may hang up to 4 pixels past the map's top or bottom,
///     and uses the plane kind's top view picture.
/// Why:
///     The map gives the whole valley at a glance and shows which pads are left and where the planes are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valley(planes, sites, terrain, stage, icons, marks, mine): void {
///   // recolour site symbols from Sites and move plane icons with on_map.
/// }
/// ```
#[allow(clippy::type_complexity)]
fn valley(
    planes: Query<(Entity, &Plane, &Body)>,
    sites: Res<Sites>,
    terrain: Res<Terrain>,
    stage: Res<crate::game::Stage>,
    icons: Res<Icons>,
    mut marks: Query<(&SiteMark, &mut BackgroundColor, &mut BorderColor)>,
    mut mine: Query<(&PlaneMark, &mut Node, &mut ImageNode)>,
) {
    for (m, mut back, mut edge) in &mut marks {
        let s = &sites.list[m.0];
        if terrain.sites[m.0].kind == Built::Pad {
            // Open ones are rings of gold. Yours is filled while a plane stands on it, and dim after that.
            let dim = Color::srgba(0.16, 0.12, 0.20, 0.85);
            edge.set_if_neq(BorderColor::all(if s.used { dim } else if s.mine { TEAL } else { GOLD }));
            back.set_if_neq(BackgroundColor(if s.used { dim } else if s.mine { TEAL.with_alpha(0.6) } else { Color::NONE }));
        } else {
            back.set_if_neq(BackgroundColor(if sites.standing(m.0) { if terrain.sites[m.0].kind.factory() { WORKS } else { ROSE } } else { Color::srgba(0.12, 0.08, 0.16, 0.75) }));
        }
    }
    let list = sorted(planes.iter());
    for (m, mut n, mut i) in &mut mine {
        let Some((_, p, b)) = list.get(m.0) else {
            n.display = Display::None;
            continue;
        };
        let at = on_map(b.pos.truncate(), &stage.0);
        let r = if m.0 == 0 { 24.0 } else { 18.0 };
        n.display = Display::Flex;
        n.position_type = PositionType::Absolute;
        n.width = px(r);
        n.height = px(r);
        n.left = px(at.x - r * 0.5);
        n.top = px((at.y - r * 0.5).clamp(-4.0, MAP_TALL - r + 4.0));
        let h = icons.above(p.kind);
        if i.image != h {
            i.image = h;
        }
    }
}

/// What:
///     Every machine that can move,
///     as a dot.
///     `foe_marks` refreshes the map dots every sixth rendered frame from the enemy machines whose kind can move.
///     Each dot is a 3 pixel square and is kept inside the map with the same 1.5 pixel offset.
/// Why:
///     The dots follow moving enemies without spawning a new node for each one or spending work on every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foeMarks(stage, foes, marks, frame): void {
///   if (frame % 6 !== 0) return;
///   const list = [...foes].filter(([f]) => f.kind.moves()).map(([, b]) => onMap(b.pos, stage));
///   for (const [m, node] of marks) { ... }
/// }
/// ```
fn foe_marks(stage: Res<Stage>, foes: Query<(&Foe, &Body)>, mut marks: Query<(&FoeMark, &mut Node)>, frame: Res<bevy::diagnostic::FrameCount>) {
    if frame.0 % 6 != 0 {
        return;
    }
    let list: Vec<Vec2> = foes.iter().filter(|(f, _)| f.kind.moves()).map(|(_, b)| on_map(b.pos.truncate(), &stage.0)).collect();
    for (m, mut n) in &mut marks {
        let at = list.get(m.0);
        n.display = if at.is_some() { Display::Flex } else { Display::None };
        if let Some(at) = at {
            (n.left, n.top) = (px(at.x - 1.5), px((at.y - 1.5).clamp(0.0, MAP_TALL - 3.0)));
        }
    }
}

/// What:
///     Gold that something paid,
///     rising from where it broke.
///     `Pop` is the component on a floating gold text,
///     holding the world point where it started and its age in seconds.
/// Why:
///     `pops` can move and fade the text from the world point without storing a screen position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pop = { at: Vec3; age: number };
/// ```
#[derive(Component)]
struct Pop {
    /// World point where the gold was paid,
    /// at the height the popup starts from.
    at: Vec3,
    /// Seconds since the popup appeared,
    /// frozen while the game pauses.
    age: f32,
}
/// What:
///     `POP_TIME` is the number of seconds a gold popup stays on screen.
/// Why:
///     Each payout shows long enough to read and then frees its text entity,
///     with the last 0.45 seconds used to fade it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POP_TIME = 1.3;
/// ```
const POP_TIME: f32 = 1.3;
/// What:
///     `pops` turns `Fx::Coins` messages into floating "+gold" texts and moves them up as they age.
///     A payout under 60 gold uses 20 pixel text and a larger one 27 pixel text,
///     the text starts with a left margin of 0.8 times its size,
///     and it rises 9 world units per second.
///     It fades over its last 0.45 seconds,
///     hides when its projected point is not in front of the camera,
///     and is removed after `POP_TIME` or when the game leaves fly and pause.
/// Why:
///     The player sees what each wreck or pad paid at the place it happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pops(commands, time, mode, view, fx, list): void {
///   for (const f of fx.read()) if (f.kind === 'Coins') commands.spawn(...);
///   for (const [e, p, node, colour, shadow] of list) { ... }
/// }
/// ```
fn pops(mut commands: Commands, time: Res<Time>, mode: Res<State<Mode>>, view: Res<crate::render::View>, mut fx: MessageReader<Fx>, mut list: Query<(Entity, &mut Pop, &mut Node, &mut TextColor, &mut TextShadow)>) {
    let live = *mode.get() == Mode::Fly;
    let place = |at: Vec3, age: f32| {
        let (p, z) = view.project(at + Vec3::Z * age * 9.0);
        (percent((p.x * 0.5 + 0.5) * 100.0), percent((0.5 - p.y * 0.5) * 100.0), z > 1.0)
    };
    for f in fx.read() {
        if let Fx::Coins { at, gold } = f {
            let (left, top, _) = place(*at, 0.0);
            let size = if *gold < 60 { 20.0 } else { 27.0 };
            commands.spawn((Pop { at: *at, age: 0.0 }, words(format!("+{gold}"), size, GOLD), Node { position_type: PositionType::Absolute, left, top, margin: UiRect::left(px(-size * 0.8)), ..default() }, GlobalZIndex(-1)));
        }
    }
    for (e, mut p, mut n, mut c, mut s) in &mut list {
        if !matches!(mode.get(), Mode::Fly | Mode::Paused) {
            commands.entity(e).despawn();
            continue;
        }
        if live {
            p.age += time.delta_secs();
        }
        if p.age > POP_TIME {
            commands.entity(e).despawn();
            continue;
        }
        let (left, top, seen) = place(p.at, p.age);
        (n.left, n.top) = (left, top);
        n.display = if seen { Display::Flex } else { Display::None };
        let a = ((POP_TIME - p.age) / 0.45).min(1.0);
        c.0 = GOLD.with_alpha(a);
        s.color = Color::srgba(0.02, 0.0, 0.06, 0.75 * a);
    }
}

/// What:
///     One short piece of advice at a time,
///     until the player has done it.
///     `tips` picks the first hint the player still needs:
///     taking off,
///     the flight controls during the first 7 seconds flown before 20 seconds of game time,
///     landing instructions once the valley is broken or while near an open pad,
///     firing while a standing building is within 170 units ahead,
///     bombing after 12 seconds of game time with a building within 60 units,
///     buying on a pad when fuel or shots have been warned and a pad is open,
///     swapping planes while two are in the air,
///     and flying forward when speed is under -2 units per second before 90 seconds of game time.
///     A site counts as near when it lies between 6 units behind and the given distance ahead of the lead plane.
/// Why:
///     A new player learns each control at the moment it matters,
///     without a list of keys covering the picture.
///     The control advice stays quiet during a replay so the recorded flight shows the same advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tips(
///   time, mode, hand, pilot, planes, terrain, sites, goals, scroll,
///   auto, tape, news, orders, plate, text,
/// ): void {
///   // choose the first unmet hint, then show or hide the tip plate and write the text.
/// }
/// ```
fn tips(
    time: Res<Time>,
    mode: Res<State<Mode>>,
    hand: Res<Hand>,
    pilot: Res<Pilot>,
    planes: Query<(Entity, &Plane, &Body)>,
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    goals: Res<Goals>,
    scroll: Res<Scroll>,
    (auto, tape): (Res<Auto>, Option<Res<crate::game::tape::Player>>),
    mut news: ResMut<News>,
    mut orders: MessageReader<Order>,
    mut plate: Query<&mut Visibility, With<TipPlate>>,
    mut text: Query<(&Word, &mut Text, &mut TextColor)>,
) {
    let list = sorted(planes.iter());
    news.swapped |= pilot.swap || orders.read().any(|o| *o == Order::FlyOther);
    let mut say = String::new();
    if auto.0 {
        if matches!(mode.get(), Mode::Fly | Mode::Shop) {
            say = format!("The computer is flying. {} gives you the stick.", hand.word("C", "Select", "Computer"));
        }
    } else if tape.is_none()
        && *mode.get() == Mode::Fly
        && let Some((_, p, b)) = list.first()
    {
        let up = p.flying();
        if up {
            news.flown += time.delta_secs();
        }
        news.fired |= pilot.guns && up;
        news.bombed |= pilot.bombs && up;
        // Pads and buildings a little way ahead.
        let near = |pad: bool, far: f32| {
            terrain.sites.iter().enumerate().any(|(i, s)| {
                (s.kind == Built::Pad) == pad && (-6.0..far).contains(&(s.pos.y - b.pos.y)) && if pad { !sites.list[i].mine } else { sites.standing(i) }
            })
        };
        let two = list.len() == 2;
        let one_down = list.iter().any(|x| matches!(x.1.status, Status::Parked(_)));
        let (slow, sink) = (hand.word("S", "the left trigger", "the lever"), hand.word("Shift", "the stick down", "the stick down"));
        if !up && matches!(p.status, Status::Parked(_)) {
            say = format!("{} to take off", hand.word("Press Space", "Push the stick up", "Push the stick up"));
        } else if news.flown < 7.0 && goals.seconds < 20.0 {
            say = hand.word("W faster, S slower. Space climbs, Shift dives.", "Triggers for speed. The stick steers, climbs and dives.", "The stick steers, climbs and dives. The lever sets the speed.").into();
        } else if goals.met() {
            say = match (two, one_down) {
                (true, true) => "Now land this plane on another pad".into(),
                (true, false) => "Land each plane on its own pad to win".into(),
                _ => "Land on a pad to win".into(),
            };
            if near(true, 260.0) {
                say = format!("Slow down with {slow}, then sink onto a pad with {sink}");
            }
        } else if !news.landed && near(true, 230.0) {
            say = format!("Slow down with {slow}, then sink onto the pad with {sink}");
        } else if !news.fired && near(false, 170.0) {
            say = hand.word("Point with the mouse and hold its left button to fire. The dashed line shows how far your guns can turn.", "The right stick points your guns, the right bumper fires. The dashed line shows how far they can turn.", "Touch an enemy or a building to fire at it, and hold your finger there to go on. The dashed line shows how far your guns can turn.").into();
        } else if !news.bombed && goals.seconds > 12.0 && near(false, 60.0) {
            say = format!("{} drops a bomb on the gold ring", hand.word("The right mouse button", "The left bumper", "The red button"));
        } else if near(true, 260.0) && (p.told.0 > 0 || p.told.1 > 1) && sites.open_pads(&terrain) > list.iter().filter(|x| x.1.flying()).count() {
            say = "Land on a pad to buy fuel, shots and repairs".into();
        } else if two && !news.swapped && !one_down {
            say = format!("{} changes to your other plane", hand.word("Tab", "Y", "Swap plane"));
        } else if scroll.speed < -2.0 && goals.seconds < 90.0 {
            say = format!("{} to fly forward again. Backwards burns the most fuel.", hand.word("Hold W", "Hold the right trigger", "Push the lever up"));
        }
    }
    for mut v in &mut plate {
        v.set_if_neq(if say.is_empty() { Visibility::Hidden } else { Visibility::Inherited });
    }
    if !say.is_empty() {
        for (w, mut t, mut c) in &mut text {
            if *w == Word::Tip {
                write(&mut t, &say);
                c.0 = if auto.0 { TEAL } else { CREAM };
            }
        }
    }
}
