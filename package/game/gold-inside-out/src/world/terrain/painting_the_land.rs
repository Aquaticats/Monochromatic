//! How the valley gets its colours and its open-sky darkening.
//!
//! What:
//!     The `Terrain` methods `paint` and `open_sky`:
//!     painting ground,
//!     rock,
//!     water,
//!     glowing veins,
//!     flowers,
//!     trees,
//!     roads and building ground into the colour array,
//!     and working out how much sky each cell sees.
//! Why:
//!     Growing the land and later scars both need the same colour rules,
//!     and the open-sky values feed the normal texture's shading.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Terrain.prototype methods: paint, openSky
//! ```

/// What:
///     `super::land_types_and_measures::*` brings the shared land names used here into scope:
///     `Terrain`,
///     `Tree`,
///     the map constants,
///     `WATER`,
///     `HALF` and the colour helpers `hex` and `mix3`.
/// Why:
///     Painting reads the height array and writes the colour array using these constants and colours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as landTypes from './land_types_and_measures';
/// ```
use super::land_types_and_measures::*;
/// What:
///     `super::land_before_game::*` brings the coarse land helper names used here into scope:
///     `Low` and `par_rows`.
/// Why:
///     Painting reads rock amounts from `Low` and fills colour rows in parallel with `par_rows`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as landBefore from './land_before_game';
/// ```
use super::land_before_game::*;
/// What:
///     `Kind` is the enum in `super::buildings` that names every building kind,
///     including walls.
/// Why:
///     Painting the trodden earth around a building treats a wall differently from other sites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind } from './buildings';
/// ```
use super::super::buildings::Kind;
/// What:
///     `Level` is the record in `super::level` that describes the stage,
///     including its seed,
///     roads and building sites.
/// Why:
///     Painting uses the seed and roads for its colour patterns and ruts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Level } from './level';
/// ```
use super::super::level::Level;
/// What:
///     `super::noise::*` brings the deterministic noise functions into scope:
///     `noise`,
///     `fbm`,
///     `rand2`,
///     `smoothstep` and `lerp`.
/// Why:
///     Ground colours,
///     veins,
///     flowers and ruts are made from these repeatable patterns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as noise from './noise';
/// ```
use super::super::noise::*;
/// What:
///     `Same` is the trait that gives `f32` the deterministic `sine` and `cosine` of this game.
/// Why:
///     Bands of rock and veins use `sine` so the colours are the same on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Deterministic Math.sin wrappers from '../maths'.
/// ```
use crate::maths::Same;
/// What:
///     Two flat vector names from Bevy's math module:
///     `Vec2` is a point on the valley floor,
///     and `vec2(x, y)` builds one.
/// Why:
///     Building ground and road stamps work at flat valley-floor points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Vec2 = [number, number]; function vec2(x: number, y: number): Vec2 { return [x, y]; }
/// ```
use bevy::math::{Vec2, vec2};

