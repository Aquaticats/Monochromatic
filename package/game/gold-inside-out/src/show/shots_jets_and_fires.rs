//! What:
//!     The shots in the air and the fires they start:
//!     bolts,
//!     shells,
//!     balls,
//!     missiles and bombs,
//!     enemy shots and their burst shells,
//!     the jets of flame behind a flamethrower,
//!     the fire on the ground and on burning buildings.
//! Why:
//!     All of them are read from the shot query or the fire list and drawn in the order they fly or burn,
//!     with the lists of pictures and lights the rest of the frame shares.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Draw every shot, then the flame jets between them, then the ground and building fires.
//! ```

/// What:
///     `use super::*;` brings everything the staying `show.rs` holds:
///     the frame lists `Sprites`,
///     `Lamps` and `Bits`,
///     the shot `Shot`,
///     `Sort` and `Gun`,
///     the fire list `Blaze`,
///     the helpers `gun_turn`,
///     `shade`,
///     `flame_size` and the tuning module `t`.
/// Why:
///     The shot painter switches on every kind of shot,
///     reads its velocity and fuse,
///     and the fire painter reads the burning patches and building sites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as show from './mod';
/// ```
use super::*;
/// What:
///     `use super::arms;` brings the `arms` module of the show folder,
///     which draws shells,
///     missiles,
///     bombs and the Scythe blade.
/// Why:
///     Shots of the heavier kinds are drawn by `arms::shot`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './arms';
/// ```
use super::arms;
/// What:
///     `use super::what_a_frame_is_drawn_with::{FrameDraw, cast};` brings the borrowed frame record and the shadow caster helper.
/// Why:
///     The shot painter appends through `FrameDraw` and casts the shadows of missiles and bombs with `cast`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cast, type FrameDraw } from './what_a_frame_is_drawn_with';
/// ```
use super::what_a_frame_is_drawn_with::{FrameDraw, cast};

/// What:
///     `shots` draws every shot in the air:
///     heavy bolts,
///     flame puffs skipped here,
///     shells,
///     balls,
///     missiles and big bombs through `arms::shot`,
///     small bombs,
///     bursting shells and enemy shots.
/// Why:
///     One pass over the shot query keeps their sprites and lights in the order the shots were spawned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shots(frame: FrameDraw, shots: Query<(Shot, Body)>): void {
///   // for each shot: draw its sort's picture, trail, glow, shade and light
/// }
/// ```
pub(super) fn shots(frame: &mut FrameDraw, shots: &Query<(&Shot, &Body)>) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let bits = &mut *frame.bits;
    let casters = &mut *frame.casters;
    let view = frame.view;
    let terrain = frame.terrain;
    let scroll = frame.scroll;
    let k = frame.k;
    let live = frame.live;
    let dt = frame.dt;
    let now = frame.now;

    // Shots.
    for (s, b) in shots {
        let pos = b.prev.lerp(b.pos, k);
        let dir = s.vel.normalize_or(Vec3::Y);
        match s.sort {
            Sort::Bolt { done, keep, .. } => {
                // Heavy bullets are thicker and hotter. After a bounce they turn green.
                let heavy = (keep - t::BOLT_KEEP[0]) / (t::BOLT_KEEP[3] - t::BOLT_KEEP[0]);
                let col = if done > 0 { Vec3::new(0.35, 1.75, 0.95) } else { Vec3::new(1.7, 1.12, 0.20).lerp(Vec3::new(2.4, 1.25, 0.55), heavy) };
                let long = (s.vel.length() * 0.043).clamp(3.0, 9.0 + 3.0 * heavy);
                out.streak(pos - dir * long, pos, 0.44 + 0.34 * heavy, col, 1.0, 0.0);
                if heavy > 0.0 {
                    out.halo(pos - dir * long * 0.3, 1.3 + heavy * 0.7, col, 0.22);
                }
                lamps.add(pos, col * 0.64, 15.0, 1.0 - (pos.y - scroll.y) * 0.002);
            }
            Sort::Flame { .. } => {}
            Sort::Slug { .. } | Sort::Ball { .. } | Sort::Missile { .. } | Sort::Bomb { big: 1.., .. } => {
                arms::shot(out, bits, lamps, terrain, s, b.id, pos, pos.y - scroll.y, live, dt, now);
                if matches!(s.sort, Sort::Missile { .. } | Sort::Bomb { .. }) {
                    cast(view, casters, Pic::Missile, pos, 2.8, gun_turn(dir), 0.7);
                }
            }
            Sort::Bomb { .. } => {
                out.picture(Pic::Mine, pos, 1.9, Quat::from_rotation_x(now * 9.0), Vec4::new(1.4, 1.2, 0.8, 1.0), 0.0, 1.4);
                out.halo(pos, 3.4, GOLD, 0.6);
                cast(view, casters, Pic::Mine, pos, 2.2, Quat::IDENTITY, 0.75);
            }
            Sort::Shell { fuse, .. } => {
                // It swells and turns white just before it bursts.
                let soon = (1.0 - fuse / 0.45).clamp(0.0, 1.0);
                let r = 2.1 + soon * 1.1;
                out.fired(Fired::Burr, pos, pos, r, RED, 1.0, 0.36 + soon * 0.34, b.id as f32);
                shade(out, terrain, pos, r * 1.25);
                lamps.add(pos, REDDISH * (1.4 + soon * 4.0), 22.0, 2.2);
                if live && bits.roll() < dt * 26.0 {
                    let mut p = Bit::new(Look::Smoke { heat: 0.0 }, pos - dir * r, Vec3::ZERO, 0.7, (0.7, 1.9), Vec3::new(0.09, 0.07, 0.08));
                    p.alpha = 0.55;
                    bits.add(p);
                }
            }
            Sort::Foe { by } => {
                let (shape, r, long, heart) = match by {
                    Gun::Crystal => (Fired::Splinter, 1.25, 4.2, 0.40),
                    Gun::Tank => (Fired::Slug, 1.45, 1.6, 0.42),
                    Gun::Boat => (Fired::Hoop, 1.55, 0.0, 0.0),
                    Gun::Wraith => (Fired::Dart, 1.15, 6.0, 0.34),
                    Gun::Scarab => (Fired::Bead, 1.20, 0.0, 0.44),
                };
                out.fired(shape, pos - dir * long, pos, r, RED, 1.0, heart, 0.0);
                shade(out, terrain, pos, r * 1.25);
                lamps.add(pos, REDDISH * 0.9, 13.0, 1.8);
            }
        }
    }
}

