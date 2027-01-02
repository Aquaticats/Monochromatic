//! The coarse bare land and the helpers that grow it before anything stands on it.
//!
//! What:
//!     `threads` and `par_rows` split rows of work across threads,
//!     `Low` is the coarse land grid of height and rock,
//!     `bspline` gives the cubic sample weights,
//!     `land` computes the large shapes of the valley,
//!     `grow_trees` scatters trees,
//!     crystals and boulders,
//!     and `bumps` adds small ground detail.
//! Why:
//!     These formulas run once when the valley is grown and need no part of the finished terrain,
//!     so they sit before the `Terrain` methods that call them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export parRows, Low, bspline, land, growTrees, bumps
//! ```

/// What:
///     `super::land_types_and_measures::*` brings the shared land names used here into scope:
///     `Tree` and `TreeState`,
///     `WATER`,
///     `HALF_W` and `UNITS_W`,
///     and the colour helpers `hex` and `mix3`.
/// Why:
///     Growing the coarse land builds tree records and colours,
///     and `Low::at` uses the map's half width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as landTypes from './land_types_and_measures';
/// ```
use super::land_types_and_measures::*;
/// What:
///     `Site` is the record in `super::buildings` that places one building in the valley with its kind,
///     position,
///     radius and base height.
/// Why:
///     `grow_trees` keeps trees away from building sites and reads each site's radius.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Site } from './buildings';
/// ```
use super::super::buildings::Site;
/// What:
///     `Level` is the record in `super::level` that describes the one stage of the game:
///     its seed,
///     ridges,
///     lakes,
///     roads and building sites.
/// Why:
///     The land shape formulas read ridges,
///     lakes and the seed from the level,
///     and the river shape functions place the river and its width in the valley.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { riverW, riverX } from './level';
/// ```
use super::super::level::{Level, river_w, river_x};
/// What:
///     `super::noise::*` brings the deterministic noise functions into scope:
///     `fbm`,
///     `ridged`,
///     `noise`,
///     `rand2`,
///     `smoothstep` and `lerp`.
/// Why:
///     The valley shape and tree scattering are built from these repeatable formulas so every run grows the same land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as noise from './noise';
/// ```
use super::super::noise::*;
/// What:
///     `Same` is the trait that gives `f32` the deterministic `power` and `expo` of this game.
/// Why:
///     The land ridges use `power` and their falloff uses `expo`,
///     and the valley must grow the same way on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Deterministic Math.pow and Math.exp wrappers from '../maths'.
/// ```
use crate::maths::Same;
/// What:
///     `vec2` from Bevy's math module builds a flat valley-floor point from two floats.
/// Why:
///     Tree positions are built as `vec2(x, y)` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function vec2(x: number, y: number): [number, number] { return [x, y]; }
/// ```
use bevy::math::vec2;

/// What:
///     `threads` returns how many worker threads the terrain helpers use,
///     the computer's available parallelism clamped between 1 and 16.
/// Why:
///     Growing and painting split rows across these threads,
///     and capping at 16 keeps the work split sensible on very wide machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function threads(): number { return Math.min(16, Math.max(1, navigator.hardwareConcurrency ?? 4)); }
/// ```
fn threads() -> usize {
    return std::thread::available_parallelism().map_or(4, |n| return n.get()).clamp(1, 16)
}

/// Split `data` into runs of whole rows and fill them side by side.
pub(super) fn par_rows<T: Send>(data: &mut [T], row_len: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    if data.len() < 40_000 {
        // A crater or a building, in the middle of a fight: starting threads for it and waiting for the last
        // of them takes longer than the work, above all on a computer that is busy with other things.
        return f(0, data);
    }
    let rows = data.len() / row_len;
    let per = rows.div_ceil(threads() * 4).max(8);
    let jobs = std::sync::Mutex::new(data.chunks_mut(per * row_len).enumerate());
    std::thread::scope(|s| {
        for _ in 0..threads() {
            s.spawn(|| {
                loop {
                    let job = jobs.lock().expect("nothing panics while the job list is held").next();
                    let Some((i, chunk)) = job else { break };
                    f(i * per, chunk);
                }
            });
        }
    });
}

