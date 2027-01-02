//! What a shot fired now would hit first.
//!
//! What:
//!     `what_a_shot_hits_first.rs` holds the enum `Meets` of the three answers,
//!     and `first_hit`,
//!     which follows one shot of your own through the air until it meets the ground.
//! Why:
//!     The sight of a weapon draws where a shot would land,
//!     and that is one question with three answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Meets = { kind: 'Nothing' } | { kind: 'Land' } | { kind: 'Site'; site: number };
//! function firstHit(terrain: Terrain, sites: Sites, from: Vec3, vel: Vec3, drop: number, drag: number, range: number): Meets;
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Terrain` and `Sites` for the ground and the buildings it flies over,
///     and `Built` for the kind of building a pad is.
/// Why:
///     `first_hit` stops at a standing building that is not a pad,
///     and follows the shot with the flame life and drop of `t` when the air slows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// What a shot fired now would hit first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Meets {
    /// It hits nothing at all:
    /// the shot flies out of its range.
    Nothing,
    /// It hits the ground itself,
    /// not a building.
    Land,
    /// It hits a building site that is still standing,
    /// not a pad.
    Site(/** Index into the terrain's site list of the building it hits. */ usize),
}
/// Follow a shot of your own through the air.
/// `drag` is what the air takes from its speed.
pub fn first_hit(terrain: &Terrain, sites: &Sites, from: Vec3, mut vel: Vec3, drop: f32, drag: f32, range: f32) -> Meets {
    let speed = vel.length().max(1.0);
    let mut p = from;
    let mut time = 0.0;
    while if drag > 0.0 { time < t::FLAME_LIFE } else { p.distance_squared(from) < range * range } {
        let dt = 3.0 / if drag > 0.0 { vel.length().max(30.0) } else { speed };
        time += dt;
        vel.z -= drop * dt;
        vel *= 1.0 - drag * dt;
        p += vel * dt;
        if p.z <= terrain.surface(p.truncate()) {
            return match terrain.site_at(p.truncate()) {
                Some(i) if sites.standing(i) && terrain.sites[i].kind != Built::Pad => Meets::Site(i),
                _ => Meets::Land,
            };
        }
    }
    return Meets::Nothing
}