/// What:
///     `flame_jets` draws the puffs of each flamethrower's nozzle,
///     one behind the other,
///     adding more puffs between two shots so the jet reads as one stream:
///     the flame sprites,
///     the bright core close to the nozzle and the nozzle's light.
/// Why:
///     The nozzles' shots come in order of their owners,
///     so the puffs are sorted first and then each gap between two shots is filled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flameJets(frame: FrameDraw, shots: Query<(Shot, Body)>): void {
///   // sort flame shots, then for each puff fill the gap to the next with interpolated flames
/// }
/// ```
pub(super) fn flame_jets(frame: &mut FrameDraw, shots: &Query<(&Shot, &Body)>) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let k = frame.k;
    let now = frame.now;

    // Jets of flame: the puffs of a nozzle, one behind the other, with more of them drawn in between.
    let mut puffs: Vec<_> = shots.iter().filter_map(|(s, b)| if let Sort::Flame { age, hot, jet, .. } = s.sort { return Some(((s.foe, s.lead, jet), b.id, b.prev.lerp(b.pos, k), age, hot)) } else { return None }).collect();
    puffs.sort_unstable_by_key(|x| return (x.0, x.1));
    for (i, p) in puffs.iter().enumerate() {
        let next = puffs.get(i + 1).filter(|n| return n.0 == p.0 && n.3 < p.3 && p.3 - n.3 < 0.1 && n.2.distance(p.2) < 30.0);
        let hue = if p.0.0 { -1.0 } else { HUES[p.4 as usize] };
        let col = Vec3::new(1.9, 0.75, 0.16).lerp(Vec3::new(1.5, 1.35, 1.1), (hue * 2.0).clamp(0.0, 1.0)).lerp(Vec3::new(0.35, 0.85, 2.3), (hue * 2.0 - 1.0).max(0.0));
        let tint = if p.0.0 { REDDISH * 1.4 } else { col };
        let n = next.map_or(1, |n| return (n.2.distance(p.2) / (0.8 + flame_size(p.3) * 0.7)).ceil().clamp(1.0, 6.0) as i32);
        for j in 0..n {
            let u = j as f32 / n as f32;
            let (pos, age) = next.map_or((p.2, p.3), |after| return (p.2.lerp(after.2, u), p.3 + (after.3 - p.3) * u));
            let f = ((age + (k - 1.0) / 60.0) / t::FLAME_LIFE).clamp(0.0, 1.0);
            let name = p.1 as f32 + u * 0.83;
            // It flutters more the farther it is from the nozzle.
            let wild = Vec3::new((name * 5.1 + now * 9.0).sin(), (name * 3.7 + now * 7.0).sin(), (name * 4.3 - now * 8.0).cos()) * f * 1.5;
            let r = flame_size(f * t::FLAME_LIFE) * (1.25 + 0.35 * (name * 2.9).sin());
            out.flame(pos + wild, r, SOOT, 1.0 - f * f * f, name * 2.4 + f * 1.5, (name * 7.31) % 40.0, 0.15 + f * 0.6, 1.18 - 0.80 * f, hue);
            if f < 0.40 {
                // Close to the nozzle it is one bright jet.
                let back = next.map_or(pos, |to| return p.2.lerp(to.2, (u + 1.0 / n as f32).min(1.0)));
                out.streak(back, pos, 0.35 + f * 2.2, tint, (1.0 - f / 0.40) * 0.8, 1.0);
            }
        }
        if p.1 % 3 == 0 {
            lamps.add(p.2, Vec3::new(tint.x, tint.y * 0.72, tint.z) * 1.05 * (1.0 - 0.7 * p.3 / t::FLAME_LIFE), 30.0, 2.3);
        }
    }
}

