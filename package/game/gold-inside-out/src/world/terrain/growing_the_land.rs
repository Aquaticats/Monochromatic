//! How the valley is grown from a level.
//!
//! What:
//!     The `Terrain` methods `bare_row`,
//!     `grow`,
//!     `find_tops` and `top`:
//!     sampling bare heights,
//!     leveling ground under buildings and roads,
//!     growing trees,
//!     building the fine height map,
//!     and filling the coarse pilot top grid.
//! Why:
//!     The whole stage is built once at start-up,
//!     and these methods are the step that turns a `Level` into a live `Terrain`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Terrain.prototype methods: bareRow, grow, findTops, top
//! ```

/// What:
///     `super::land_types_and_measures::*` brings the shared land names used here into scope:
///     `Terrain`,
///     its `Tops` and `Falling` records,
///     the map constants and `Built`,
///     and `WATER`.
/// Why:
///     `grow` builds a `Terrain` out of these records and constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as landTypes from './land_types_and_measures';
/// ```
use super::land_types_and_measures::*;
/// What:
///     `super::land_before_game::*` brings the coarse-land helpers used here into scope:
///     `par_rows`,
///     `Low` with its `LM` margin,
///     `bspline`,
///     `land`,
///     `grow_trees` and `bumps`.
/// Why:
///     Growing the fine map samples the coarse grid,
///     scatters trees and adds bumps with these functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as landBefore from './land_before_game';
/// ```
use super::land_before_game::*;
/// What:
///     Two names from `super::buildings`:
///     `Kind` is the enum of building kinds,
///     and `profile` gives a standing building's height above its base.
/// Why:
///     Growing the land levels ground differently for walls and turrets,
///     and stamps each standing building's profile into the height map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, profile } from './buildings';
/// ```
use super::super::buildings::{Kind, profile};
/// What:
///     `Level` is the record in `super::level` that describes the stage:
///     seed,
///     ridges,
///     lakes,
///     roads,
///     building sites and end length.
/// Why:
///     `Terrain::grow` takes the level and builds the valley from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Level } from './level';
/// ```
use super::super::level::Level;
/// What:
///     `Scars` is the record in `super::scars` that indexes craters and burnt
///     ground into rows by stretch of the valley.
/// Why:
///     A freshly grown terrain starts with an empty scar index over its tree list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Scars } from './scars';
/// ```
use super::super::scars::Scars;
/// What:
///     `super::super::noise::*` brings the deterministic noise helpers used here into scope:
///     `lerp` and `smoothstep`.
/// Why:
///     Leveling ground under buildings and roads fades its falloff with `smoothstep` and blends heights with `lerp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lerp, smoothstep } from './noise';
/// ```
use super::super::noise::*;
/// What:
///     `Same` is the trait that gives `f32` the deterministic `sine` and `cosine` of this game.
/// Why:
///     Leveling the rings around a building samples positions with `cosine` and `sine`,
///     so the same building ground is made on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Deterministic Math.cos and Math.sin wrappers from '../maths'.
/// ```
use crate::maths::Same;
/// What:
///     Two flat vector names from Bevy's math module:
///     `Vec2` is a point on the valley floor,
///     and `vec2(x, y)` builds one.
/// Why:
///     The top grid,
///     building leveling and tree stamps work with `Vec2` points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Vec2 = [number, number]; function vec2(x: number, y: number): Vec2 { return [x, y]; }
/// ```
use bevy::math::{Vec2, vec2};
/// What:
///     `Arc` is a reference-counted pointer that several owners may share without copying its contents,
///     and it is thread-safe unlike its sibling `Rc`.
///     Its other sibling `Box` owns a single heap value.
/// Why:
///     The precomputed falling shapes are stored as an `Arc<[Falling]>` in `Terrain`,
///     so the empty initial shape array can be built with `Arc::new`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared immutable reference; plain object references serve the same purpose.
/// ```
use std::sync::Arc;

