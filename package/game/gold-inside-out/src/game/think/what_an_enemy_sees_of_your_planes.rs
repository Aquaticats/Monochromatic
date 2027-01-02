//! One of your planes as the enemy sees it,
//! the list of them,
//! and the score of shooting first.
//!
//! What:
//!     `Mark` holds what the enemy sees of one of your planes:
//!     its place,
//!     movement,
//!     hull,
//!     kind,
//!     cone and upgrades,
//!     `marks` builds the list of your flying planes in arrival order,
//!     and `prefer` scores how worth shooting one mark is before another.
//! Why:
//!     Every machine and the second plane think from the same view of your planes,
//!     and all of them should want to shoot the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Mark = { who, id, at, vel, hull, kind, cone, level, lag, busy, gold };
//! // function marks(planes, up): Mark[]; function prefer(m, time, harm, now): number;
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/think.rs` into this file:
///     the plane `Plane`,
///     its kind `Kind`,
///     the `Frame` of a step and the `Upgrades` resource,
///     the `Entity` and `Body` names,
///     and the tuning table `t`.
/// Why:
///     A mark is built from a plane,
///     its body and its upgrades,
///     and its score from the tuning table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as think from './index';
/// ```
use super::*;

/// One of your planes,
/// as the enemy sees it.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    /// The entity of the plane this mark is made from.
    pub who: Entity,
    /// The arrival number of the plane's body.
    pub id: u32,
    /// Where the plane is now.
    pub at: Vec3,
    /// How fast the plane moves.
    pub vel: Vec3,
    /// What is left of its hull.
    pub hull: f32,
    /// What kind of plane it is.
    pub kind: Kind,
    /// How far its guns can turn,
    /// in degrees.
    pub cone: f32,
    /// How far its weapon's upgrades are.
    pub level: [usize; 3],
    /// Seconds it takes to answer its stick,
    /// as anyone can see from how it flies.
    pub lag: f32,
    /// Machines that are busy with it right now.
    pub busy: u32,
    /// The one golden plane among others that are not.
    pub gold: bool,
}

/// Your planes in the air,
/// in order of arrival.
pub fn marks<'a>(planes: impl Iterator<Item = (Entity, &'a Plane, &'a Body)>, up: &Upgrades) -> Vec<Mark> {
    let mut v: Vec<Mark> =
        planes.filter(|(_, p, _)| return p.flying()).map(|(who, p, b)| return Mark { who, id: b.id, at: b.pos, vel: p.air.vel, hull: p.hull, kind: p.kind, cone: p.kind.arm().cone(up), level: up.of(p.kind), lag: Frame::of(p, up).lag(), busy: 0, gold: p.gold }).collect();
    v.sort_unstable_by_key(|m| return m.id);
    // Gold only draws the eye next to something that is not.
    if v.iter().all(|m| return m.gold) {
        v.iter_mut().for_each(|m| m.gold = false);
    }
    return v
}

/// Shots per hull of a mark that a machine could take,
/// and how soon:
/// who to shoot at first.
pub fn prefer(m: &Mark, time: f32, harm: f32, now: bool) -> f32 {
    let bite = (harm / m.hull.max(1.0)).min(1.0);
    // Close targets have less time to get away; a target under fire from others has less room.
    return (0.35 + bite) / (0.45 + time) * (1.0 + 0.12 * m.busy.min(3) as f32) * if now { 1.12 } else { 1.0 } * if m.gold && time < t::GOLD_SOON { t::GOLD_LURE } else { 1.0 }
}