/// What:
///     `bspline` returns the four cubic B-spline sample weights for position `t` between 0 and 1.
/// Why:
///     Both height interpolation and height detail blend four neighbouring samples
///     with these weights so the ground is smooth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bspline(t: number): number[] { const t2 = t * t; const t3 = t2 * t; return [(1 - 3*t + 3*t2 - t3) / 6, (4 - 6*t2 + 3*t3) / 6, (1 + 3*t + 3*t2 - 3*t3) / 6, t3 / 6]; }
/// ```
pub(super) fn bspline(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    return [(1.0 - 3.0 * t + 3.0 * t2 - t3) / 6.0, (4.0 - 6.0 * t2 + 3.0 * t3) / 6.0, (1.0 + 3.0 * t + 3.0 * t2 - 3.0 * t3) / 6.0, t3 / 6.0]
}

/// Large shapes of the land:
/// height,
/// and how rocky it is.
pub(super) fn land(level: &Level, x: f32, y: f32) -> (f32, f32) {
    let s = level.seed;
    let wob = fbm(x / 58.0, y / 58.0, s + 1, 3);
    let edge = x.abs() + 13.0 * noise(y / 64.0, x.signum() * 9.5, s + 2) + 9.0 * wob;
    let side = smoothstep(58.0, 122.0, edge);
    let wx = x + 24.0 * fbm(x / 92.0, y / 92.0, s + 3, 3);
    let wy = y + 24.0 * fbm(x / 92.0, y / 92.0, s + 4, 3);
    let m = ridged(wx / 118.0, wy / 118.0, s + 5, 5);
    let hills = fbm(wx / 60.0, wy / 60.0, s + 6, 4);
    let knolls = ridged(wx / 74.0, wy / 74.0, s + 7, 3);
    let low = WATER + 3.2 + 8.0 * (hills + 0.22).max(-0.35) + 13.0 * knolls * knolls * smoothstep(14.0, 62.0, x.abs());
    let high = 14.0 + 78.0 * m.power(1.35);
    let mut h = lerp(low, high, side);
    let mut rock = side * smoothstep(12.0, 30.0, h);
    for r in &level.ridges {
        let d = (y - r.y + 15.0 * noise(x / 46.0, r.y, s + 8)) / r.thick;
        if d.abs() > 2.6 {
            continue;
        }
        let along = (-1.5 * d * d).expo();
        let px = river_x(r.y);
        let gap = smoothstep(r.pass_w * 0.5, r.pass_w * 0.5 + 15.0, (x - px).abs() + 3.0 * noise(x / 9.0, y / 9.0, s + 9));
        let crest = r.tall * (0.86 + 0.30 * noise(x / 23.0, r.y + 3.0, s + 10)) * (0.75 + 0.5 * ridged(wx / 40.0, wy / 40.0, s + 11, 3));
        let bump = crest * along * gap;
        if bump > 0.0 {
            // Blend the two heights instead of taking the larger one, so no crease shows.
            let k = 6.0;
            let t = (0.5 + 0.5 * (bump - h) / k).clamp(0.0, 1.0);
            h = lerp(h, bump, t) + k * t * (1.0 - t);
            rock = rock.max(along * gap * smoothstep(8.0, 20.0, bump));
        }
    }
    // Terraces in the rock.
    let st = 5.2;
    let f = h / st;
    let terr = (f.floor() + smoothstep(0.30, 0.90, f.fract())) * st;
    h = lerp(h, terr, 0.55 * rock);
    // Water cuts through everything.
    let bed = WATER - 3.4;
    let dr = (x - river_x(y)).abs() / river_w(y) + 0.16 * wob;
    let open = smoothstep(90.0, 130.0, y);
    let t = smoothstep(0.62, 1.55, dr);
    let near = WATER + 0.6 + (dr - 1.0).max(0.0) * 17.0;
    h = lerp(h, lerp(bed, h.min(near), t), open);
    let mut lake = 9.0f32;
    for l in &level.lakes {
        let e = ((vec2(x, y) - l.pos) / l.size).length() + 0.30 * fbm(x / 34.0, y / 34.0, s + 12, 3);
        lake = lake.min(e);
    }
    if lake < 1.6 {
        let blend = smoothstep(0.74, 1.16, lake);
        h = lerp(bed - 1.0, h.min(WATER + 0.6 + (lake - 0.95).max(0.0) * 70.0), blend);
    }
    return (h, rock * smoothstep(WATER + 1.0, WATER + 6.0, h))
}

