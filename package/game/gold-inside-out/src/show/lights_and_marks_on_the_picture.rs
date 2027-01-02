//! What:
//!     The lamps and small marks the picture is dressed with:
//!     the list of this moment's lights,
//!     the moment a lamp goes on at night,
//!     the flames of a burning machine or plane,
//!     the turn of a gun picture to its aim,
//!     the shade a shot throws on the ground,
//!     and the faint line that shows how high something flies.
//! Why:
//!     All of these are drawn or lit in many places of a frame,
//!     so the picture painter and the heavier weapons call these helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Light and flame helpers shared by the frame painter and the weapon effects.
//! ```

/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     `Vec3` and `Vec4` are three- and four-number vectors,
///     `Quat` is a rotation,
///     and `Vec` is the growable array.
/// Why:
///     The lamps store light places as four-number rows,
///     and the flame and gun helpers compute positions and rotations with those types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Vec3, Vec4, Quat } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `LightU` is one light as the graphics card reads it:
///     its place,
///     its colour and the direction and spread of a cone.
///     `Sprites` is the list of pictures being built for this frame.
/// Why:
///     The lamp list keeps `LightU` rows,
///     and the flame and shade helpers append marks to an `Sprites` list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LightU, Sprites } from '../render';
/// ```
use crate::render::{LightU, Sprites};
/// What:
///     `Terrain` is the height map of the valley,
///     which tells how high the ground is under a point.
/// Why:
///     The shade and the height line put their mark on the ground under a flying shot or machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Terrain } from '../world/terrain';
/// ```
use crate::world::terrain::Terrain;
/// What:
///     Four names come from the effects kept between frames:
///     `Bits` is the shared list of effects,
///     `Bit` is one effect,
///     `Look` picks its shape,
///     and `EMBER` and `SOOT` are the colours of a fire's light and smoke.
/// Why:
///     The burning flames add smoke and flame bits to `Bits` in those two colours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bit, Bits, EMBER, Look, SOOT } from './effects_kept_between_frames';
/// ```
use super::effects_kept_between_frames::{Bit, Bits, EMBER, Look, SOOT};

/// Lamps of this moment.
/// At night each one reaches farther and shows more.
pub(super) struct Lamps {
    /// How deep the night is,
    /// from zero in day to one at midnight.
    pub(super) night: f32,
    /// How much each one matters,
    /// for when there are too many.
    pub(super) list: Vec<(f32, LightU)>,
    /// The lights that cast shadows,
    /// which only your own planes have.
    pub(super) beams: Vec<LightU>,
}
/// What:
///     `impl Lamps` collects the lights of this frame into the two lists:
///     round lights and spots in `list`,
///     and shadow-casting beams in `beams`.
/// Why:
///     Every part of the picture adds its lamps through the same two methods,
///     and the frame then keeps only the most important ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Lamps {
///   export function add(l: Lamps, pos: Vec3, col: Vec3, reach: number, weight: number): void;
///   export function spot(l: Lamps, pos: Vec3, way: Vec3, col: Vec3, reach: number, half: number, weight: number): void;
///   export function beam(l: Lamps, pos: Vec3, way: Vec3, col: Vec3, reach: number, half: number): void;
/// }
/// ```
impl Lamps {
    /// What:
    ///     `add` appends a round lamp at a place of a colour,
    ///     reaching so far and weighted for the cut at the end of the frame.
    /// Why:
    ///     A glow,
    ///     a halo or a fire light its surroundings through this one call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function add(l: Lamps, pos: Vec3, col: Vec3, reach: number, weight: number): void {
    ///   l.list.push([weight, { pos: [...pos, reach * far], col: [...col, 0], way: [0, 0, 0, 0] }]);
    /// }
    /// ```
    pub(super) fn add(&mut self, pos: Vec3, col: Vec3, reach: f32, weight: f32) {
        let (more, far) = (1.0 + 0.9 * self.night, 1.0 + 0.35 * self.night);
        self.list.push((weight, LightU { pos: pos.extend(reach * far), col: (col * more).extend(0.0), way: Vec4::ZERO }));
    }
    /// A cone of light,
    /// `half` degrees to each side.
    pub(super) fn spot(&mut self, pos: Vec3, way: Vec3, col: Vec3, reach: f32, half: f32, weight: f32) {
        self.list.push((weight, LightU { pos: pos.extend(reach), col: col.extend(0.0), way: way.normalize_or(Vec3::Y).extend(half.to_radians().cos()) }));
    }
    /// The same,
    /// but whatever stands in it throws a shadow.
    /// Only for your own planes.
    pub(super) fn beam(&mut self, pos: Vec3, way: Vec3, col: Vec3, reach: f32, half: f32) {
        self.beams.push(LightU { pos: pos.extend(reach), col: col.extend(0.0), way: way.normalize_or(Vec3::Y).extend(half.to_radians().cos()) });
    }
}
/// How bright a lamp burns that goes on when the night is this deep.
/// It flickers when it starts.
pub(super) fn lit(night: f32, when: f32) -> f32 {
    let x = (night - 0.12 - when * 0.70) / 0.06;
    if x <= 0.0 {
        return 0.0
    } else if x >= 1.0 {
        return 1.0
    } else if (x * 5.0 + when * 7.0).fract() < x {
        return 0.35 + 0.65 * x
    } else {
        return 0.0
    }
}

