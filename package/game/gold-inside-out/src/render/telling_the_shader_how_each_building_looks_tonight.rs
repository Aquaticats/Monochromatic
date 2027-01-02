//! What each building looks like right now and how that list reaches the land shader.
//!
//! What:
//!     `BuildingState` (power,
//!     flash,
//!     ruin,
//!     heat,
//!     neon and harm),
//!     `BuildingLook` holding one state per building in level order,
//!     `neon_hue` and `led` that pick a night-light colour,
//!     and `send_buildings` that copies the list into the shader buffer each frame.
//! Why:
//!     The game changes buildings while it runs,
//!     and the land shader needs their looks as plain numbers once per frame,
//!     so the state and its upload live together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Per-building visual state and the system that uploads it to the shader.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Res`,
///     `ResMut`,
///     `Assets`,
///     `Vec4`,
///     `Vec3` and `Resource`.
/// Why:
///     `send_buildings` takes Bevy resource guards,
///     and `BuildingLook` is a resource holding vector math values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Res, ResMut, Assets, Vec4, Vec3 } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `ShaderBuffer` is Bevy's handle type for a buffer of plain structs the shader reads.
/// Why:
///     `send_buildings` writes the building list into the buffer whose handle `Stage::buildings` holds,
///     and `Assets<ShaderBuffer>` is the table it writes through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ShaderBuffer } from 'bevy';
/// ```
use bevy::render::storage::ShaderBuffer;
/// What:
///     `Terrain` is the game's terrain resource holding the list of building sites.
/// Why:
///     `send_buildings` walks `terrain.sites` in level order to know how many buildings to send and where each stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Terrain } from '../../world/terrain.ts';
/// ```
use crate::world::terrain::Terrain;
/// What:
///     `BuildingU` is the four-vector block the shader reads for one building.
/// Why:
///     `send_buildings` builds one `BuildingU` per site from the terrain and the current `BuildingState`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BuildingU } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
use super::BuildingU;
/// What:
///     `Stage` is the renderer's resource holding the per-frame handles,
///     including the building buffer this file writes.
/// Why:
///     `send_buildings` needs `stage.buildings` to find the buffer to overwrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stage } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
use super::Stage;

/// Tell the shader about the buildings.
pub(super) fn send_buildings(terrain: Res<Terrain>, stage: Res<Stage>, mut buffers: ResMut<Assets<ShaderBuffer>>, state: Option<Res<BuildingLook>>) {
    let list: Vec<BuildingU> = terrain
        .sites
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let l = state.as_ref().and_then(|b| return b.0.get(i)).copied().unwrap_or(BuildingState { power: 1.0, ..default() });
            return BuildingU {
                a: Vec4::new(s.pos.x, s.pos.y, s.base, s.tall),
                b: Vec4::new(s.r, s.rot, s.kind as u32 as f32, l.power),
                c: Vec4::new(l.flash, l.ruin, l.heat, i as f32 * 3.7),
                d: Vec4::new(l.neon, neon_hue(s.kind as u32, i), l.harm, 0.0),
            }
        })
        .collect();
    if let Some(mut b) = buffers.get_mut(&stage.buildings) {
        *b = ShaderBuffer::from(list);
    }
}

/// What:
///     `BuildingState` is one building's look this frame:
///     whether its power is on,
///     how brightly it flashes,
///     how far it has fallen into ruin,
///     how hot it burns,
///     its night lights and the harm its hull has taken.
/// Why:
///     The game writes these when a building is hit or falls,
///     and `send_buildings` copies them into the shader's building list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildingState = { power: number; flash: number; ruin: number; heat: number; neon: number; harm: number };
/// ```
#[derive(Clone, Copy, Default, Debug)]
pub struct BuildingState {
    /// Lights on.
    /// For a pad:
    /// 1 when it is yours.
    pub power: f32,
    /// How brightly the building flashes right now,
    /// from 0 to 1.
    pub flash: f32,
    /// How far the building has fallen into ruin,
    /// from 0 to 1.
    pub ruin: f32,
    /// How hot the building burns,
    /// from 0 to 1.
    pub heat: f32,
    /// The lights that burn only at night.
    pub neon: f32,
    /// The share of its hull that is gone,
    /// while it stands.
    pub harm: f32,
}
/// Where in the round of night colours a building starts.
pub fn neon_hue(kind: u32, i: usize) -> f32 {
    return (kind as f32 * 0.19 + i as f32 * 0.037).fract()
}
/// Colours of the night,
/// the same as in common.wgsl:
/// green,
/// cyan,
/// blue,
/// violet,
/// pink and back.
pub fn led(x: f32) -> Vec3 {
    /// The six colours of the night round,
    /// each a red,
    /// green and blue triple.
    const C: [Vec3; 6] = [Vec3::new(0.06, 1.00, 0.42), Vec3::new(0.03, 0.80, 1.00), Vec3::new(0.10, 0.28, 1.25), Vec3::new(0.50, 0.10, 1.20), Vec3::new(1.10, 0.06, 0.78), Vec3::new(1.10, 0.06, 0.78)];
    let t = (x.rem_euclid(1.0) * 2.0 - 1.0).abs() * 4.0;
    return C[t as usize].lerp(C[t as usize + 1], t.fract())
}
/// How each building looks right now,
/// in the order of the level's list.
#[derive(Resource, Default)]
pub struct BuildingLook(/** One state per site in the terrain's list,
in that order. */pub Vec<BuildingState>);