/// What:
///     The `impl Terrain` block grows the valley:
///     it samples bare rows,
///     builds the whole terrain from a level,
///     fills the coarse top grid and answers a pilot's top query.
/// Why:
///     One `grow` call uses these methods together to turn a level into a live `Terrain`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Terrain {
///   bareRow(cy: number, x0: number, x1: number, out: number[]): void;
///   static grow(level: Level): Terrain;
///   findTops(block: number[]): void;
///   top(x: number, y: number): number;
/// }
/// ```
impl Terrain {
    /// Heights of a row of cells without trees,
    /// buildings and craters,
    /// added to `out`.
    pub(crate) fn bare_row(&self, cy: usize, x0: usize, x1: usize, out: &mut Vec<f32>) {
        let low = &self.low;
        let (y, iy) = (cy as f32 / CELLS as f32, (cy / CELLS) as i32);
        let ty = y - iy as f32;
        let by = bspline(ty);
        let (ua, ub) = ((x0 / CELLS) as i32, ((x1 - 1) / CELLS) as i32);
        let up = |x: i32| return (0..4).map(|k| return low.h[low.idx(x, iy + k as i32 - 1)] * by[k]).sum::<f32>();
        let h: Vec<f32> = (ua - 1..=ub + 2).map(up).collect();
        let rock: Vec<f32> = (ua..=ub + 1).map(|x| return lerp(low.rock[low.idx(x, iy)], low.rock[low.idx(x, iy + 1)], ty)).collect();
        for cx in x0..x1 {
            let i = cx / CELLS - ua as usize;
            let tx = (cx % CELLS) as f32 / CELLS as f32;
            let bx = bspline(tx);
            let z = h[i] * bx[0] + h[i + 1] * bx[1] + h[i + 2] * bx[2] + h[i + 3] * bx[3];
            out.push(z + bumps(cx as f32 / CELLS as f32 - HALF_W, y, z, lerp(rock[i], rock[i + 1], tx), self.seed));
        }
    }

