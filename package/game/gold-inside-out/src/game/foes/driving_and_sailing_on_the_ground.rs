//! How tanks,
//! golems and gunboats move over the land and the river.
//!
//! What:
//!     `drive` moves a tank or a golem along the road,
//!     into the open to fire and out of bombs' way,
//!     `sail` keeps a gunboat on its river near your planes,
//!     and `in_touch` says whether a plane is near enough to think about fighting.
//! Why:
//!     A ground machine has no wings:
//!     its place is chosen from the land it can drive or sail over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function inTouch(at, field); function drive(foe, body, field); function sail(foe, body, field);
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     the machine `Foe`,
///     its body `Body` and its field `Field`,
///     the helpers `around`,
///     `ease`,
///     `ease_angle`,
///     `f_at`,
///     `foot`,
///     `gun_height`,
///     the lobbed throw `lob` and the spot choice `best_spot`,
///     the water height `WATER` and the river curve `river_x`,
///     and the tuning table `t`.
/// Why:
///     Driving and sailing choose a place by asking the land,
///     the bombs and the planes around.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// Is one of your planes close enough for a machine here to think about how to fight it?
fn in_touch(at: f32, field: &Field) -> bool {
    return field.marks.iter().any(|m| return (-30.0..115.0).contains(&(at - m.at.y)))
}

/// Tanks and golems:
/// through the valley to where you are,
/// then into the open to fire,
/// behind
/// something to load,
/// and away from bombs.
pub(super) fn drive(f: &mut Foe, b: &mut Body, field: &Field) {
    let (dt, terrain, st) = (field.dt, field.terrain, f.stats());
    let golem = f.kind == FoeKind::Golem;
    let here = b.pos.truncate();
    let close = in_touch(here.y, field);
    if (field.clock + b.id) % 6 == 0 && !close {
        // Beside each other on the road, not all on one line.
        let lane = ((b.id % 5) as f32 - 2.0) * 1.6;
        f.goal = field.nav.next(here).map_or(here, |p| {
            let side = p + Vec2::X * lane;
            if field.nav.open(side) { return side } else { return p }
        });
    } else if (field.clock + b.id) % 6 == 0 {
        let up = foot(f.kind) + gun_height(f).z;
        // Loading takes a while: hide until just before it is done.
        let hide = golem || f.cool > 0.9;
        let id = b.id;
        let me = f.clone();
        let on = field.nav.next(here);
        let worth = |q: Vec2| {
            let gun = q.extend(terrain.surface(q) + up);
            let mut w = field.safety(q, id, st.size);
            // Nothing to shoot at from here: on towards you.
            if let Some(p) = on {
                w += 0.35 * (1.0 - q.distance(p) / 12.0).max(-1.0);
            }
            if hide {
                w += 0.8 * field.hidden(gun);
            }
            if golem {
                w += field.marks.iter().zip(&field.moves).any(|(m, moves)| return lob(terrain, gun, m, moves).is_some()) as u32 as f32;
            } else if !hide {
                w += field.reaches(&me, gun) as u32 as f32;
            }
            return w
        };
        let (steep, wide) = if golem { (2.6, 9.0) } else { (2.0, 6.0) };
        f.goal = think::best_spot(here, if golem { 9.0 } else { 8.0 }, |a, q| return field.way(a, q, steep, wide), worth);
    }
    let to = f.goal - here;
    let long = to.length();
    let front = Vec2::new(-f.yaw.sine(), f.yaw.cosine());
    let mut push = Vec2::ZERO;
    if long > 0.6 {
        // Turn first, then get going, and brake in time.
        let way = to / long;
        f.yaw = ease_angle(f.yaw, (-way.x).arctan2(way.y), 0.35, dt);
        let turned = ((front.dot(way) - 0.6) / 0.35).clamp(0.0, 1.0);
        // On the march it does not brake for every corner, but it does for whoever drives in front.
        let brake = if close { long / (st.lag * 1.2) } else { f32::MAX };
        let queue = field.mates.iter().any(|o| return o.id < b.id && o.kind.grounded() && (o.at.truncate() - here).dot(way) > 0.0 && o.at.truncate().distance(here) < st.size + o.kind.stats().size + 1.0);
        push = way * (st.speed * if queue && !close { 0.25 } else { 1.0 }).min(brake) * turned;
    }
    let mut v = f.vel.truncate();
    v += (push - v) * (1.0 - (-dt / st.lag).expo());
    let at = here + v * dt;
    f.vel = v.extend(0.0);
    let d = Vec2::new(-f.yaw.sine(), f.yaw.cosine());
    let h = |q: Vec2| return terrain.surface(q);
    let (len, wid) = if golem { (3.0, 3.0) } else { (3.4, 2.6) };
    let side = d.perp();
    let (fr, bk) = (h(at + d * len), h(at - d * len));
    let (lf, rt) = (h(at + side * wid), h(at - side * wid));
    let z = (fr + bk + lf + rt) * 0.25 + foot(f.kind);
    b.pos = at.extend(ease(b.pos.z, z, 0.08, dt));
    if !golem {
        let want = Vec2::new(((fr - bk) / (len * 2.0)).arctan(), ((lf - rt) / (wid * 2.0)).arctan());
        f.lean = f.lean.lerp(want, 1.0 - (-dt / 0.12).expo());
    }
}

