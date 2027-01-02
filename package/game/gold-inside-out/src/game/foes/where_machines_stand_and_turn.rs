//! Where a machine stands,
//! how high its gun sits and how it eases into a turn.
//!
//! What:
//!     Small arithmetic on places:
//!     where a gunboat floats at a distance along the valley,
//!     how high a machine's middle and gun sit,
//!     where a machine rests on a tower,
//!     how high the land is around a spot,
//!     how a value and an angle ease towards a target,
//!     and how a vector turns towards another by at most some radians.
//! Why:
//!     Every machine kind places its body,
//!     gun and turn with these,
//!     and they share one answer so machines of a kind sit alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function fAt(y); function foot(kind); function perch(site, kind); ...
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     the tuning table `t`,
///     the machine kinds `Foe` and `FoeKind`,
///     the water height `WATER` and the river curve `river_x`,
///     the building kind `Built`,
///     and `Vec2`,
///     `Vec3`,
///     `PI` and `TAU`.
/// Why:
///     A machine's place is worked out from the land,
///     the river and its kind's size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// What:
///     `f_at(y)` returns the place of a gunboat at the distance `y` along the valley:
///     on the river's curve,
///     at its level and a little above the water.
/// Why:
///     A gunboat's body and its gun are placed from one formula.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fAt(y: number): Vec3;
/// ```
pub(super) fn f_at(y: f32) -> Vec3 {
    return Vec3::new(river_x(y), y, WATER + 1.25)
}

/// Height of the middle of a ground machine above its feet.
pub fn foot(kind: FoeKind) -> f32 {
    if matches!(kind, FoeKind::Golem) { return t::GOLEM.size * 0.80 } else { return 1.5 }
}

/// Where a machine sits on top of its building.
pub fn perch(s: &crate::world::buildings::Site, kind: FoeKind) -> Vec3 {
    let up = if matches!(kind, FoeKind::Prism { .. }) { 5.4 } else { 3.6 };
    return s.pos.extend(s.base + s.tall + up)
}

/// A mine floats where the level says,
/// but always clear of the land.
pub fn mine_spot(terrain: &Terrain, m: Vec3) -> Vec3 {
    return m.with_z(m.z.max(around(terrain, m.truncate()) + 10.0))
}

/// What:
///     An eighth of a turn in radians,
///     rounded as the game has always rounded it.
/// Why:
///     The eight places of a ring stand this far apart.
///     A game played again from its keys comes out the same only with exactly this number:
///     with `std::f32::consts::FRAC_PI_4` the game that `tests/repeat.rs` records ends another way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EIGHTH_OF_A_TURN = 0.7854;
/// ```
#[expect(clippy::approx_constant, reason = "a game played again from its keys comes out the same only with the number it was made with")]
const EIGHTH_OF_A_TURN: f32 = 0.7854;

/// What:
///     `around(terrain, p)` returns the highest land in two rings of sixteen points around `p`.
/// Why:
///     A mine,
///     a flyer and a golem's throw keep a height above the land around them,
///     not only above the spot they stand on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function around(terrain: Terrain, p: Vec2): number;
/// ```
pub(super) fn around(terrain: &Terrain, p: Vec2) -> f32 {
    /// Two rings of places,
    /// worked out once.
    static RING: std::sync::LazyLock<[Vec2; 16]> = std::sync::LazyLock::new(|| {
        return std::array::from_fn(|k| {
            let a = k as f32 * EIGHTH_OF_A_TURN;
            return Vec2::new(a.cosine(), a.sine()) * if k < 8 { 3.0 } else { 6.0 }
        })
    });
    return RING.iter().fold(0.0f32, |top, d| return top.max(terrain.surface(p + *d)))
}

/// What:
///     `ease(now, want, lag, dt)` returns the value `now` moved towards `want`
///     by the share of the gap that `dt` seconds close in `lag` seconds.
/// Why:
///     A machine's speed and lean catch up smoothly instead of jumping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ease(now: number, want: number, lag: number, dt: number): number;
/// ```
pub(super) fn ease(now: f32, want: f32, lag: f32, dt: f32) -> f32 {
    return want + (now - want) * (-dt / lag).expo()
}

/// What:
///     `ease_angle(now, want, lag, dt)` eases an angle the short way round the circle towards `want`.
/// Why:
///     A turning machine should not spin the long way when its target angle wraps past pi.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function easeAngle(now: number, want: number, lag: number, dt: number): number;
/// ```
pub(super) fn ease_angle(now: f32, want: f32, lag: f32, dt: f32) -> f32 {
    let d = (want - now + PI).rem_euclid(TAU) - PI;
    return now + d * (1.0 - (-dt / lag).expo())
}

/// Turn one direction towards another,
/// by at most `most` radians.
/// Says how far it still is.
pub fn turn_to(now: Vec3, want: Vec3, most: f32) -> (Vec3, f32) {
    let angle = now.cross(want).length().arctan2(now.dot(want));
    if angle <= most {
        return (want, 0.0);
    }
    let side = (want - now * now.dot(want)).normalize_or(now.any_orthonormal_vector());
    return ((now * most.cosine() + side * most.sine()).normalize(), angle - most)
}

/// Where the gun sits above the middle of the machine.
pub fn gun_height(f: &Foe) -> Vec3 {
    match f.kind {
        FoeKind::Tank => return Vec3::Z * 2.6,
        FoeKind::Boat => return Vec3::Z * 2.4,
        FoeKind::Golem => return Vec3::Z * t::GOLEM.size * 0.62,
        _ => return Vec3::ZERO,
    }
}
