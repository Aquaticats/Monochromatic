//! The golem's high-arc throw and the prism's burning beam.
//!
//! What:
//!     `lob` works out a shell's flight time and speed so it clears what lies in between,
//!     `throw` lets a golem aim and release that shell,
//!     and `shine` charges and fires a prism's beam along the line it can reach.
//! Why:
//!     Those two machines reach over cover,
//!     so they need their own paths from a target to a shot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function lob(terrain, gun, mark, moves); function shine(foe, gun, field, planes, fx, hits, scars, tally); ...
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     the machine `Foe`,
///     its kinds `FoeKind` and its field `Field`,
///     the planes `Plane`,
///     the target `Mark` and the moves `Moves`,
///     the beam helpers `turn_to` and `clear`,
///     the messages `Fx`,
///     `Hit` and `Scar`,
///     the tally `Tally`,
///     and the tuning table `t`.
/// Why:
///     A golem and a prism work out their shots from the same shared state as every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// A golem's throw:
/// flight time and speed,
/// high enough to clear what is in between.
pub fn lob(terrain: &Terrain, gun: Vec3, m: &Mark, moves: &Moves) -> Option<(f32, Vec3)> {
    let ahead = |time: f32| return moves.burst(m, time, t::SHELL_BLAST);
    let mut time = 1.6;
    for _ in 0..4 {
        let to = ahead(time);
        time = (to.truncate().distance(gun.truncate()) / t::GOLEM.shot_speed).clamp(t::SHELL_TIME.0, t::SHELL_TIME.1);
    }
    while time <= t::SHELL_TIME.1 {
        let mut to = ahead(time);
        to.x = to.x.clamp(-t::EDGE, t::EDGE);
        to.z = to.z.min(t::CEILING);
        if gun.truncate().distance(to.truncate()) > t::GOLEM.range {
            return None;
        }
        let vel = (to - gun) / time + Vec3::Z * 0.5 * t::GRAVITY * time;
        let free = (1..16).all(|k| {
            let s = time * k as f32 / 16.0;
            let p = gun + vel * s - Vec3::Z * 0.5 * t::GRAVITY * s * s;
            return p.z > terrain.surface(p.truncate()) + 1.5
        });
        if free {
            return Some((time, vel));
        }
        time += 0.35;
    }
    return None
}

