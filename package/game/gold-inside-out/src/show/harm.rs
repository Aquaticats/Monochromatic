//! Smoke and flames of what has taken a lot and still stands.
//! The marks on it are the shaders' work.
/// Import everything the effects module shares.
/// What:
///     This brings the shared types of the show module into scope,
///     such as `Sprites`,
///     `Lamps`,
///     `Bits`,
///     `Bit`,
///     `Look`,
///     `Vec3`,
///     `Terrain`,
///     `Sites`,
///     `Foe` and `t`.
/// Why:
///     Smoke goes out as `Bits`,
/// flames are `Sprites`,
/// and each fire lights what is near through `Lamps`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as show from './mod';
/// ```
use super::*;
/// Import the state of one building in the valley.
/// What:
///     `Live` is what happened to a building:
///     its hull,
///     how far it is built,
///     how far it has fallen,
///     and the fire that eats it.
/// Why:
///     The share of the hull that is gone decides how much smoke and flame the building shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Live } from '../game/sites';
/// ```
use crate::game::sites::Live;
/// Import the repeatable random numbers of the world's noise.
/// What:
///     `rand2(x, y, seed)` gives the same number from the same three inputs,
///     so every run draws the same fire.
/// Why:
///     The spots where a building burns must stay the same from frame to frame and run to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rand2 } from '../world/noise';
/// ```
use crate::world::noise::rand2;

/// The share of a building's hull that is gone.
/// A pad can't be harmed,
/// nor what is still being built.
/// What:
///     `fn share` turns the hull of a building into a number from 0 to 1,
///     where 1 is a building with nothing left.
/// Why:
///     The flames and the smoke of a building grow with the harm it has taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function share(s: Live, kind: Built): number
/// ```
pub fn share(s: &Live, kind: Built) -> f32 {
    let full = t::site_stats(kind).hull;
    if full.is_finite() && s.built >= 1.0 { return (1.0 - s.hull / full).clamp(0.0, 1.0) } else { return 0.0 }
}

/// Where building `i` burns:
/// the same places every time,
/// one after the other as it gets worse.
/// Each comes with how big the flame is there,
/// in units.
/// What:
///     `fn spots` returns an iterator of `(Vec3, f32)` pairs,
///     one per flame that is burning now,
///     or none while the harm is low.
/// Why:
///     The flames and the smoke of one building must come from the same places,
///     so the fire grows in one spot instead of jumping around.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function* spots(terrain: Terrain, i: number, harm: number): Generator<[Vec3, number]>
/// ```
fn spots(terrain: &Terrain, i: usize, harm: f32) -> impl Iterator<Item = (Vec3, f32)> + '_ {
    let s = terrain.sites[i];
    // A needle has room for two.
    let most = ((s.r * 0.5) as usize).clamp(2, 6);
    let n = ((harm - 0.60) / 0.36).clamp(0.0, 1.0) * most as f32;
    return (0..most).filter(move |&k| return (k as f32) < n).map(move |k| {
        let (a, b, c) = (rand2(i as i32, k as i32, 401), rand2(i as i32, k as i32, 402), rand2(i as i32, k as i32, 403));
        let p = if s.kind == Built::Wall {
            Vec2::new((a * 2.0 - 1.0) * 0.85 * s.r, (b - 0.5) * 3.0)
        } else {
            // More of them on the side that you see.
            let turn = (a * 1.3 + 1.05) * std::f32::consts::PI - s.rot;
            Vec2::new(turn.cos(), turn.sin()) * s.r * (0.25 + 0.50 * b)
        };
        let (sn, cs) = s.rot.sin_cos();
        let at = s.pos + Vec2::new(p.x * cs - p.y * sn, p.x * sn + p.y * cs);
        // It grows after it started.
        return (at.extend(terrain.surface(at) - 0.6), (1.5 + 1.5 * c) * (0.45 + 0.55 * (n - k as f32).min(1.0)))
    })
}

/// Flames on a building that is nearly gone,
/// and their light.
/// What:
///     `fn fires` draws one flame at each of the building's burning spots,
///     and adds one lamp where the fire is.
/// Why:
///     A building that is nearly gone must look as if it is burning,
///     at night and in the day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fires(out: Sprites, lamps: Lamps, terrain: Terrain, i: number, harm: number, now: number): void
/// ```
pub fn fires(out: &mut Sprites, lamps: &mut Lamps, terrain: &Terrain, i: usize, harm: f32, now: f32) {
    let (mut mid, mut all) = (Vec3::ZERO, 0.0);
    for (k, (at, big)) in spots(terrain, i, harm).enumerate() {
        let seed = i as f32 * 1.7 + k as f32 * 2.3;
        out.tongue(at, big * (0.90 + 0.10 * (now * 11.0 + seed * 5.0).sin()), seed.rem_euclid(17.0), 0.95);
        mid += at * big;
        all += big;
    }
    if all > 0.0 {
        let near = mid / all - Vec3::Y * 2.0 + Vec3::Z * 3.0;
        lamps.add(near, EMBER * (0.25 * all).min(1.7) * (0.85 + 0.15 * (now * 13.0 + i as f32).sin()), 16.0 + terrain.sites[i].r * 0.9, 1.3);
    }
}

