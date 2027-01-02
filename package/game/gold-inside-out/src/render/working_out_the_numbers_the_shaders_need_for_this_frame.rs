//! What one frame's shader numbers are,
//! worked out from the camera,
//! the day,
//! the lights and the player's settings.
//!
//! What:
//!     `shift` picks the small sub-pixel offset that spreads steady blending over several frames,
//!     `Before` remembers the last frame's camera and which frame it was,
//!     and `compose` fills `SceneU`,
//!     the land and sprite materials,
//!     `land::Orders` and the finishing numbers for this frame.
//! Why:
//!     `compose` is the one system that turns the game's view,
//!     the daylight and the lists in `FrameLook` into what the shaders read,
//!     so the offset it uses and the record of the last frame belong beside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The compose system: build this frame's SceneU, materials and finish block.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Commands`,
///     `Res`,
///     `ResMut`,
///     `Local`,
///     `Time`,
///     `Assets`,
///     `Image`,
///     `Vec4` and `Vec2`.
/// Why:
///     `compose` is a Bevy system whose parameters are those guards and it fills vector-valued shader blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Commands, Res, ResMut, Local, Time, Assets, Vec2, Vec4 } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `daylight` is the module that turns the hour into the sun's direction and the colours of the sky and ground.
/// Why:
///     `compose` calls `daylight::light` on `look.hours` to fill the scene's sun,
///     sky and ground colours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as daylight from './daylight.ts';
/// ```
use super::daylight;
/// What:
///     `finish` is the module of the finishing pass,
///     which owns the `Finish` resource that carries the finishing numbers to the render world.
/// Why:
///     `compose` inserts a new `finish::Finish` each frame with the clock's fraction and the smoothing switches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as finish from './finish.ts';
/// ```
use super::finish;
/// What:
///     `land` is the module of the land passes,
///     which owns `Orders` and `FarMaterial`,
///     the per-frame inputs those passes read.
/// Why:
///     `compose` replaces the `land::Orders` resource each frame with this frame's materials and pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as land from './land.ts';
/// ```
use super::land;
/// What:
///     `stream` is the module that builds the terrain pictures and owns `Shades`,
///     the blend amount it computes.
/// Why:
///     `compose` reads `stream::Shades::blend` to fill the high lamp colour's fourth number,
///     and runs after that system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as stream from './stream.ts';
/// ```
use super::stream;
/// What:
///     `SpriteMaterial` is the material whose scene block `compose` replaces each frame for the sprites on top of the land.
/// Why:
///     `compose` writes the full-size scene into the sprite material so planes,
///     shots and smoke are drawn at the window's full resolution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SpriteMaterial } from './sprites.ts';
/// ```
use super::sprites::SpriteMaterial;
/// What:
///     `Extras` is the resource holding how strongly glow and water are showing this frame.
/// Why:
///     `compose` puts the water amount in the ground colour's fourth number and only asks for reflection steps while water is on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Extras } from './how_much_picture_quality_the_player_asked_for.ts';
/// ```
use super::Extras;
/// What:
///     `Quality` is the player's picture settings resource,
///     holding the steady switch,
///     the edge smoothing and the picture scale.
/// Why:
///     `compose` decides from `quality.steady` whether to offset the frame and how strongly to blend it with the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Quality } from './how_much_picture_quality_the_player_asked_for.ts';
/// ```
use super::Quality;
/// What:
///     `FrameLook` is the resource other systems fill each frame with lights,
///     beams and casters.
/// Why:
///     `compose` copies those lists into the scene block it builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FrameLook } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
use super::FrameLook;
/// What:
///     `Stage` is the resource holding the land pictures,
///     materials and buffer handles this frame writes through.
/// Why:
///     `compose` reads the land sizes and pictures from `stage` and replaces the materials' scene blocks in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stage } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
use super::Stage;
/// What:
///     `View` is the camera above the valley that other systems fill and the shaders read.
/// Why:
///     `compose` copies the view's place,
///     direction and field of view into the scene block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { View } from './view.ts';
/// ```
use super::View;
/// What:
///     `GroundMaterial` is the material of the ground quad whose scene block `compose` replaces each frame.
/// Why:
///     `compose` clones `stage.ground` and swaps in the freshly filled scene as part of `land::Orders`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GroundMaterial } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
use super::GroundMaterial;
/// What:
///     `LandMaterial` is the material of the quad that shows the finished land.
/// Why:
///     `compose` looks it up in the asset table through `stage.land` and points it at this frame's finished land picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LandMaterial } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
use super::LandMaterial;
/// What:
///     `SceneU` is the block of camera,
///     light and colour numbers the shaders read for one frame.
/// Why:
///     `compose` builds a fresh `SceneU` from the view,
///     the daylight,
///     the extras and the lists in `FrameLook`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SceneU } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
use super::SceneU;
/// What:
///     `SteadyU` and `SteadyMaterial` are the uniform block and material of the steady-frame blend.
/// Why:
///     `compose` fills `SteadyU` with this frame's camera and the frame before's and passes the material in `land::Orders`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SteadyMaterial, SteadyU } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
use super::{SteadyMaterial, SteadyU};
/// What:
///     `REFLECTIONS` is the number of ray steps the ground shader takes when water mirrors are on.
/// Why:
///     `compose` puts it in the scene's loose numbers only while water is showing and zero otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFLECTIONS = 40.0;
/// ```
use super::REFLECTIONS;
/// What:
///     `GRID` and `GRID_CELL` are the lamp grid's square counts and the size of one square.
/// Why:
///     `compose` places the grid over the land near the camera and marks which squares each lamp reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRID = [16, 22];
/// const GRID_CELL = 20.0;
/// ```
use super::{GRID, GRID_CELL};
/// What:
///     `MAX_BEAMS` and `MAX_CASTERS` are the sizes of the scene's beam and caster arrays.
/// Why:
///     `compose` clamps the counts it sends to those array lengths so the shader never reads past the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_BEAMS = 2;
/// const MAX_CASTERS = 16;
/// ```
use super::{MAX_BEAMS, MAX_CASTERS};
/// What:
///     `size_to` resizes one land picture to a wanted size without disturbing it when the size is unchanged.
/// Why:
///     `compose` calls it on the finished land picture it is about to draw into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sizeTo } from './fitting_the_picture_between_the_bars_at_the_edges_of_the_window.ts';
/// ```
use super::size_to;