/// A prism charges on the spot where you will be when it is done,
/// as fast as its eye can turn.
#[allow(clippy::too_many_arguments)]
pub(super) fn shine(f: &mut Foe, gun: Vec3, field: &Field, planes: &Query<(Entity, &Plane, &Body), Without<Foe>>, fx: &mut MessageWriter<Fx>, hits: &mut MessageWriter<Hit>, scars: &mut MessageWriter<super::scars::Scar>, tally: &mut Tally) {
    let st = f.stats();
    let left = if f.charge > 0.0 { t::BEAM_CHARGE - f.charge } else { t::BEAM_CHARGE + f.cool.min(0.6) };
    // Where a mark will be, and whether the eye can get there in time.
    let look = |m: &Mark| {
        let lead = m.at + m.vel * left;
        let spot = lead.with_x(lead.x.clamp(-t::EDGE, t::EDGE)).with_z(lead.z.min(t::CEILING));
        let way = (spot - gun).normalize_or(-Vec3::Y);
        let angle = f.aim.angle_between(way).to_degrees();
        let fit = angle < st.turn * left + 1.5 && gun.distance(spot) < st.range && clear(field.terrain, gun, spot, 4.0) && spot.y < gun.y + 6.0;
        return (way, angle, fit)
    };
    let held = field.marks.iter().find(|m| return f.charge > 0.0 && m.id == f.mark);
    let pick = held.or_else(|| {
        return field.marks.iter().min_by(|a, b| {
            let score = |m: &Mark| {
                let (_, angle, fit) = look(m);
                return angle * 0.02 + m.at.distance(gun) * 0.01 + if fit { 0.0 } else { 100.0 } - t::PRISM.shot_damage / m.hull.max(1.0) - if fit && m.gold { t::GOLD_LURE * 0.5 } else { 0.0 }
            };
            return score(a).total_cmp(&score(b))
        })
    });
    let Some(m) = pick else {
        f.charge = 0.0;
        f.mark = 0;
        return;
    };
    f.mark = m.id;
    let (way, _, fit) = look(m);
    f.aim = turn_to(f.aim, way, (st.turn * field.dt).to_radians()).0;
    if f.charge <= 0.0 {
        if f.cool <= 0.0 && fit && field.on_screen(gun) {
            f.charge = field.dt;
        }
        return;
    }
    f.charge += field.dt;
    if f.charge < t::BEAM_CHARGE {
        return;
    }
    // Everything along the line burns at once.
    f.charge = 0.0;
    f.cool = st.gap;
    f.volleys += 1;
    tally.foe_shots += 1;
    let from = gun + f.aim * st.size * 0.7;
    let mut to = from;
    let mut hit: Vec<Entity> = Vec::new();
    let mut wall = false;
    while gun.distance(to) < st.range * 1.15 {
        to += f.aim * 1.2;
        for mark in &field.marks {
            if !hit.contains(&mark.who)
                && let Ok((_, p, b)) = planes.get(mark.who)
                && (hull_near(p, b.pos, to) || b.pos.distance(to) < t::BEAM_WIDE)
            {
                hit.push(mark.who);
                hits.write(Hit::Plane { who: mark.who, amount: st.shot_damage, cause: Cause::Shots });
            }
        }
        if to.z < field.terrain.surface(to.truncate()) {
            wall = true;
            scars.write(super::scars::Scar::Burn { at: to, r: 4.5, heat: 1.0 });
            break;
        }
    }
    if !hit.is_empty() {
        tally.foe_hits += 1;
    } else if wall && gun.distance(to) < gun.distance(m.at) * 0.95 {
        tally.foe_blocked += 1;
    }
    fx.write(Fx::Beam { from, to });
}

/// A golem throws in high arcs,
/// so cover does not stop it.
pub(super) fn throw(commands: &mut Commands, f: &mut Foe, gun: Vec3, field: &Field, fx: &mut MessageWriter<Fx>, tally: &mut Tally) {
    let st = f.stats();
    let mut best: Option<(f32, u32, f32, Vec3)> = None;
    for (m, moves) in field.marks.iter().zip(&field.moves) {
        if let Some((time, vel)) = lob(field.terrain, gun, m, moves) {
            let score = prefer(m, time, st.shot_damage * st.burst as f32, f.mark == m.id);
            if best.is_none_or(|b| return score > b.0) {
                best = Some((score, m.id, time, vel));
            }
        }
    }
    let Some((_, id, time, vel)) = best else {
        if let Some(m) = field.near(gun) {
            f.mark = m.id;
            f.aim = turn_to(f.aim, (m.at - gun).normalize_or(-Vec3::Y), (st.turn * field.dt).to_radians()).0;
        }
        return;
    };
    f.mark = id;
    let off;
    (f.aim, off) = turn_to(f.aim, (vel - f.vel).normalize(), (st.turn * field.dt).to_radians());
    if f.cool > 0.0 || off > 0.04 || !field.on_screen(gun) {
        return;
    }
    if f.burst == 0 {
        f.burst = st.burst;
    }
    // The throw makes up for the golem's own steps.
    commands.spawn((Shot { sort: Sort::Shell { fuse: time, blast: t::SHELL_BLAST }, vel, damage: st.shot_damage, life: time + 0.2, drop: t::GRAVITY, lead: false, foe: true }, Body::at(gun)));
    fx.write(Fx::Muzzle { at: gun + f.aim * 3.0, vel: f.vel, col: Vec3::new(0.45, 1.0, 0.5) });
    tally.foe_shots += 1;
    f.burst -= 1;
    f.cool = if f.burst > 0 { t::BURST_GAP * 1.6 } else { st.gap };
    if f.burst == 0 {
        f.volleys += 1;
    }
}