    /// What:
    ///     `Terrain::grow` builds the whole valley from `level`:
    ///     it computes coarse land,
    ///     levels ground under buildings and roads,
    ///     grows trees,
    ///     fills the fine height map,
    ///     paints colours,
    ///     opens the sky,
    ///     precomputes falling shapes and fills the top grid.
    /// Why:
    ///     The game calls this once at start-up to turn a level description into
    ///     the live terrain resource every later step reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static grow(level: Level): Terrain { /* build all terrain data */ }
    /// ```
    pub fn grow(level: &Level) -> Self {
        let len = ((level.end + VIEW_AHEAD) as usize).next_multiple_of(16);
        let rows = len * CELLS;
        let s = level.seed;

        // Coarse land, one sample per unit.
        let w1 = UNITS_W + 2 * LM + 1;
        let h1 = len + 2 * LM + 1;
        let mut pairs = vec![(0.0f32, 0.0f32); w1 * h1];
        par_rows(&mut pairs, w1, |y0, chunk| {
            for (j, row) in chunk.chunks_mut(w1).enumerate() {
                let y = (y0 + j) as f32 - LM as f32;
                for (i, v) in row.iter_mut().enumerate() {
                    *v = land(level, i as f32 - LM as f32 - HALF_W, y);
                }
            }
        });
        let mut low = Low { w: w1, h: pairs.iter().map(|p| return p.0).collect(), rock: pairs.iter().map(|p| return p.1).collect() };

        // Level the ground under each building.
        let mut sites = level.sites.clone();
        for q in &mut sites {
            let mut hs: Vec<f32> = Vec::new();
            for k in 0..64 {
                let a = k as f32 * 2.4;
                hs.push(low.at(q.pos + vec2(a.cosine(), a.sine()) * q.r * (k as f32 / 64.0).sqrt()));
            }
            hs.sort_by(f32::total_cmp);
            q.base = hs[32].clamp(WATER + 1.4, 15.0);
            let reach = if q.kind == Kind::Wall { q.r * 1.15 } else { q.r * q.kind.reach() };
            let fade = 11.0;
            let (x0, x1) = ((q.pos.x - reach - fade) as i32, (q.pos.x + reach + fade) as i32);
            let (y0, y1) = ((q.pos.y - reach - fade) as i32, (q.pos.y + reach + fade) as i32);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let p = vec2(x as f32, y as f32);
                    let d = if q.kind == Kind::Wall {
                        let l = q.to_local(p);
                        vec2((l.x.abs() - q.r * 0.92).max(0.0), l.y).length() - 6.5
                    } else {
                        p.distance(q.pos) - q.r * q.kind.reach().min(1.35) - 2.0
                    };
                    let i = low.idx(x + HALF_W as i32, y);
                    let t = smoothstep(0.0, fade, d);
                    low.h[i] = lerp(q.base, low.h[i], t);
                    low.rock[i] *= t;
                }
            }
        }

        // Even out the roads, so tanks do not hop.
        for r in &level.roads {
            let (za, zb) = (low.at(r.a).max(WATER + 1.0), low.at(r.b).max(WATER + 1.0));
            let (lo, hi) = (r.a.min(r.b) - 14.0, r.a.max(r.b) + 14.0);
            for y in lo.y as i32..=hi.y as i32 {
                for x in lo.x as i32..=hi.x as i32 {
                    let p = vec2(x as f32, y as f32);
                    let along = ((p - r.a).dot(r.b - r.a) / (r.b - r.a).length_squared()).clamp(0.0, 1.0);
                    let i = low.idx(x + HALF_W as i32, y);
                    let t = smoothstep(4.0, 12.0, r.distance(p));
                    low.h[i] = lerp(lerp(za, zb, along), low.h[i], t);
                    low.rock[i] *= t;
                }
            }
        }

        let trees = grow_trees(level, &low, &sites, len);

        // Fine land with detail, trees and buildings.
        let mut h = vec![0u16; rows * MAP_W];
        par_rows(&mut h, MAP_W, |y0, chunk| {
            let n = chunk.len() / MAP_W;
            let mut f = vec![0.0f32; chunk.len()];
            let mut col_h = vec![0.0f32; w1];
            let mut col_r = vec![0.0f32; w1];
            for j in 0..n {
                let cy = y0 + j;
                let y = cy as f32 / CELLS as f32;
                let iy = (cy / CELLS) as i32;
                let by = bspline(y - iy as f32);
                let ty = y - iy as f32;
                for i in 0..w1 {
                    let x = i as i32 - LM as i32;
                    col_h[i] = (0..4).map(|k| return low.h[low.idx(x, iy + k as i32 - 1)] * by[k]).sum();
                    col_r[i] = lerp(low.rock[low.idx(x, iy)], low.rock[low.idx(x, iy + 1)], ty);
                }
                let row = &mut f[j * MAP_W..(j + 1) * MAP_W];
                for (i, v) in row.iter_mut().enumerate() {
                    let ix = i / CELLS + LM;
                    let tx = (i % CELLS) as f32 / CELLS as f32;
                    let bx = bspline(tx);
                    let mut z = col_h[ix - 1] * bx[0] + col_h[ix] * bx[1] + col_h[ix + 1] * bx[2] + col_h[ix + 2] * bx[3];
                    let rock = lerp(col_r[ix], col_r[ix + 1], tx);
                    let x = i as f32 / CELLS as f32 - HALF_W;
                    z += bumps(x, y, z, rock, s);
                    *v = z;
                }
            }
            let (ya, yb) = (y0 as f32 / CELLS as f32, (y0 + n) as f32 / CELLS as f32);
            let mut stamp = |p: Vec2, reach: f32, g: &dyn Fn(Vec2, f32) -> f32| {
                if p.y + reach < ya || p.y - reach > yb {
                    return;
                }
                let c = CELLS as f32;
                let x0 = (((p.x - reach + HALF_W) * c) as i32).clamp(0, MAP_W as i32 - 1) as usize;
                let x1 = (((p.x + reach + HALF_W) * c) as i32 + 1).clamp(0, MAP_W as i32 - 1) as usize;
                let r0 = (((p.y - reach) * c) as i32 - y0 as i32).clamp(0, n as i32) as usize;
                let r1 = (((p.y + reach) * c) as i32 + 2 - y0 as i32).clamp(0, n as i32) as usize;
                for j in r0..r1 {
                    for i in x0..=x1 {
                        let q = vec2(i as f32 / c - HALF_W, (y0 + j) as f32 / c);
                        let v = &mut f[j * MAP_W + i];
                        *v = g(q, *v);
                    }
                }
            };
            for t in &trees {
                stamp(t.p, t.r + 0.5, &|q, z| return t.over(q, z));
            }
            for q in sites.iter().filter(|q| return q.kind != Kind::Turret) {
                stamp(q.pos, q.reach(), &|p, z| {
                    let up = profile(q, q.to_local(p));
                    if up > 0.0 { return q.base + up } else { return z }
                });
            }
            for (o, z) in chunk.iter_mut().zip(&f) {
                *o = (z.max(0.0) * H_SCALE) as u16;
            }
        });

        let mut t = Terrain {
            rows,
            h,
            col: vec![[0; 4]; rows / 2 * HALF],
            ao: vec![255; rows / CELLS * UNITS_W],
            skies: Vec::new(),
            ids: vec![0; rows / CELLS * UNITS_W],
            unseen: false,
            sites,
            falling: Vec::new(),
            shapes: Arc::new([]),
            tops: Tops::default(),
            changed: Vec::new(),
            repaint: Vec::new(),
            low: Low { w: 0, h: Vec::new(), rock: Vec::new() },
            seed: s,
            roads: level.roads.clone(),
            trees: Vec::new(),
            state: level.sites.iter().map(|site| if site.kind == Kind::Turret { return Built::Planned } else { return Built::Stands }).collect(),
            scars: Scars::index(&trees, len as f32),
        };
        t.paint(level, &low, &trees);
        t.low = low;
        t.trees = trees;
        for i in 0..t.sites.len() {
            if t.state[i] == Built::Stands {
                t.claim(i);
            }
        }
        t.open_sky(0, UNITS_W, 0, rows / CELLS);
        let mut shapes = vec![Falling::default(); t.sites.len()];
        par_rows(&mut shapes, 1, |first, chunk| {
            for (k, f) in chunk.iter_mut().enumerate() {
                *f = t.shape(first + k);
            }
        });
        t.shapes = shapes.into();
        t.find_tops([0, MAP_W, 0, rows]);
        return t
    }

    /// Work out the highest spots anew for a block of cells.
    pub(super) fn find_tops(&mut self, [x0, x1, y0, y1]: [usize; 4]) {
        let rows = (self.rows as f32 / CELLS as f32 / TOP_Y) as usize + 1;
        let mut tops = std::mem::take(&mut self.tops);
        tops.raw.resize(TOPS * rows, 0.0);
        tops.top.resize(TOPS * rows, 0.0);
        let col_from_x = |x: usize| return (x as f32 / CELLS as f32 - HALF_W + TOP_HALF) / TOP_X;
        let row_from_y = |y: usize| return y as f32 / CELLS as f32 / TOP_Y;
        let (c0, c1) = ((col_from_x(x0) - 1.0).max(0.0) as usize, ((col_from_x(x1) + 2.0).max(0.0) as usize).min(TOPS));
        let (r0, r1) = ((row_from_y(y0) - 1.0).max(0.0) as usize, (row_from_y(y1) as usize + 2).min(rows));
        for row in r0..r1 {
            for col in c0..c1 {
                let p = vec2(col as f32 * TOP_X - TOP_HALF, row as f32 * TOP_Y);
                tops.raw[row * TOPS + col] = self.surface(p).max(self.surface(p + vec2(TOP_X * 0.5, TOP_Y * 0.5)));
            }
        }
        // A plane is wide: what is under any part of its wings counts.
        for wide_row in r0.saturating_sub(2)..(r1 + 2).min(rows) {
            for wide_col in c0.saturating_sub(3)..(c1 + 3).min(TOPS) {
                let mut h = 0.0f32;
                for near_row in wide_row.saturating_sub(2)..(wide_row + 3).min(rows) {
                    h = tops.raw[near_row * TOPS..][wide_col.saturating_sub(3)..(wide_col + 4).min(TOPS)].iter().fold(h, |a, b| return a.max(*b));
                }
                tops.top[wide_row * TOPS + wide_col] = h;
            }
        }
        self.tops = tops;
    }

    /// The highest land for a plane at a spot,
    /// as far as its wings reach.
    pub fn top(&self, x: f32, y: f32) -> f32 {
        let r = (y / TOP_Y).round().max(0.0) as usize;
        let c = (((x + TOP_HALF) / TOP_X).round().max(0.0) as usize).min(TOPS - 1);
        return self.tops.top[r.min(self.tops.top.len() / TOPS - 1) * TOPS + c]
    }
}