/// Where inside its pixels each frame looks:
/// spots that fill a pixel evenly.
/// The more pixels of the finished land there are in one of them,
/// the more spots.
fn shift(n: u32, grow: f32) -> Vec2 {
    let round = (16.0 * grow * grow).ceil() as u32;
    let part = |base: u32| {
        let (mut remaining, mut f, mut r) = (n % round + 1, 1.0, 0.0);
        while remaining > 0 {
            f /= base as f32;
            r += f * (remaining % base) as f32;
            remaining /= base;
        }
        return r - 0.5
    };
    return Vec2::new(part(2), part(3))
}

/// The last frame's camera.
#[derive(Default)]
pub struct Before {
    /// The view the frame before showed,
    /// when there was a frame before.
    seen: Option<View>,
    /// How many frames have been composed so far,
    /// used to alternate the two held land pictures and to vary the offset.
    turn: u32,
}

/// Fill in the numbers the shaders use this frame.
#[allow(clippy::too_many_arguments)]
pub fn compose(
    time: Res<Time>,
    mut before: Local<Before>,
    mut commands: Commands,
    mut lands: ResMut<Assets<LandMaterial>>,
    view: Res<View>,
    (look, shades, extras): (Res<FrameLook>, Res<stream::Shades>, Res<Extras>),
    quality: Res<Quality>,
    stage: Res<Stage>,
    mut images: ResMut<Assets<Image>>,
    mut pics: ResMut<Assets<SpriteMaterial>>,
) {
    let (size, full) = (stage.small.as_vec2(), stage.full.as_vec2());
    // How many pixels of the finished land go into one of this frame's, along one side.
    let grow = full.x / size.x;
    before.turn = before.turn.wrapping_add(1);
    let off = if quality.steady { shift(before.turn, grow) } else { Vec2::ZERO };
    let day = daylight::light(look.hours.rem_euclid(24.0) as f32);
    let mut s = SceneU {
        cam: view.pos.extend(view.k),
        fwd: view.fwd.extend(off.x),
        up: view.up.extend(off.y),
        view: Vec4::new(size.x, size.y, view.aspect, look.time),
        sun: day.to.extend(day.night),
        sun_col: day.key.extend(if quality.steady { 1.0 / grow } else { 1.0 }),
        sky_col: day.sky.extend(0.0),
        gnd_col: day.ground.extend(extras.water),
        fog_col: day.air.extend(205.0),
        low_col: day.low.extend(day.lamps),
        high_col: day.high.extend(shades.blend),
        // Blended frames smooth by themselves, so the maps can be read a little sharper.
        misc: Vec4::new(108.0, 330.0, if extras.water > 0.0 { REFLECTIONS } else { 0.0 }, if quality.steady { 0.75 } else { 0.0 }),
        counts: UVec4::new(look.beams.len().min(MAX_BEAMS) as u32, look.casters.len().min(MAX_CASTERS) as u32, 0, 224),
        ..default()
    };
    // Which lamps reach which square of the land.
    let corner = Vec2::new(-(GRID.0 as f32) * 0.5, (view.pos.y / GRID_CELL).floor() - 1.0) * GRID_CELL;
    s.grid = corner.extend(0.0).extend(0.0);
    for (i, (o, l)) in s.lights.iter_mut().zip(&look.lights).enumerate() {
        *o = *l;
        let (at, r) = ((l.pos.truncate().truncate() - corner) / GRID_CELL, l.pos.w / GRID_CELL);
        let cells = |c: f32, n: usize| (c - r).floor().max(0.0) as usize..((c + r).floor() + 1.0).clamp(0.0, n as f32) as usize;
        for y in cells(at.y, GRID.1) {
            for x in cells(at.x, GRID.0) {
                let q = at.clamp(Vec2::new(x as f32, y as f32), Vec2::new(x as f32 + 1.0, y as f32 + 1.0));
                if q.distance_squared(at) < r * r {
                    s.near[y * GRID.0 + x][i / 32] |= 1 << (i % 32);
                }
            }
        }
    }
    for (o, l) in s.beams.iter_mut().zip(&look.beams) {
        *o = *l;
    }
    for (o, c) in s.casters.iter_mut().zip(&look.casters) {
        *o = *c;
    }
    // The frame before counts only when it shows nearly the same place.
    let past = before.seen.filter(|v| return quality.steady && v.pos.distance_squared(view.pos) < 900.0);
    // A small land knows less about each pixel of the window, so it needs a few more frames to agree on one.
        let share = if past.is_some() { (1.0 - (-time.delta_secs() * 6.3 / grow.max(1.0).sqrt()).exp()).clamp(0.03, 0.25) } else { 1.0 };
    let was = past.unwrap_or(*view);
    before.seen = Some(*view);
    let new = &stage.held[(before.turn % 2) as usize];
    // The one with the last frame keeps its size, so nothing is lost when the size changes.
    size_to(&mut images, new, stage.full);
    commands.insert_resource(land::Orders {
        ground: GroundMaterial { scene: s, ..stage.ground.clone() },
        far: land::FarMaterial { far: stage.far.clone() },
        steady: SteadyMaterial {
            now: stage.raw.clone(),
            past: stage.held[(before.turn % 2) as usize ^ 1].clone(),
            s: SteadyU { cam: s.cam, fwd: s.fwd, up: s.up, was_cam: was.pos.extend(was.k), was_fwd: was.fwd.extend(0.0), was_up: was.up.extend(0.0), b: Vec4::new(share, view.aspect, full.x, full.y) },
        },
        raw: stage.raw.clone(),
        done: new.clone(),
    });
    if let Some(mut m) = lands.get_mut(&stage.land) {
        m.land = new.clone();
    }
    // Everything on top of the land is drawn at the full size.
    s.view = Vec4::new(full.x, full.y, view.aspect, look.time);
    if let Some(mut m) = pics.get_mut(&stage.sprites) {
        m.scene = s;
    }
    let mut f = look.finish;
    f.a.z = look.time.fract();
    f.b.x = quality.smooth_edges as u32 as f32;
    f.b.y = if quality.steady { 0.4 } else { 0.0 };
    commands.insert_resource(finish::Finish(f));
}