/// Flames all over a machine or a plane that burns.
#[allow(clippy::too_many_arguments)]
pub(super) fn ablaze(out: &mut Sprites, bits: &mut Bits, lamps: &mut Lamps, live: bool, dt: f32, at: Vec3, size: f32, vel: Vec3, now: f32) {
    lamps.add(at, EMBER * 1.9 * (0.8 + 0.2 * (now * 17.0 + at.x).sin()), size * 3.4, 2.4);
    for n in 0..5 {
        let seed = n as f32 * 2.399 + size;
        let q = at + Vec3::new((seed * 1.9).sin() * 0.42, (seed * 2.7).cos() * 0.42, 0.10) * size;
        out.tongue(q, size * (0.24 + 0.12 * (seed * 3.1).sin().abs()) * (0.85 + 0.15 * (now * 13.0 + seed * 5.0).sin()), seed.rem_euclid(17.0), 0.95);
    }
    if !live {
        return;
    }
    if bits.roll() < dt * 14.0 {
        let from = at + bits.way() * size * 0.5;
        let s = size * bits.within(0.14, 0.24);
        let p = Bit::new(Look::Flame { heat: 1.2, hue: 0.0 }, from, vel * 0.5 + Vec3::Z * bits.within(5.0, 9.0), bits.within(0.3, 0.6), (s, s * 0.6), SOOT);
        bits.add(p);
    }
    if bits.roll() < dt * 7.0 {
        let mut p = Bit::new(Look::Smoke { heat: 0.2 }, at + Vec3::Z * size * 0.4, vel * 0.5 + Vec3::Z * 6.0, 1.2, (size * 0.2, size * 0.6), Vec3::new(0.07, 0.058, 0.08));
        p.alpha = 0.6;
        bits.add(p);
    }
}

/// Turn a gun picture so that its barrel points along `aim`.
pub(super) fn gun_turn(aim: Vec3) -> Quat {
    let yaw = (-aim.x).atan2(aim.y);
    let rise = aim.z.clamp(-1.0, 1.0).asin();
    return Quat::from_rotation_z(yaw) * Quat::from_rotation_x(rise)
}

/// The shade of a shot,
/// right below it:
/// close to the shot when it flies low,
/// far from it when high.
pub(super) fn shade(out: &mut Sprites, terrain: &Terrain, at: Vec3, r: f32) {
    let g = terrain.surface(at.truncate());
    if at.z - g > 1.5 {
        out.shade(at.with_z(g + 0.35), r, 0.95);
    }
}

/// A faint line down to the land shows how high something flies.
pub(super) fn height_cue(out: &mut Sprites, terrain: &Terrain, at: Vec3, col: Vec3) {
    let g = terrain.surface(at.truncate());
    if at.z - g > 5.0 {
        out.streak(at.with_z(g + 0.4), at - Vec3::Z * 3.0, 0.14, col, 0.32, 0.9);
        out.mark(2, at.with_z(g + 0.5), 2.0, true, 0.0, col, 0.45, false);
    }
}
