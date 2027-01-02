//! What:
//!     Turns the state of the game into this frame's picture:
//!     planes,
//!     machines,
//!     shots,
//!     smoke,
//!     light and shadows.
//!     Reads the rules,
//!     never changes them.
//!     This file declares the parts and passes their names on;
//!     the parts build on each other in this order:
//!     `effects_kept_between_frames`,
//!     `lights_and_marks_on_the_picture`,
//!     `arms`,
//!     `harm`,
//!     `what_a_message_from_the_rules_adds`,
//!     `what_moves_by_itself_each_frame`,
//!     `what_a_frame_is_drawn_with`,
//!     `planes_and_their_marks`,
//!     `enemy_machines_and_their_wrecks`,
//!     `shots_jets_and_fires`,
//!     `light_smoke_and_night_lights`,
//!     `what_one_frame_draws`.
//! Why:
//!     Each part names what it holds,
//!     and the staying file keeps every path the rest of the game imports
//!     (`ShowPlugin`,
//!     `plane_pic` and `Bits`) where it has always been.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // show/index.ts: re-export the plugin and the public names, declare the parts.
//! ```

/// What:
///     `mod arms;` declares the module `src/show/arms.rs`,
///     which draws the heavier weapons:
///     shells,
///     missiles,
///     bombs and the Scythe blade.
/// Why:
///     Those effects stand on their own and are called from the message reader and the frame painter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as arms from './arms';
/// ```
mod arms;
/// What:
///     `mod harm;` declares the module `src/show/harm.rs`,
///     which draws the marks of damage:
///     the holes and fires of a hurt building,
///     the smoke of a hurt machine and the share a building has lost.
/// Why:
///     The mover and the frame painter both ask how much harm a thing has taken,
///     and that is worked out in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as harm from './harm';
/// ```
mod harm;
/// What:
///     `mod effects_kept_between_frames;` declares the base part of the picture,
///     which holds the colour constants,
///     the shapes of the effects and the `Bits` resource that keeps them.
/// Why:
///     Every other part reads and writes those effects,
///     so it is the first file the folder is built on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './effects_kept_between_frames';
/// ```
mod effects_kept_between_frames;
/// What:
///     `mod lights_and_marks_on_the_picture;` declares the part that holds the lamp list,
///     the night lamp brightness,
///     the burning flames,
///     the gun turn,
///     the shot's shade and the height line.
/// Why:
///     The frame painter and the weapon effects both use these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './lights_and_marks_on_the_picture';
/// ```
mod lights_and_marks_on_the_picture;
/// What:
///     `mod what_a_message_from_the_rules_adds;` declares the part that turns each message from the rules into effects.
/// Why:
///     It reads the same `Bits` the other parts keep and adds the smoke,
///     sparks and flashes of every event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_a_message_from_the_rules_adds';
/// ```
mod what_a_message_from_the_rules_adds;
/// What:
///     `mod what_moves_by_itself_each_frame;` declares the part that advances the viewpoint and every effect each frame.
/// Why:
///     The camera and the drift of smoke,
///     fire and sparks are one continuous step of the frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_moves_by_itself_each_frame';
/// ```
mod what_moves_by_itself_each_frame;
/// What:
///     `mod what_a_frame_is_drawn_with;` declares the part that holds the borrowed frame record shared by every frame painter.
/// Why:
///     Every part of one frame reads the same world and writes the same lists through this one record,
///     so it is the first file the frame painters build on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_a_frame_is_drawn_with';
/// ```
mod what_a_frame_is_drawn_with;
/// What:
///     `mod planes_and_their_marks;` declares the part that draws the planes and the lead plane's aiming and height marks.
/// Why:
///     `draw` calls it first so the planes and their marks fill the frame's lists in the right order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './planes_and_their_marks';
/// ```
mod planes_and_their_marks;
/// What:
///     `mod enemy_machines_and_their_wrecks;` declares the part that draws every enemy machine and every wreck.
/// Why:
///     The machines and wrecks follow the planes in the frame's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './enemy_machines_and_their_wrecks';
/// ```
mod enemy_machines_and_their_wrecks;
/// What:
///     `mod shots_jets_and_fires;` declares the part that draws shots,
///     flame jets and fires.
/// Why:
///     Shots,
///     the jets between them and the fires they start follow the wrecks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './shots_jets_and_fires';
/// ```
mod shots_jets_and_fires;
/// What:
///     `mod light_smoke_and_night_lights;` declares the part that draws lightning,
///     beams,
///     bits,
///     pad arrows and building night lights.
/// Why:
///     These effects and night lights finish the frame before the lamp cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './light_smoke_and_night_lights';
/// ```
mod light_smoke_and_night_lights;
/// What:
///     `mod what_one_frame_draws;` declares the part that builds the whole picture,
///     lights and shadows of one frame.
/// Why:
///     It is the largest step of the picture and runs last over everything the other parts hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_one_frame_draws';
/// ```
mod what_one_frame_draws;