/// Smoke from buildings:
/// thin at half their hull,
/// thick and black before they fall.
/// What:
///     `fn smoke` adds a puff now and then to the smoke of every building,
///     out of one of its fires or out of its roof.
/// Why:
///     A building on fire shows it from far away,
///     and the smoke thickens as the hull is worn down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function smoke(bits: Bits, terrain: Terrain, sites: Sites, scroll: number, dt: number): void
/// ```
pub fn smoke(bits: &mut Bits, terrain: &Terrain, sites: &Sites, scroll: f32, dt: f32) {
    for (i, s) in sites.list.iter().enumerate() {
        let at = terrain.sites[i];
        let harm = share(s, at.kind);
        if s.fall.is_some() || harm < 0.42 || !(-30.0..200.0).contains(&(at.pos.y - scroll)) {
            continue;
        }
        let much = (harm - 0.42) / 0.58;
        if bits.roll() > dt * (1.4 + 3.6 * much) {
            continue;
        }
        // Out of one of its fires, or out of the roof.
        let list: Vec<_> = spots(terrain, i, harm).collect();
        let from = match list.get((bits.roll() * list.len() as f32) as usize) {
            Some(x) => x.0 + Vec3::Z * x.1 * 1.4,
            None => {
                let p = at.pos + Vec2::new(rand2(i as i32, 7, 404) - 0.5, rand2(i as i32, 8, 404) - 0.6) * at.r;
                p.extend(terrain.surface(p))
            }
        };
        let big = 0.8 + 0.9 * much;
        let mut b = Bit::new(Look::Smoke { heat: 0.0 }, from, Vec3::new(bits.within(1.0, 3.2), bits.within(-0.4, 0.6), bits.within(5.0, 8.0)), bits.within(1.7, 2.7), (1.1 * big, bits.within(3.4, 4.8) * big), Vec3::new(0.17, 0.15, 0.18).lerp(Vec3::new(0.060, 0.050, 0.070), much));
        b.alpha = 0.34 + 0.26 * much;
        bits.add(b);
    }
}

/// The same for machines.
/// Crystal does not burn:
/// it throws off splinters.
/// What:
///     `fn machine` adds smoke and sparks to an enemy machine that is nearly gone,
///     and flames at its back when it is about to break.
/// Why:
///     The player can see which machine to finish without reading a health bar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machine(out: Sprites, bits: Bits, lamps: Lamps, dt: number, f: Foe, at: Vec3, turn: Quat, harm: number, now: number): void
/// ```
#[allow(clippy::too_many_arguments)]
pub fn machine(out: &mut Sprites, bits: &mut Bits, lamps: &mut Lamps, dt: f32, f: &Foe, at: Vec3, turn: Quat, harm: f32, now: f32) {
    let st = f.stats();
    if harm < 0.5 {
        return;
    }
    let much = (harm - 0.5) * 2.0;
    if matches!(f.kind, FoeKind::Crystal { .. } | FoeKind::Prism { .. }) {
        if bits.roll() < dt * (3.0 + 9.0 * much) {
            let v = bits.way() * 5.0 + Vec3::Z * 5.0;
            let mut p = Bit::new(Look::Spark, at + bits.way() * st.size * 0.6, v, bits.within(0.4, 0.8), (0.26, 0.10), Vec3::new(1.25, 1.05, 1.35));
            p.fall = 24.0;
            bits.add(p);
        }
        return;
    }
    if bits.roll() < dt * (8.0 + 14.0 * much) {
        let mut s = Bit::new(Look::Smoke { heat: 0.4 }, at + Vec3::Z * 1.5, f.vel * 0.5 + Vec3::Z * 5.0, 0.9, (0.9, 2.2 + 1.2 * much), Vec3::new(0.08, 0.06, 0.09));
        s.alpha = 0.5 + 0.3 * much;
        bits.add(s);
    }
    // What drives or sails burns at the back when it is nearly gone.
    if harm > 0.72 && matches!(f.kind, FoeKind::Tank | FoeKind::Golem | FoeKind::Boat) && !f.burns.on() {
        let big = st.size * (0.12 + 0.13 * ((harm - 0.72) / 0.28));
        let places = match f.kind {
            FoeKind::Golem => [Vec3::new(0.46, -0.05, 0.40), Vec3::new(-0.16, 0.28, 0.02)],
            FoeKind::Boat => [Vec3::new(0.03, -0.40, 0.20), Vec3::new(-0.04, 0.42, 0.16)],
            _ => [Vec3::new(0.10, -0.52, 0.20), Vec3::new(-0.30, 0.30, 0.20)],
        };
        for (k, p) in places.into_iter().enumerate().take(if harm < 0.86 { 1 } else { 2 }) {
            let which = k as f32;
            out.tongue(at + turn * (p * st.size), big * (1.0 - 0.25 * which) * (0.90 + 0.10 * (now * 13.0 + which * 3.0 + f.age).sin()), (st.size + which * 5.1).rem_euclid(17.0), 0.95);
        }
        lamps.add(at + turn * (places[0] * st.size) + Vec3::Z * big * 1.5, EMBER * 0.5, st.size * 2.2, 1.2);
    }
}