/// A gunboat does the same along its river.
pub(super) fn sail(f: &mut Foe, b: &mut Body, field: &Field) {
    let (dt, terrain, st) = (field.dt, field.terrain, f.stats());
    // Is the river free from here to there?
    let wet = |y: f32| {
        return (1..=4).all(|i| {
            let q = f_at(b.pos.y + (y - b.pos.y) * i as f32 / 4.0).truncate();
            return [-3.0, 0.0, 3.0].iter().all(|dx| return terrain.surface(q + Vec2::X * *dx) <= WATER + 0.3) && !field.mates.iter().any(|o| return o.id < b.id && o.kind == FoeKind::Boat && o.at.truncate().distance(q) < st.size * 2.0)
        })
    };
    if (field.clock + b.id) % 6 == 0 && !in_touch(b.pos.y, field) {
        // On the way to you.
        let gap = field.marks.first().map_or(0.0, |m| return m.at.y + 65.0 - b.pos.y);
        let y = b.pos.y + gap.clamp(-14.0, 14.0);
        f.goal.y = if wet(y) { y } else { b.pos.y };
    } else if (field.clock + b.id) % 6 == 0 {
        let hide = f.cool > 0.9;
        let id = b.id;
        let me = f.clone();
        let worth = |y: f32| {
            let gun = f_at(y) + gun_height(&me);
            let mut w = field.safety(gun.truncate(), id, st.size);
            if hide {
                w += 0.8 * field.hidden(gun);
            } else {
                w += field.reaches(&me, gun) as u32 as f32;
            }
            return w
        };
        let mut best = (worth(b.pos.y) + 0.05, b.pos.y);
        for k in [-2.0, -1.0, 1.0, 2.0] {
            let y = b.pos.y + k * 8.0;
            if !wet(y) {
                continue;
            }
            let w = worth(y) - 0.04 * k.abs();
            if w > best.0 {
                best = (w, y);
            }
        }
        f.goal.y = best.1;
    }
    let gap = f.goal.y - b.pos.y;
    if gap.abs() > 0.4 {
        let dir = gap.signum();
        let d = Vec2::new(river_x(b.pos.y + dir * 3.0) - river_x(b.pos.y), dir * 3.0).normalize();
        // Boats are slow to get going and slow to stop.
        f.charge = ease(f.charge, dir * st.speed.min(gap.abs() / (st.lag * 1.2)) * d.y.abs(), st.lag, dt);
        f.yaw = ease_angle(f.yaw, (-d.x).arctan2(d.y), 0.9, dt);
    } else {
        f.charge = ease(f.charge, 0.0, st.lag, dt);
    }
    let y = b.pos.y + f.charge * dt;
    f.vel = Vec3::new((river_x(y) - river_x(b.pos.y)) / dt, f.charge, 0.0);
    b.pos = f_at(y) + Vec3::Z * (f.age * 1.3).sine() * 0.22;
    f.lean = Vec2::new((f.age * 1.1).sine() * 0.05, (f.age * 0.8 + 1.0).sine() * 0.07);
}