/// What:
///     `use crate::game::blaze::Blaze;` brings `Blaze`,
///     the resource that lists the patches of ground on fire.
/// Why:
///     The frame painter and the mover spawn sparks and smoke above each burning patch,
///     so the parts see this name through `use super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Blaze } from '../game/blaze';
/// ```
use crate::game::blaze::Blaze;
/// What:
///     Three names about enemy machines come from `src/game/foes.rs`:
///     `Foe` is the component of one machine,
///     `FoeKind` says which sort it is,
///     and `gun_height` gives the place of a tank's gun on its hull.
/// Why:
///     The frame painter draws every kind of machine and places its gun with these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gunHeight } from '../game/foes';
/// import type { Foe, FoeKind } from '../game/foes';
/// ```
use crate::game::foes::{Foe, FoeKind, gun_height};
/// What:
///     `Stance` is what a weapon's aiming works with:
///     the terrain,
///     the plane's place and movement and which way is straight ahead,
///     and where the pilot points.
/// Why:
///     The aiming mark of the plane you fly asks the weapon for its mid direction with a `Stance`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stance } from '../game/arms';
/// ```
use crate::game::arms::Stance;
/// What:
///     Three helpers about angles come from `src/game/sights.rs`:
///     `between` gives the angle between two directions,
///     `limit` pulls one direction towards another no more than a cone,
///     and `way_of` turns a point into the direction from the eye to it.
/// Why:
///     The aiming mark and the mouse marker compare and clamp directions with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { between, limit, wayOf } from '../game/sights';
/// ```
use crate::game::sights::{between, limit, way_of};
/// What:
///     `Pointer` is the resource that holds where the mouse points in the world,
///     if it points anywhere.
/// Why:
///     The frame painter shows where the guns cannot follow the mouse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Pointer } from '../input';
/// ```
use crate::input::Pointer;
/// What:
///     Seven names about your planes come from `src/game/planes.rs`:
///     `GONE_TIME` is how long the fade lasts after the last plane is lost,
///     `Gone` records that wait,
///     `Kind` is a plane's model,
///     `Plane` is its component,
///     `Status` tells whether it flies,
///     parks or is lost,
///     `full_hull` returns a kind's whole hull and `leak` how fast it loses fuel.
/// Why:
///     The painter reads hull,
///     status and fuel leak of every plane and picks its picture by `Kind`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fullHull, leak, GONE_TIME, Status } from '../game/planes';
/// import type { Gone, Kind, Plane } from '../game/planes';
/// ```
use crate::game::planes::{GONE_TIME, Gone, Kind, Plane, Status, full_hull, leak};
/// What:
///     `Sites` is the resource that holds the live state of every building site:
///     its hull,
///     fall,
///     fire and whether a pad is still open for landing.
/// Why:
///     The painter and the damage marks read whether a site burns,
///     stands or fell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from '../game/sites';
/// ```
use crate::game::sites::Sites;
/// What:
///     Seven names about shots come from `src/game/weapons.rs`:
///     `Gun` says which enemy gun fired a shot,
///     `Shot` is a shot's component,
///     `Sort` says what kind of shot it is,
///     `bomb_spot` and `bomb_start` work out where a bomb lands and starts,
///     and `flame_size` gives the width of a jet of flame at its age.
/// Why:
///     The painter draws every kind of shot and the bomb landing mark with these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bombSpot, bombStart, flameSize, Sort } from '../game/weapons';
/// import type { Gun, Shot } from '../game/weapons';
/// ```
use crate::game::weapons::{Gun, Shot, Sort, bomb_spot, bomb_start, flame_size};
/// What:
///     Two names about wrecks come from `src/game/wrecks.rs`:
///     `What` says what a wreck was,
///     and `Wreck` is its component.
/// Why:
///     The painter draws each wreck still going with the picture of what it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { What, Wreck } from '../game/wrecks';
/// ```
use crate::game::wrecks::{What, Wreck};
/// What:
///     `use crate::game::*;` brings the shared rule types from `src/game/mod.rs`:
///     the resources `Mode`,
///     `Scroll`,
///     `Goals`,
///     `Upgrades`,
///     `Pilot` and `Gone`,
///     the component `Body` with its position and the position before it,
///     and the message enum `Fx` that the rules send.
/// Why:
///     The parts of the picture read the mode,
///     the scroll,
///     the bodies and the upgrades of the game,
///     all of which live in the game module's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type * as game from '../game';
/// ```
use crate::game::*;
/// What:
///     The names about drawing come from `src/render/mod.rs`:
///     `BuildingLook` and `BuildingState` carry what each building looks like this frame,
///     `CasterU` is one shadow caster as the graphics card reads it,
///     `FrameLook` holds the lights,
///     casters and fades of this frame,
///     `Fired` picks the shape of a fired shot,
///     `LightU` is one light,
///     `MAX_CASTERS` and `MAX_LIGHTS` cap the two lists,
///     `Pic` names a picture,
///     `Sprites` is the list of pictures being built,
///     `View` is the camera,
///     and `led` and `neon_hue` pick the colours of night lamps.
/// Why:
///     The frame painter fills these lists and the parent passes them to the parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { led, neonHue, MAX_CASTERS, MAX_LIGHTS } from '../render';
/// import type { BuildingLook, BuildingState, CasterU, FrameLook, Fired, LightU, Pic, Sprites, View } from '../render';
/// ```
use crate::render::{BuildingLook, BuildingState, CasterU, FrameLook, Fired, LightU, MAX_CASTERS, MAX_LIGHTS, Pic, Sprites, View, led, neon_hue};
/// What:
///     `t` is the module `src/tuning.rs` with the game's hand-tuned numbers,
///     such as plane size,
///     speed,
///     fall time and the ranges of the title scroll.
/// Why:
///     The camera and the painter read those numbers by this short name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `Built` is the kind of a building site:
///     a wall,
///     tank works,
///     yard,
///     shipyard,
///     pad and the rest.
/// Why:
///     The painter picks the shape of a ruin and the drawing of a building by its kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
/// What:
///     `Terrain` is the height map and site list of the valley,
///     and `WATER` is the height of the river's surface.
/// Why:
///     The painter reads the ground height for shadows,
///     aiming marks and splashes,
///     and lies water rings on the river.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../world/terrain';
/// import type { Terrain } from '../world/terrain';
/// ```
use crate::world::terrain::{Terrain, WATER};
/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     the plugin trait `Plugin` and the app `App` that registers systems,
///     the resource and query handles `Res`,
///     `ResMut` and `Query`,
///     the clock `Time` and the fixed clock `Time<Fixed>`,
///     the state `State`,
///     the message types,
///     the vector and rotation types `Vec2`,
///     `Vec3` and `Vec4`,
///     and `Entity`.
/// Why:
///     The plugin registers the frame's systems and every part uses those Bevy names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Plugin, Res, ResMut, Query, Time, State, Entity, Vec2, Vec3, Vec4 } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `use effects_kept_between_frames::*;` brings every name of the base part into this file:
///     `Bits`,
///     `Bit`,
///     `Look`,
///     the colour constants `GOLD`,
///     `RED`,
///     `REDDISH`,
///     `FIRE`,
///     `EMBER`,
///     `SOOT`,
///     `HUES` and `LIME`,
///     and the records of a flash,
///     bolt,
///     beam,
///     fire and ruin.
/// Why:
///     The arms and damage parts read these names through `use super::*`,
///     and the frame painter uses them too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './effects_kept_between_frames';
/// ```
use effects_kept_between_frames::*;
/// What:
///     `use lights_and_marks_on_the_picture::*;` brings the lamp list `Lamps`,
///     the night brightness `lit`,
///     the burning flames `ablaze`,
///     the gun turn `gun_turn`,
///     the shot shade `shade` and the height line `height_cue` into this file.
/// Why:
///     The arms and damage parts use the lamps,
///     the gun turn and the shade through `use super::*`,
///     and the frame painter uses all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './lights_and_marks_on_the_picture';
/// ```
use lights_and_marks_on_the_picture::*;
/// What:
///     `use what_a_message_from_the_rules_adds::receive;` brings in `receive`,
///     the system that turns each message from the rules into effects.
/// Why:
///     The plugin registers `receive` in the picture's system chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receive } from './what_a_message_from_the_rules_adds';
/// ```
use what_a_message_from_the_rules_adds::receive;
/// What:
///     `use what_moves_by_itself_each_frame::{camera, drift};` brings in the two systems that move the view and the effects each frame.
/// Why:
///     The plugin registers `camera` and `drift` in the picture's system chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { camera, drift } from './what_moves_by_itself_each_frame';
/// ```
use what_moves_by_itself_each_frame::{camera, drift};
/// What:
///     `use what_one_frame_draws::draw;` brings in `draw`,
///     the system that builds the whole picture of one frame.
/// Why:
///     The plugin registers `draw` last in the picture's system chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { draw } from './what_one_frame_draws';
/// ```
use what_one_frame_draws::draw;
/// What:
///     `pub use effects_kept_between_frames::Bits;` passes `Bits` on under the path `crate::show::Bits` it had before the split.
/// Why:
///     Other code addresses the effect resource through this module's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Bits } from './effects_kept_between_frames';
/// ```
pub use effects_kept_between_frames::Bits;