/// What:
///     `grow_trees` scatters trees,
///     crystal shards and boulders across the valley on a jittered grid,
///     skipping water,
///     steep rock,
///     roads,
///     walks and building sites,
///     and returns the list of trees.
/// Why:
///     Trees are grown once from the level seed so every run has the same forest
///     and later fires can change their states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function growTrees(level: Level, low: Low, sites: Site[], len: number): Tree[] { /* scatter trees on a jittered grid */ }
/// ```
pub(super) fn grow_trees(level: &Level, low: &Low, sites: &[Site], len: usize) -> Vec<Tree> {
    let s = level.seed;
    let step = 4.4;
    let (nx, ny) = ((UNITS_W as f32 / step) as i32, (len as f32 / step) as i32);
    let mut out = Vec::new();
    for j in 1..ny {
        for i in 1..nx {
            let x = (i as f32 + rand2(i, j, s + 40) * 0.95) * step - HALF_W;
            let y = (j as f32 + rand2(i, j, s + 41) * 0.95) * step;
            let p = vec2(x, y);
            let z = low.at(p);
            if z < WATER + 0.8 {
                continue;
            }
            let slope = (low.at(p + vec2(2.0, 0.0)) - z).abs().max((low.at(p + vec2(0.0, 2.0)) - z).abs()) / 2.0;
            let wood = fbm(x / 41.0, y / 41.0, s + 42, 3);
            let pick = rand2(i, j, s + 43);
            let near = sites.iter().any(|q| return p.distance(q.pos) < q.r * q.kind.reach() + 5.0);
            if near || level.roads.iter().any(|r| return r.distance(p) < 7.5) || level.walks.iter().any(|r| return r.distance(p) < 12.0) {
                continue;
            }
            let part = (y / len as f32 + 0.10 * wood).clamp(0.0, 1.0);
            let big = 0.75 + 0.55 * rand2(i, j, s + 44);
            let hue = rand2(i, j, s + 45);
            if pick > 0.988 && z < 60.0 {
                // Glowing crystal shards.
                let c = if hue > 0.5 { hex(0x5af0dc) } else { hex(0xff7fd8) };
                out.push(Tree::new(p, z, 0.9 * big, 5.0 * big + 1.5, 2, c, 0.75));
            } else if pick > 0.955 && slope < 0.9 {
                out.push(Tree::new(p, z, 1.6 * big, 1.8 * big, 3, mix3(hex(0x6a5c86), hex(0x8f7fa8), hue), 0.0));
            } else if slope < 0.62 && z < 46.0 && pick < smoothstep(0.02, 0.42, wood) * 0.92 {
                let pine = fbm(x / 29.0, y / 29.0, s + 46, 2) > 0.0 || z > 22.0;
                let warm = smoothstep(0.35, 0.75, part);
                let a = mix3(hex(0x1d6a5c), hex(0x4a3f92), warm);
                let b = mix3(hex(0x57ad74), hex(0xb0508e), warm);
                let mut c = mix3(a, b, hue);
                if rand2(i, j, s + 47) > 0.90 {
                    c = mix3(hex(0xf08fb6), hex(0xf4b56a), hue);
                }
                let (r, tall) = if pine { (1.75 * big, 6.8 * big) } else { (2.1 * big, 4.6 * big) };
                out.push(Tree::new(p, z, r, tall, pine as u8, c, 0.0));
            }
        }
    }
    return out
}

/// Small bumps on the land.
pub(super) fn bumps(x: f32, y: f32, z: f32, rock: f32, s: u32) -> f32 {
    let dry = smoothstep(WATER - 0.4, WATER + 1.6, z);
    if dry <= 0.0 {
        return 0.0;
    }
    let mut v = dry * (1.0 - rock) * (0.20 * noise(x / 3.3, y / 3.3, s + 20) + 0.10 * noise(x / 1.4, y / 1.4, s + 21));
    if rock > 0.02 {
        v += dry * rock * (1.7 * (0.32 - noise(x / 8.5, y / 8.5, s + 22).abs()) + 0.8 * (0.3 - noise(x / 3.1, y / 3.1, s + 23).abs()));
    }
    return v
}