/// What:
///     The `impl Terrain` block paints the valley and works out how open the sky is:
///     `paint` fills colours,
///     glow,
///     trees,
///     roads and building ground,
///     and `open_sky` darkens spots below their surroundings.
/// Why:
///     Growing and scars both need these two land methods to keep the colour and sky data current.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Terrain {
///   paint(level: Level, low: Low, trees: Tree[]): void;
///   openSky(x0: number, x1: number, y0: number, y1: number): void;
/// }
/// ```
impl Terrain {
    /// What:
    ///     `Terrain::paint` fills the colour and glow array for the whole valley:
    ///     meadow,
    ///     heath and ash bands,
    ///     rock,
    ///     sand and water,
    ///     glowing veins,
    ///     flowers,
    ///     trees,
    ///     road ruts and trodden earth around building sites.
    /// Why:
    ///     Growing calls it once so the colour texture already matches the grown heights,
    ///     and scars later repaint changed spots with the same palette helpers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// paint(level: Level, low: Low, trees: Tree[]): void { /* fill this.col */ }
    /// ```
    pub(super) fn paint(&mut self, level: &Level, low: &Low, trees: &[Tree]) {
        let s = level.seed;
        let len = self.rows as f32 / CELLS as f32;
        let h = &self.h;
        let sites = &self.sites;
        let rows = self.rows;
        let mut col = std::mem::take(&mut self.col);
        par_rows(&mut col, HALF, |y0, chunk| {
            let n = chunk.len() / HALF;
            for j in 0..n {
                let y = (y0 + j) as f32 * 0.5;
                for i in 0..HALF {
                    let x = i as f32 * 0.5 - HALF_W;
                    let at = |a: usize, b: usize| return h[b.min(rows - 1) * MAP_W + a.min(MAP_W - 1)] as f32 / H_SCALE;
                    let (cx, cy) = (i * 2, (y0 + j) * 2);
                    let z = at(cx, cy);
                    let slope = vec2(at(cx + 4, cy) - at(cx.saturating_sub(4), cy), at(cx, cy + 4) - at(cx, cy.saturating_sub(4))).length() * 0.5;
                    let k = low.idx((x + HALF_W) as i32, y as i32);
                    let rock = low.rock[k];
                    let g = fbm(x / 24.0, y / 24.0, s + 60, 3);
                    let fine = noise(x / 2.3, y / 2.3, s + 61);
                    let part = (y / len + 0.10 * g).clamp(0.0, 1.0);
                    // The valley turns from teal meadows to violet heath to rose ash.
                    let m1 = mix3(hex(0x1c5d5c), hex(0x4a9d6e), 0.5 + g * 0.9);
                    let m2 = mix3(hex(0x35457f), hex(0x5a7f9a), 0.5 + g * 0.9);
                    let m3 = mix3(hex(0x5a3a72), hex(0x9a5f86), 0.5 + g * 0.9);
                    let mut c = mix3(m1, m2, smoothstep(0.30, 0.52, part));
                    c = mix3(c, m3, smoothstep(0.58, 0.80, part));
                    c = mix3(c, [c[0] * 1.25, c[1] * 1.25, c[2] * 1.2], 0.5 + 0.5 * fine);
                    // Rock, paler with height, with bands.
                    let band = 0.5 + 0.5 * ((z + 5.0 * g + 1.2 * fine) * 1.1).sine();
                    let r0 = mix3(mix3(hex(0x3d3a72), hex(0x7a5f96), 0.5 + 0.9 * g), hex(0x8d74a6), band * 0.30);
                    let r1 = mix3(r0, hex(0xe2d0f4), smoothstep(34.0, 62.0, z + 7.0 * g));
                    let rk = (rock * 1.15 + smoothstep(0.75, 1.5, slope) * 0.8).clamp(0.0, 1.0);
                    c = mix3(c, r1, rk);
                    // Sand by the water, dark bed below it.
                    let sand = (1.0 - smoothstep(WATER + 0.3, WATER + 1.7, z + 0.6 * g)) * (1.0 - rk * 0.7);
                    c = mix3(c, hex(0xd3ab9c), sand * 0.85);
                    if z < WATER {
                        c = mix3(hex(0x8fae9f), hex(0x1d4a68), (WATER - z) / 2.6);
                    }
                    let mut glow = 0.0;
                    // Veins of light run through the soil.
                    if z > WATER + 0.25 {
                        let v = (fbm(x / 47.0, y / 47.0, s + 62, 4)).abs();
                        let on = smoothstep(-0.08, 0.10, noise(x / 60.0, y / 60.0, s + 63));
                        let vein = (1.0 - smoothstep(0.004, 0.013, v)) * on * (1.0 - smoothstep(0.9, 1.8, slope));
                        if vein > 0.0 {
                            let vc = mix3(hex(0x4df2d2), hex(0xff8ad8), smoothstep(0.62, 0.80, part));
                            c = mix3(c, vc, vein);
                            glow = vein * 0.55;
                        }
                        // Flowers.
                        let bloom = smoothstep(0.12, 0.45, fbm(x / 19.0, y / 19.0, s + 64, 2)) * (1.0 - rk);
                        if rand2(i as i32, (y0 + j) as i32, s + 65) < 0.06 * bloom {
                            let f = rand2(i as i32, (y0 + j) as i32, s + 66);
                            c = if f < 0.45 { hex(0xffc3e6) } else if f < 0.8 { hex(0xffe49a) } else { hex(0x9ffcf0) };
                            glow = glow.max(0.10);
                        }
                    }
                    let q = |v: f32| return (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    chunk[j * HALF + i] = [q(c[0]), q(c[1]), q(c[2]), q(glow)];
                }
            }
            let (ya, yb) = (y0 as f32 * 0.5, (y0 + n) as f32 * 0.5);
            let mut dab = |p: Vec2, reach: f32, g: &dyn Fn(Vec2, [u8; 4]) -> [u8; 4]| {
                if p.y + reach < ya || p.y - reach > yb {
                    return;
                }
                let x0 = (((p.x - reach + HALF_W) * 2.0) as i32).clamp(0, HALF as i32 - 1) as usize;
                let x1 = (((p.x + reach + HALF_W) * 2.0) as i32 + 1).clamp(0, HALF as i32 - 1) as usize;
                let r0 = (((p.y - reach) * 2.0) as i32 - y0 as i32).clamp(0, n as i32) as usize;
                let r1 = (((p.y + reach) * 2.0) as i32 + 2 - y0 as i32).clamp(0, n as i32) as usize;
                for j in r0..r1 {
                    for i in x0..=x1 {
                        let v = &mut chunk[j * HALF + i];
                        *v = g(vec2(i as f32 * 0.5 - HALF_W, (y0 + j) as f32 * 0.5), *v);
                    }
                }
            };
            let q8 = |v: f32| return (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            for t in trees {
                dab(t.p, t.r + 0.8, &|p, old| {
                    let d = p.distance(t.p) / t.r;
                    if d > 1.18 {
                        return old;
                    }
                    let lift = 0.62 + 0.55 * (1.0 - d).max(0.0);
                    return [q8(t.col[0] * lift), q8(t.col[1] * lift), q8(t.col[2] * lift), q8(t.glow)]
                });
            }
            // Wheel ruts on the roads.
            for r in &level.roads {
                let mid = (r.a + r.b) * 0.5;
                dab(mid, r.a.distance(r.b) * 0.5 + 6.0, &|p, old| {
                    let k = 1.0 - smoothstep(3.0, 5.2, r.distance(p) + 1.2 * noise(p.x / 2.5, p.y / 2.5, 6));
                    if k <= 0.0 {
                        return old;
                    }
                    let side = (r.b - r.a).normalize().perp();
                    let rut = (((p - r.a).dot(side).abs() - 1.9).abs() < 0.5) as u32 as f32;
                    let e = mix3(hex(0x9a7d86), hex(0x5e4a66), rut);
                    let o = [old[0] as f32 / 255.0, old[1] as f32 / 255.0, old[2] as f32 / 255.0];
                    let c = mix3(o, e, k * 0.85);
                    return [q8(c[0]), q8(c[1]), q8(c[2]), (old[3] as f32 * (1.0 - k)) as u8]
                });
            }
            // Trodden earth around the buildings.
            for b in sites {
                dab(b.pos, b.reach() + 7.0, &|p, old| {
                    let l = b.to_local(p);
                    let d = if b.kind == Kind::Wall { vec2((l.x.abs() - b.r).max(0.0), l.y).length() - 3.0 } else { l.length() - b.r * b.kind.reach().min(1.3) };
                    let k = 1.0 - smoothstep(0.0, 6.0, d + 2.0 * noise(p.x / 3.0, p.y / 3.0, 5));
                    if k <= 0.0 {
                        return old;
                    }
                    let e = hex(0x6d5a78);
                    let o = [old[0] as f32 / 255.0, old[1] as f32 / 255.0, old[2] as f32 / 255.0];
                    let c = mix3(o, e, k * 0.8);
                    return [q8(c[0]), q8(c[1]), q8(c[2]), (old[3] as f32 * (1.0 - k)) as u8]
                });
            }
        });
        self.col = col;
    }

    /// Darken spots that sit below their surroundings.
    pub(super) fn open_sky(&mut self, x0: usize, x1: usize, y0: usize, y1: usize) {
        if self.unseen {
            return;
        }
        let len = self.rows / CELLS;
        let at = |x: i32, y: i32| {
            let clipped_x = x.clamp(0, UNITS_W as i32 - 1) as usize;
            let clipped_y = y.clamp(0, len as i32 - 1) as usize;
            return self.h[clipped_y * CELLS * MAP_W + clipped_x * CELLS] as f32 / H_SCALE
        };
        let w = x1 - x0;
        let mut out = vec![0u8; w * (y1 - y0)];
        let fill = |r0: usize, chunk: &mut [u8]| {
            for (j, row) in chunk.chunks_mut(w).enumerate() {
                let y = (y0 + r0 + j) as i32;
                for (i, v) in row.iter_mut().enumerate() {
                    let x = (x0 + i) as i32;
                    let z = at(x, y).max(WATER);
                    let mut o = 0.0;
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                        let mut best = 0.0f32;
                        for d in [2, 5, 10] {
                            let dist = d as f32 * if dx != 0 && dy != 0 { 1.41 } else { 1.0 };
                            best = best.max(((at(x + dx * d, y + dy * d) - z) / dist).min(3.0) * (1.0 - d as f32 * 0.035));
                        }
                        // Share of this slice of sky that is hidden.
                        o += best / (1.0 + best * best).sqrt();
                    }
                    *v = ((1.0 - 0.80 * o / 8.0) * 255.0) as u8;
                }
            }
        };
        if y1 - y0 > 200 {
            par_rows(&mut out, w, fill);
        } else {
            // Around one building, in every step while it falls: starting threads would take longer.
            fill(0, &mut out);
        }
        for (j, row) in out.chunks(w).enumerate() {
            let a = (y0 + j) * UNITS_W + x0;
            self.ao[a..a + w].copy_from_slice(row);
        }
    }
}