/// What:
///     `ShowPlugin` is the Bevy plugin that adds the picture to the game:
///     it creates the effect list and the building look,
///     and adds the camera,
///     message reader,
///     mover and painter as one chain in `PostUpdate`.
/// Why:
///     The game adds one plugin instead of registering four systems itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ShowPlugin implements Plugin {
///   build(app: App): void { ... }
/// }
/// ```
pub struct ShowPlugin;
/// What:
///     `impl Plugin for ShowPlugin` tells Bevy what to add when the game adds this plugin.
/// Why:
///     Bevy calls `build` once with the application to register the resources and systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Bevy's plugin interface: one build(app) method.
/// ```
impl Plugin for ShowPlugin {
    /// What:
    ///     `build` creates the `Bits` and `BuildingLook` resources,
    ///     and adds `camera`,
    ///     `receive`,
    ///     `drift` and `draw` in one chain that runs after the fixed update and before the picture is sent to the graphics card.
    /// Why:
    ///     The picture must be built after the rules have moved everything and before the renderer sends its lists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// app.initResource(Bits).initResource(BuildingLook)
    ///   .addSystems(PostUpdate, chain(camera, receive, drift, draw).before(send).before(compose));
    /// ```
    fn build(&self, app: &mut App) {
        app.init_resource::<Bits>().init_resource::<BuildingLook>().add_systems(PostUpdate, (camera, receive, drift, draw).chain().before(crate::render::sprites::send).before(crate::render::compose));
    }
}