/// What:
///     `fires` draws the fire on the ground and on burning buildings:
///     the flame tongues of burning patches and trees,
///     their light,
///     and the flames climbing the walls of each burning site with its larger lamp.
/// Why:
///     Both fires depend on the valley's scroll to cull what is off screen and on the terrain to stand their flames on the ground.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fires(frame: FrameDraw, blaze: Blaze): void {
///   // draw tongues and lights for burning ground patches, then flames and lights for burning sites
/// }
/// ```
pub(super) fn fires(frame: &mut FrameDraw, blaze: &Blaze) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let terrain = frame.terrain;
    let sites = frame.sites;
    let scroll = frame.scroll;
    let now = frame.now;

    // Fire on the ground, and the light of it on the land around.
    for (i, f) in blaze.list.iter().enumerate() {
        if (-40.0..230.0).contains(&(f.at.y - scroll.y)) {
            let half = crate::game::blaze::CELL * 0.5;
            for n in 0..if f.trees { 3 } else { 2 } {
                let seed = f.at.x * 0.731 + f.at.y * 1.237 + n as f32 * 3.71;
                let (a, b) = ((seed * 1.7).sin(), (seed * 2.9).cos());
                let high = f.high() * if f.trees { 3.6 } else { 2.3 } * (0.75 + 0.25 * (seed * 5.3).sin()) * (0.86 + 0.14 * (now * 11.0 + seed * 9.0).sin());
                if high > 0.3 {
                    let q = f.at + Vec3::new(a * half, b * half, 0.0);
                    out.tongue(q.with_z(terrain.solid(q.truncate()).min(f.at.z + 5.0)), high, seed.rem_euclid(17.0), 0.95);
                }
            }
        }
        if i % 3 == 0 && (-40.0..210.0).contains(&(f.at.y - scroll.y)) {
            let flick = 0.8 + 0.2 * (now * 13.0 + f.at.x * 3.1 + f.at.y).sin();
            lamps.add(f.at + Vec3::Z * 3.0, EMBER * 1.15 * f.high() * flick, 25.0, 1.7);
        }
    }
    for (i, s) in sites.list.iter().enumerate().filter(|x| return x.1.burns.on()) {
        let (at, k) = (terrain.sites[i], s.burns.left.min(1.0));
        if (-40.0..230.0).contains(&(at.pos.y - scroll.y)) {
            let flick = 0.8 + 0.2 * (now * 11.0 + i as f32).sin();
            // Flames climb the walls that you can see.
            for n in 0..11 {
                let seed = i as f32 * 1.37 + n as f32 * 2.399;
                let (across, up) = ((seed * 3.3).sin(), 0.06 + 0.80 * ((seed * 0.618).fract()));
                let grip = at.r * (1.0 - 0.35 * up);
                let from = if at.kind == Built::Wall { Quat::from_rotation_z(at.rot) * Vec3::new(across * at.r, -3.4, 0.0) } else { Vec3::new(across, -(1.0 - across * across).sqrt(), 0.0) * grip };
                let r = k * (1.9 + 1.5 * (seed * 4.1).sin().abs()) * (0.84 + 0.16 * (now * 12.0 + seed * 7.0).sin());
                out.tongue(at.pos.extend(at.base + at.tall * up) + from, r, seed.rem_euclid(17.0), 0.95 * k);
            }
            lamps.add((at.pos - Vec2::Y * at.r).extend(at.base + at.tall * 0.4), EMBER * 2.2 * k * flick, at.r * 3.0 + 14.0, 2.6);
        }
    }
}
