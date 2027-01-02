//! What a shot does on its way:
//! how it grows,
//! bounces,
//! goes through and falls.
//!
//! What:
//!     `what_a_shot_does_as_it_flies.rs` holds the rules one shot follows in the air:
//!     `flame_size` sizes a puff of burning fuel as it ages,
//!     `glance` turns a bouncing bullet away from what it hit,
//!     `pierce` sends a heavy shell through what it hit,
//!     `bomb_start` and `bomb_spot` give how a bomb leaves a plane and where it lands,
//!     and `hull_near` says whether a point is close enough to a plane to hit it.
//! Why:
//!     The systems that move shots and the weapons that plan them both need those rules,
//!     so they stand in one file that uses no other part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function flameSize(age: number): number;
//! function glance(s: Shot, out: Vec3, own: Vec3, id: number): boolean;
//! function pierce(s: Shot, id: number): boolean;
//! function bombStart(own: Vec3): Vec3;
//! function bombSpot(terrain: Terrain, from: Vec3, vel: Vec3, pull: Vec2): Vec3;
//! function hullNear(p: Plane, at: Vec3, q: Vec3): boolean;
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/weapons.rs` holds:
///     `Terrain` for the ground a bomb falls to and `Plane` for the hull it hits,
///     `Shot` and `Sort` for the shot each rule changes,
///     and the tuning numbers under `t`.
/// Why:
///     `glance` and `pierce` change the sort of a `Shot`,
///     and `bomb_spot` follows a bomb down to `t::GRAVITY`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as weapons from './index';
/// ```
use super::*;

/// Radius of a puff of flame this long after it left the nozzle.
pub fn flame_size(age: f32) -> f32 {
    let f = (age / t::FLAME_LIFE).min(1.0);
    return t::FLAME_SIZE.0 + (t::FLAME_SIZE.1 - t::FLAME_SIZE.0) * f
}

/// Turn a bullet away from what it hit,
/// if it has a bounce left.
/// `out` points away from the surface,
/// which moves at `own`.
/// What it hits straight on takes more of its speed than a glancing blow.
pub fn glance(s: &mut Shot, out: Vec3, own: Vec3, id: u32) -> bool {
    let Sort::Bolt { left, done, keep, last } = &mut s.sort else { return false };
    if *left == 0 {
        return false;
    }
    *left -= 1;
    *done += 1;
    *last = id;
    let v = s.vel - own;
    let into = v.dot(out).min(0.0);
    s.vel = (v - out * into) * 0.96 - out * into * *keep + own;
    s.damage *= *keep;
    s.life += t::BOLT_MORE;
    return true
}

/// A heavy shell goes through what it hit,
/// if it has the force.
/// It loses some of it each time.
pub(crate) fn pierce(s: &mut Shot, id: u32) -> bool {
    let Sort::Slug { keep, met, .. } = &mut s.sort else { return false };
    *met = [id, met[0]];
    s.damage *= *keep;
    return s.damage > t::SLUG_DAMAGE[0] * 0.08 || s.foe && s.damage > 2.0
}

/// How a bomb leaves a plane that moves like this.
pub fn bomb_start(own: Vec3) -> Vec3 {
    return own - Vec3::Z * t::BOMB_PUSH
}

/// Where a bomb that is here now will land.
pub fn bomb_spot(terrain: &Terrain, from: Vec3, mut vel: Vec3, pull: Vec2) -> Vec3 {
    let mut p = from;
    let dt = 1.0 / 60.0;
    for _ in 0..300 {
        vel += pull.extend(-t::GRAVITY) * dt;
        let n = p + vel * dt;
        if n.z <= terrain.surface(n.truncate()) {
            return n.truncate().extend(terrain.surface(n.truncate()));
        }
        p = n;
    }
    return p
}

/// Is a point close enough to a plane to hit it?
/// The plane is wide and flat.
pub fn hull_near(p: &Plane, at: Vec3, q: Vec3) -> bool {
    let l = p.turn().inverse() * (q - at);
    return (l / (Vec3::from(t::SHOT_HIT) * t::PLANE_SIZE)).length_squared() < 1.0
}
