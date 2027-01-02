//! Where a shot meets a plane,
//! whether the way is clear,
//! and what hurts.
//!
//! What:
//!     `meet` and `meet_turning` work out when and where a shot meets a plane that keeps its course or turns,
//!     `clear` tests the line of sight against land and walls,
//!     `Danger` names something that will hurt,
//!     `risk` scores how close a course comes to a danger,
//!     `dangers` turns the shots of one side into dangers for the other,
//!     `in_sights` says how much a spot lies in a plane's weapon,
//!     and `RAM` is the harm of flying into something,
//!     the whole plane.
//! Why:
//!     Every machine and every pilot asks those questions before it aims or moves,
//!     and they must all agree on where a shot goes and what it hits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function meet(from, speed, at, vel); function meetTurning(...); function clear(...); function risk(...); ...
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/think.rs` into this file:
///     the mark `Mark` of a plane,
///     the shot `Shot` and its sort `Sort`,
///     the body `Body`,
///     the tuning table `t`,
///     and the vector and direction names `Vec3`,
///     `Entity`.
/// Why:
///     Shot geometry and dangers are read from the shots and marks the game holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as think from './index';
/// ```
use super::*;

/// When and where a shot at `speed` from `from` meets something that keeps its course.
pub fn meet(from: Vec3, speed: f32, at: Vec3, vel: Vec3) -> Option<(f32, Vec3)> {
    let d = at - from;
    if speed.is_infinite() {
        return Some((0.0, at));
    }
    let (a, b, c) = (vel.length_squared() - speed * speed, d.dot(vel), d.length_squared());
    let time = if a.abs() < 1e-3 {
        if b >= 0.0 {
            return None;
        }
        -c / (2.0 * b)
    } else {
        let q = b * b - a * c;
        if q < 0.0 {
            return None;
        }
        let root = q.sqrt();
        let (one, two) = ((-b - root) / a, (-b + root) / a);
        let (lo, hi) = (one.min(two), one.max(two));
        if lo > 0.0 { lo } else { hi }
    };
    return (time > 0.0).then(|| return (time, at + vel * time))
}

/// The same for a mark that turns to a new course:
/// it takes a moment to answer its stick.
/// `own` is
/// the movement of whoever fires,
/// which the shot keeps.
/// Gives the time,
/// the place where they
/// meet,
/// and the way to fire as seen from the gun.
pub fn meet_turning(from: Vec3, speed: f32, own: Vec3, m: &Mark, course: Vec3) -> Option<(f32, Vec3, Vec3)> {
    let mut time = 0.6;
    let mut out = None;
    for _ in 0..3 {
        // Where it would have started to be on that course now.
        let late = (m.vel - course) * m.lag * (1.0 - (-time / m.lag).expo());
        let (when, spot) = meet(from, speed, m.at + late, course - own)?;
        out = Some((when, spot + own * when, (spot - from).normalize_or(-Vec3::Y)));
        time = when;
    }
    return out
}

/// Is the straight way from `a` to `b` free of land and walls?
/// The first `skip` units do not count.
pub fn clear(terrain: &Terrain, a: Vec3, b: Vec3, skip: f32) -> bool {
    let d = b - a;
    let long = d.length();
    let n = (long / 2.5).ceil().max(1.0);
    let mut k = (skip / long.max(0.01) * n).ceil();
    while k < n {
        let p = a + d * (k / n);
        if p.z < terrain.surface(p.truncate()) + 0.4 {
            return false;
        }
        k += 1.0;
    }
    return true
}

/// Something that will hurt whatever it meets.
#[derive(Clone, Copy, Debug)]
pub struct Danger {
    /// Where the danger is now.
    pub at: Vec3,
    /// How fast the danger moves.
    pub vel: Vec3,
    /// Room to keep on each side:
    /// across,
    /// along and up.
    pub room: Vec3,
    /// How much harm it does on a scale where a whole plane is `RAM`.
    pub harm: f32,
    /// A machine that stays around,
    /// not a shot that is gone in a moment.
    pub body: bool,
    /// How uncomfortable it is just outside that room,
    /// from 0 to 1.
    pub shy: f32,
}

/// How badly a course goes:
/// for each danger,
/// how near it comes within `ahead` seconds.
pub fn risk(at: Vec3, vel: Vec3, list: &[Danger], ahead: f32) -> f32 {
    let mut sum = 0.0;
    for d in list {
        let p = (d.at - at) / d.room;
        let v = (d.vel - vel) / d.room;
        let time = (-p.dot(v) / v.length_squared().max(1e-6)).clamp(0.0, ahead);
        let near = (p + v * time).length();
        if d.body {
            // Being close already is no reason to cross its way: what counts is where this leads.
            let soon = (p + v * (ahead * 0.55)).length();
            let bad = |distance: f32| if distance < 1.0 { return 1.0 + 2.0 * (1.0 - distance) } else { return ((1.7 - distance) / 0.7).max(0.0) * d.shy };
            sum += d.harm * (0.45 * bad(near) + 0.55 * bad(soon));
            continue;
        }
        if near < 1.7 {
            // Inside the room it hits; just outside it is only uncomfortable.
            let bad = if near < 1.0 { 1.0 + (1.0 - near) } else { (1.7 - near) / 0.7 * d.shy };
            sum += d.harm * bad * (1.0 - 0.45 * time / ahead);
        }
    }
    return sum
}

/// Shots of one side,
/// as dangers to the other.
/// `room` is the size of whoever must dodge.
pub fn dangers<'a>(shots: impl Iterator<Item = (&'a Shot, &'a Body)>, own: bool, room: Vec3) -> Vec<Danger> {
    let mut v: Vec<(u32, Danger)> = shots
        .filter(|(s, _)| return s.foe != own)
        .map(|(s, b)| {
            let shot_room = match s.sort {
                Sort::Shell { blast, .. } => Vec3::splat(blast) + room * 0.4,
                Sort::Bomb { blast, .. } => Vec3::splat(blast * 0.6) + room,
                // It follows, so it takes more room to get away from it.
                Sort::Missile { mark, .. } if mark != 0 => room * 1.5,
                Sort::Flame { .. } => Vec3::splat(t::FLAME_SIZE.1 * 0.7) + room,
                _ => room,
            };
            return (b.id, Danger { at: b.pos, vel: s.vel - Vec3::Z * s.drop * 0.3, room: shot_room, harm: s.damage, body: false, shy: 0.5 })
        })
        .collect();
    v.sort_unstable_by_key(|x| return x.0);
    return v.into_iter().map(|x| return x.1).collect()
}

/// How much a spot lies in the way of a plane's weapon,
/// from 0 to 1.
pub fn in_sights(m: &Mark, at: Vec3, size: f32) -> f32 {
    return m.kind.arm().covers(m.at, at, size, m.cone, m.level)
}

/// The harm of flying into something:
/// the whole plane.
pub(super) const RAM: f32 = 100.0;