/// What:
///     `plane_pic` returns the picture of a plane of kind `k` as you see it from behind,
///     one picture for each of the eight models.
/// Why:
///     The side view,
///     the menus and the picture painter all show a plane with the same picture of its kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planePic(k: Kind): Pic {
///   return { Kestrel: Pic.Kestrel, /* ...and one per kind */ }[k];
/// }
/// ```
pub fn plane_pic(k: Kind) -> Pic {
    match k {
        Kind::Kestrel => return Pic::Kestrel,
        Kind::Tempest => return Pic::Tempest,
        Kind::Cinder => return Pic::Cinder,
        Kind::Anvil => return Pic::Anvil,
        Kind::Longbow => return Pic::Longbow,
        Kind::Scythe => return Pic::Scythe,
        Kind::Broadside => return Pic::Broadside,
        Kind::Falcon => return Pic::Falcon,
    }
}
/// The same plane drawn from every side,
/// for one that comes at you.
fn rival_pic(k: Kind) -> Pic {
    match k {
        // The enemy has no copy of these two.
        Kind::Kestrel | Kind::Anvil | Kind::Tempest => return Pic::RivalTempest,
        Kind::Cinder => return Pic::RivalCinder,
        Kind::Longbow => return Pic::RivalLongbow,
        Kind::Scythe => return Pic::RivalScythe,
        Kind::Broadside => return Pic::RivalBroadside,
        Kind::Falcon => return Pic::RivalFalcon,
    }
}
