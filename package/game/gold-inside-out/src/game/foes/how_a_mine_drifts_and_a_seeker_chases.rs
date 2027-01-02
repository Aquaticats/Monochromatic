//! How a mine drifts into a plane's way and how a seeker chases one.
//!
//! What:
//!     `drift` floats a mine towards the place it expects you to be once it has noticed you,
//!     and `seek` turns a seeker and its movement after the mark it wants,
//!     saying when it is spent.
//! Why:
//!     A mine and a seeker are spent on arrival,
//!     so each has its own simple way of reaching a plane.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function drift(foe, body, field); function seek(foe, body, field): boolean;
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     the machine `Foe`,
///     its body `Body` and its field `Field`,
///     the helper `around` and the turn `turn_to`,
///     the marks `Mark` and the meeting point `meet`,
///     the sight check `clear`,
///     and the tuning table `t`.
/// Why:
///     A drifting mine and a chasing seeker read the same marks and terrain as every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// A mine drifts to where you will be,
/// once it has noticed you.
pub(super) fn drift(f: &mut Foe, b: &mut Body, field: &Field) {
    let phase = b.id as f32;
    let sway = Vec3::new((f.age * 0.7 + phase).sine() * 1.2, 0.0, (f.age * 1.1 + phase * 1.7).sine() * 1.2);
    // The sway is kept apart, so the path itself stays exact.
    let still = b.pos - Vec3::new(f.lean.x, 0.0, f.lean.y);
    let st = f.stats();
    let mut push = Vec3::ZERO;
    if let Some(m) = field.marks.iter().filter(|m| return (m.at.y - still.y).abs() < t::MINE_SEES).min_by(|x, y| return x.at.distance_squared(still).total_cmp(&y.at.distance_squared(still))) {
        // Where it can get in your way.
        let time = ((still.y - m.at.y) / m.vel.y.abs().max(12.0)).abs().min(2.0);
        let to = m.at + m.vel * time * 0.5;
        push = (to - still).clamp_length_max(st.speed);
    }
    f.vel += (push - f.vel) * (1.0 - (-field.dt / st.lag).expo());
    let mut at = still + f.vel * field.dt;
    if (field.clock + b.id) % 4 == 0 {
        f.goal.y = around(field.terrain, at.truncate()) + 9.0;
    }
    at.z += (f.goal.y - at.z).clamp(0.0, 9.0 * field.dt);
    at.z = at.z.min(t::CEILING);
    b.pos = at + sway;
    f.lean = Vec2::new(sway.x, sway.z);
    f.yaw += field.dt * 0.8;
}

/// A seeker flies at you and turns as fast as it can.
/// True when it is spent.
pub(super) fn seek(f: &mut Foe, b: &mut Body, field: &Field) -> bool {
    let st = f.stats();
    // The nearest one, but gold looks closer than it is.
    let like = |m: &Mark| return m.at.distance(b.pos) / if m.gold { 1.8 } else { 1.0 };
    if let Some(m) = field.marks.iter().find(|m| return m.id == f.mark).or(field.marks.iter().min_by(|first, second| return like(first).total_cmp(&like(second)))) {
        f.mark = m.id;
        let spot = meet(b.pos, st.speed, m.at, m.vel).map_or(m.at, |x| return x.1);
        let mut want = (spot - b.pos).normalize_or(-Vec3::Y);
        let now = f.aim;
        if !clear(field.terrain, b.pos, b.pos + now * 22.0, 0.0) {
            want = (now + Vec3::Z * 1.5).normalize();
        }
        f.aim = turn_to(now, want, (st.turn * field.dt).to_radians()).0;
    }
    // Its nose turns first; the movement follows.
    let go = f.aim * st.speed;
    f.vel += (go - f.vel) * (1.0 - (-field.dt / st.lag).expo());
    b.pos += f.vel * field.dt;
    f.yaw = (-f.aim.x).arctan2(f.aim.y);
    f.lean.x = f.aim.z.clamp(-1.0, 1.0);
    return f.age > t::SEEKER_TIME || b.pos.z < field.terrain.surface(b.pos.truncate())
}
