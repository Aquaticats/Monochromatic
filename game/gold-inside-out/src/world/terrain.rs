//! The height map and everything derived from it.
//!
//! One world unit is four map cells.
//! Heights are stored as 1/256ths of a unit.
//! The whole stage is grown once at start-up;
//! fallen buildings and scars change it later.
use crate::maths::Same;
use super::buildings::{Kind, Site, profile, rubble};
use super::level::{Level, Road, river_w, river_x};
use super::noise::*;
use super::scars::{Scars, TreeState};
use bevy::math::{Vec2, Vec3, vec2};
use bevy::prelude::Resource;
use std::sync::Arc;

/// Map cells per world unit.
pub const CELLS: usize = 4;
/// Map width in cells,
/// and in units.
pub const MAP_W: usize = 2048;
pub const UNITS_W: usize = MAP_W / CELLS;
pub const HALF_W: f32 = UNITS_W as f32 / 2.0;
/// Rows of the map that sit on the graphics card at once.
/// Must stay a power of two.
pub const RING: usize = 2048;
/// Land is grown this far past the last place a plane can reach,
/// to fill the view.
pub const VIEW_AHEAD: f32 = 330.0;
/// Height of the water surface.
pub const WATER: f32 = 4.0;
pub const H_SCALE: f32 = 256.0;
/// The light of the small map in the corner,
/// not normalised.
pub const SUN: Vec3 = Vec3::new(-0.62, -0.25, 0.62);

pub(super) const HALF: usize = MAP_W / 2;

#[derive(Resource, Clone)]
pub struct Terrain {
    /// Rows of cells in the whole stage.
    pub rows: usize,
    pub h: Vec<u16>,
    /// Colour and glow,
    /// two samples per unit.
    pub col: Vec<[u8; 4]>,
    /// How open the sky is above a spot.
    /// One sample per unit.
    pub ao: Vec<u8>,
    /// Blocks of cells around which the open sky has to be worked out again.
    skies: Vec<[usize; 4]>,
    /// Which building stands here,
    /// plus one.
    /// One sample per unit.
    pub ids: Vec<u8>,
    /// Nobody looks:
    /// colours stay as they are.
    /// Test games run faster like that,
    /// and end the same.
    pub unseen: bool,
    pub sites: Vec<Site>,
    /// Buildings that are falling right now.
    falling: Vec<Falling>,
    /// How each building stands and lies,
    /// worked out before the game starts:
    /// a big one takes longer
    /// than a frame lasts.
    shapes: Arc<[Falling]>,
    tops: Tops,
    /// Blocks that changed and must be sent again,
    /// as x0,
    /// x1,
    /// y0,
    /// y1 in cells.
    pub changed: Vec<[usize; 4]>,
    /// The same for blocks where only the colour changed,
    /// in half units.
    pub repaint: Vec<[usize; 4]>,
    /// The bare land and what grows on it,
    /// for working out heights again.
    low: Low,
    seed: u32,
    roads: Vec<Road>,
    pub(super) trees: Vec<Tree>,
    pub(super) state: Vec<Built>,
    pub scars: Scars,
}

/// The highest land under a plane's wings,
/// on a coarse grid,
/// so that pilots can check many ways quickly.
#[derive(Clone, Default)]
struct Tops {
    /// The land at each spot of the grid,
    /// and the highest near it.
    raw: Vec<f32>,
    top: Vec<f32>,
}
const TOP_X: f32 = 3.0;
const TOP_Y: f32 = 4.0;
const TOP_HALF: f32 = 63.0;
const TOPS: usize = (TOP_HALF * 2.0 / TOP_X) as usize + 1;

/// How a building stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Built {
    /// Not there yet:
    /// only the level ground for it.
    Planned,
    Rises,
    Stands,
    Falls,
    Lies,
}

#[derive(Clone, Default)]
struct Falling {
    site: usize,
    x0: usize,
    y0: usize,
    w: usize,
    full: Vec<u16>,
    left: Vec<u16>,
    give: Vec<u8>,
}

/// A piece of map data on its way to the graphics card.
pub struct Patch {
    pub tex: Tex,
    pub mip: u32,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tex {
    Height,
    Normal,
    Colour,
    /// Shadows for one moment of the light,
    /// and for the next.
    ShadeA,
    ShadeB,
    Id,
}

/// A tree,
/// a crystal shard or a boulder.
#[derive(Clone, Copy)]
pub struct Tree {
    pub p: Vec2,
    pub z: f32,
    pub r: f32,
    pub tall: f32,
    /// 0 round tree,
    /// 1 pine,
    /// 2 crystal,
    /// 3 boulder.
    pub shape: u8,
    pub col: [f32; 3],
    pub glow: f32,
    pub state: TreeState,
}
impl Tree {
    fn new(p: Vec2, z: f32, r: f32, tall: f32, shape: u8, col: [f32; 3], glow: f32) -> Self {
        Tree { p, z, r, tall, shape, col, glow, state: TreeState::Whole }
    }
    /// What stands there now,
    /// if anything.
    /// A burnt tree is a thin black spike.
    pub fn shown(&self) -> Option<Tree> {
        match self.state {
            TreeState::Whole => Some(*self),
            TreeState::Burnt => Some(Tree { r: (self.r * 0.36).max(0.55), tall: self.tall * 0.62, shape: 2, ..*self }),
            TreeState::Gone => None,
        }
    }
    /// Height at a spot where the ground alone is `z` high.
    pub fn over(&self, q: Vec2, z: f32) -> f32 {
        let d = q.distance(self.p);
        let k = (0.5 - (d - self.r) / 0.30).clamp(0.0, 1.0);
        if k <= 0.0 { z } else { z.max(lerp(z, self.z + tree_height(self, d.min(self.r * 0.999)), k)) }
    }
}

pub(super) fn hex(s: u32) -> [f32; 3] {
    [((s >> 16) & 255) as f32 / 255.0, ((s >> 8) & 255) as f32 / 255.0, (s & 255) as f32 / 255.0]
}
pub(super) fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}
fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16)
}

/// Split `data` into runs of whole rows and fill them side by side.
fn par_rows<T: Send>(data: &mut [T], row_len: usize, f: impl Fn(usize, &mut [T]) + Sync) {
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
                    let job = jobs.lock().unwrap().next();
                    let Some((i, chunk)) = job else { break };
                    f(i * per, chunk);
                }
            });
        }
    });
}

#[derive(Clone)]
struct Low {
    w: usize,
    h: Vec<f32>,
    rock: Vec<f32>,
}
const LM: usize = 2; // margin of the coarse grid

impl Low {
    #[inline]
    fn idx(&self, x: i32, y: i32) -> usize {
        let hh = self.h.len() / self.w;
        let xi = (x + LM as i32).clamp(0, self.w as i32 - 1) as usize;
        let yi = (y + LM as i32).clamp(0, hh as i32 - 1) as usize;
        yi * self.w + xi
    }
    fn at(&self, p: Vec2) -> f32 {
        let (x, y) = (p.x + HALF_W, p.y);
        let (ix, iy) = (x.floor() as i32, y.floor() as i32);
        let (tx, ty) = (x - ix as f32, y - iy as f32);
        let a = lerp(self.h[self.idx(ix, iy)], self.h[self.idx(ix + 1, iy)], tx);
        let b = lerp(self.h[self.idx(ix, iy + 1)], self.h[self.idx(ix + 1, iy + 1)], tx);
        lerp(a, b, ty)
    }
}

fn bspline(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [(1.0 - 3.0 * t + 3.0 * t2 - t3) / 6.0, (4.0 - 6.0 * t2 + 3.0 * t3) / 6.0, (1.0 + 3.0 * t + 3.0 * t2 - 3.0 * t3) / 6.0, t3 / 6.0]
}

/// Large shapes of the land:
/// height,
/// and how rocky it is.
fn land(level: &Level, x: f32, y: f32) -> (f32, f32) {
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
        let t = smoothstep(0.74, 1.16, lake);
        h = lerp(bed - 1.0, h.min(WATER + 0.6 + (lake - 0.95).max(0.0) * 70.0), t);
    }
    (h, rock * smoothstep(WATER + 1.0, WATER + 6.0, h))
}

fn grow_trees(level: &Level, low: &Low, sites: &[Site], len: usize) -> Vec<Tree> {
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
            let near = sites.iter().any(|q| p.distance(q.pos) < q.r * q.kind.reach() + 5.0);
            if near || level.roads.iter().any(|r| r.distance(p) < 7.5) || level.walks.iter().any(|r| r.distance(p) < 12.0) {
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
    out
}

fn tree_height(t: &Tree, d: f32) -> f32 {
    let q = d / t.r;
    if q >= 1.0 {
        return 0.0;
    }
    match t.shape {
        0 => t.tall * (0.42 + 0.58 * (1.0 - q * q).sqrt()),
        1 => {
            // Three skirts, one above the other.
            let k = (1.0 - q) * 3.0;
            let st = (k.floor() + smoothstep(0.0, 0.8, k.fract()).max(0.0)) / 3.0;
            t.tall * (0.16 + 0.84 * lerp(1.0 - q, st, 0.55))
        }
        2 => t.tall * (1.0 - q).power(0.75).min(1.0),
        _ => t.tall * (1.0 - q * q).power(0.7),
    }
}

/// Small bumps on the land.
fn bumps(x: f32, y: f32, z: f32, rock: f32, s: u32) -> f32 {
    let dry = smoothstep(WATER - 0.4, WATER + 1.6, z);
    if dry <= 0.0 {
        return 0.0;
    }
    let mut v = dry * (1.0 - rock) * (0.20 * noise(x / 3.3, y / 3.3, s + 20) + 0.10 * noise(x / 1.4, y / 1.4, s + 21));
    if rock > 0.02 {
        v += dry * rock * (1.7 * (0.32 - noise(x / 8.5, y / 8.5, s + 22).abs()) + 0.8 * (0.3 - noise(x / 3.1, y / 3.1, s + 23).abs()));
    }
    v
}

impl Terrain {
    /// Heights of a row of cells without trees,
    /// buildings and craters,
    /// added to `out`.
    pub(super) fn bare_row(&self, cy: usize, x0: usize, x1: usize, out: &mut Vec<f32>) {
        let low = &self.low;
        let (y, iy) = (cy as f32 / CELLS as f32, (cy / CELLS) as i32);
        let ty = y - iy as f32;
        let by = bspline(ty);
        let (ua, ub) = ((x0 / CELLS) as i32, ((x1 - 1) / CELLS) as i32);
        let up = |x: i32| (0..4).map(|k| low.h[low.idx(x, iy + k as i32 - 1)] * by[k]).sum::<f32>();
        let h: Vec<f32> = (ua - 1..=ub + 2).map(up).collect();
        let rock: Vec<f32> = (ua..=ub + 1).map(|x| lerp(low.rock[low.idx(x, iy)], low.rock[low.idx(x, iy + 1)], ty)).collect();
        for cx in x0..x1 {
            let i = cx / CELLS - ua as usize;
            let tx = (cx % CELLS) as f32 / CELLS as f32;
            let bx = bspline(tx);
            let z = h[i] * bx[0] + h[i + 1] * bx[1] + h[i + 2] * bx[2] + h[i + 3] * bx[3];
            out.push(z + bumps(cx as f32 / CELLS as f32 - HALF_W, y, z, lerp(rock[i], rock[i + 1], tx), self.seed));
        }
    }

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
        let mut low = Low { w: w1, h: pairs.iter().map(|p| p.0).collect(), rock: pairs.iter().map(|p| p.1).collect() };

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
                    col_h[i] = (0..4).map(|k| low.h[low.idx(x, iy + k as i32 - 1)] * by[k]).sum();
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
                stamp(t.p, t.r + 0.5, &|q, z| t.over(q, z));
            }
            for q in sites.iter().filter(|q| q.kind != Kind::Turret) {
                stamp(q.pos, q.reach(), &|p, z| {
                    let up = profile(q, q.to_local(p));
                    if up > 0.0 { q.base + up } else { z }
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
            state: level.sites.iter().map(|s| if s.kind == Kind::Turret { Built::Planned } else { Built::Stands }).collect(),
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
        t
    }

    /// Work out the highest spots anew for a block of cells.
    fn find_tops(&mut self, [x0, x1, y0, y1]: [usize; 4]) {
        let rows = (self.rows as f32 / CELLS as f32 / TOP_Y) as usize + 1;
        let mut tops = std::mem::take(&mut self.tops);
        tops.raw.resize(TOPS * rows, 0.0);
        tops.top.resize(TOPS * rows, 0.0);
        let c = |x: usize| (x as f32 / CELLS as f32 - HALF_W + TOP_HALF) / TOP_X;
        let r = |y: usize| y as f32 / CELLS as f32 / TOP_Y;
        let (c0, c1) = ((c(x0) - 1.0).max(0.0) as usize, ((c(x1) + 2.0).max(0.0) as usize).min(TOPS));
        let (r0, r1) = ((r(y0) - 1.0).max(0.0) as usize, (r(y1) as usize + 2).min(rows));
        for r in r0..r1 {
            for c in c0..c1 {
                let p = vec2(c as f32 * TOP_X - TOP_HALF, r as f32 * TOP_Y);
                tops.raw[r * TOPS + c] = self.surface(p).max(self.surface(p + vec2(TOP_X * 0.5, TOP_Y * 0.5)));
            }
        }
        // A plane is wide: what is under any part of its wings counts.
        for r in r0.saturating_sub(2)..(r1 + 2).min(rows) {
            for c in c0.saturating_sub(3)..(c1 + 3).min(TOPS) {
                let mut h = 0.0f32;
                for rr in r.saturating_sub(2)..(r + 3).min(rows) {
                    h = tops.raw[rr * TOPS..][c.saturating_sub(3)..(c + 4).min(TOPS)].iter().fold(h, |a, b| a.max(*b));
                }
                tops.top[r * TOPS + c] = h;
            }
        }
        self.tops = tops;
    }

    /// The highest land for a plane at a spot,
    /// as far as its wings reach.
    pub fn top(&self, x: f32, y: f32) -> f32 {
        let r = (y / TOP_Y).round().max(0.0) as usize;
        let c = (((x + TOP_HALF) / TOP_X).round().max(0.0) as usize).min(TOPS - 1);
        self.tops.top[r.min(self.tops.top.len() / TOPS - 1) * TOPS + c]
    }

    fn paint(&mut self, level: &Level, low: &Low, trees: &[Tree]) {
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
                    let at = |a: usize, b: usize| h[b.min(rows - 1) * MAP_W + a.min(MAP_W - 1)] as f32 / H_SCALE;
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
                    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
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
            let q8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            for t in trees {
                dab(t.p, t.r + 0.8, &|p, old| {
                    let d = p.distance(t.p) / t.r;
                    if d > 1.18 {
                        return old;
                    }
                    let lift = 0.62 + 0.55 * (1.0 - d).max(0.0);
                    [q8(t.col[0] * lift), q8(t.col[1] * lift), q8(t.col[2] * lift), q8(t.glow)]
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
                    [q8(c[0]), q8(c[1]), q8(c[2]), (old[3] as f32 * (1.0 - k)) as u8]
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
                    [q8(c[0]), q8(c[1]), q8(c[2]), (old[3] as f32 * (1.0 - k)) as u8]
                });
            }
        });
        self.col = col;
    }

    /// Darken spots that sit below their surroundings.
    fn open_sky(&mut self, x0: usize, x1: usize, y0: usize, y1: usize) {
        if self.unseen {
            return;
        }
        let len = self.rows / CELLS;
        let at = |x: i32, y: i32| {
            let x = x.clamp(0, UNITS_W as i32 - 1) as usize;
            let y = y.clamp(0, len as i32 - 1) as usize;
            self.h[y * CELLS * MAP_W + x * CELLS] as f32 / H_SCALE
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

    // --- Questions the game asks -------------------------------------------------------------

    /// Length of the grown land in units.
    pub fn length(&self) -> f32 {
        (self.rows / CELLS) as f32
    }

    /// Height of the solid ground or building top.
    pub fn solid(&self, p: Vec2) -> f32 {
        let x = ((p.x + HALF_W) * CELLS as f32).clamp(0.0, MAP_W as f32 - 2.0);
        let y = (p.y * CELLS as f32).clamp(0.0, self.rows as f32 - 2.0);
        let (ix, iy) = (x as usize, y as usize);
        let (tx, ty) = (x - ix as f32, y - iy as f32);
        let at = |a: usize, b: usize| self.h[b * MAP_W + a] as f32;
        let a = lerp(at(ix, iy), at(ix + 1, iy), tx);
        let b = lerp(at(ix, iy + 1), at(ix + 1, iy + 1), tx);
        lerp(a, b, ty) / H_SCALE
    }

    /// Height of whatever a plane would hit,
    /// water included.
    pub fn surface(&self, p: Vec2) -> f32 {
        self.solid(p).max(WATER)
    }

    /// Which way the surface faces at a spot,
    /// walls included.
    pub fn slope(&self, p: Vec2) -> Vec3 {
        const D: f32 = 0.6;
        let gx = self.surface(p + Vec2::X * D) - self.surface(p - Vec2::X * D);
        let gy = self.surface(p + Vec2::Y * D) - self.surface(p - Vec2::Y * D);
        Vec3::new(-gx, -gy, 2.0 * D).normalize()
    }

    /// The building at a spot,
    /// if the spot is on its footprint.
    pub fn site_at(&self, p: Vec2) -> Option<usize> {
        let x = (p.x + HALF_W + 0.5) as usize;
        let y = (p.y + 0.5) as usize;
        let id = *self.ids.get(y * UNITS_W + x.min(UNITS_W - 1))?;
        let i = (id as usize).checked_sub(1)?;
        let s = &self.sites[i];
        (profile(s, s.to_local(p)) > 0.0).then_some(i)
    }

    /// How well a patch of ground burns,
    /// 1 for a meadow,
    /// and whether trees stand on it.
    /// Water,
    /// rock,
    /// sand,
    /// roads and stone do not burn.
    pub fn tinder(&self, p: Vec2, half: f32) -> (f32, bool) {
        let z = self.solid(p);
        if z < WATER + 0.9 || self.site_at(p).is_some() || self.roads.iter().any(|r| r.distance(p) < 4.0) {
            return (0.0, false);
        }
        let rows = self.scars.tree_rows.len();
        let row = |y: f32| ((y / 8.0).max(0.0) as usize).min(rows - 1);
        let trees = (row(p.y - half)..=row(p.y + half)).flat_map(|r| &self.scars.tree_rows[r]).any(|&i| {
            let t = &self.trees[i as usize];
            t.state == TreeState::Whole && t.shape < 2 && (t.p - p).abs().max_element() <= half
        });
        if trees {
            return (1.5, true);
        }
        let rock = self.low.rock[self.low.idx((p.x + HALF_W) as i32, p.y as i32)];
        let flat = self.slope(p).z;
        let sand = 1.0 - smoothstep(WATER + 0.9, WATER + 1.9, z);
        ((1.0 - smoothstep(0.35, 0.65, rock)) * smoothstep(0.55, 0.75, flat) * (1.0 - 0.8 * sand), false)
    }

    /// As it was grown:
    /// no scars,
    /// nothing fallen and nothing new.
    pub fn fresh(&self) -> bool {
        self.scars.is_empty() && self.falling.is_empty() && self.sites.iter().zip(&self.state).all(|(s, b)| *b == if s.kind == Kind::Turret { Built::Planned } else { Built::Stands })
    }

    /// Mark the squares that a building stands on as its own.
    fn claim(&mut self, i: usize) {
        let q = &self.sites[i];
        let reach = q.reach() + 1.0;
        for y in (q.pos.y - reach) as usize..=(q.pos.y + reach) as usize {
            for x in (q.pos.x + HALF_W - reach) as usize..=((q.pos.x + HALF_W + reach) as usize).min(UNITS_W - 1) {
                let p = vec2(x as f32 - HALF_W, y as f32);
                let l = q.to_local(p);
                let near = if q.kind == Kind::Wall { l.y.abs() < 8.5 } else { l.length() < reach };
                // Only where some part of the square is built on, so no stone is painted on grass.
                let built = || (0..36).any(|k| profile(q, q.to_local(p + vec2((k % 6) as f32, (k / 6) as f32) * 0.2 - 0.5)) > 0.0);
                if near && y < self.rows / CELLS && built() {
                    self.ids[y * UNITS_W + x] = i as u8 + 1;
                }
            }
        }
    }

    // --- Buildings that rise and fall --------------------------------------------------------

    /// Start to build what was only planned.
    pub fn start_rise(&mut self, site: usize) {
        if self.state[site] != Built::Planned {
            return;
        }
        self.start_fall(site);
        self.claim(site);
        self.state[site] = Built::Rises;
        let f = self.falling.last_mut().unwrap();
        // Craters and trees that got in the way stay under its feet.
        for (n, left) in f.left.iter_mut().enumerate() {
            *left = self.h[(f.y0 + n / f.w) * MAP_W + f.x0 + n % f.w];
        }
    }

    /// Move a rising building to `k` between nothing (0) and done (1).
    pub fn set_rise(&mut self, site: usize, k: f32) {
        let Some(at) = self.falling.iter().position(|f| f.site == site) else { return };
        let f = &self.falling[at];
        let tall = self.sites[site].tall;
        let rows = f.full.len() / f.w;
        let sunk = (tall * (1.0 - k) * H_SCALE) as u16;
        for n in 0..f.full.len() {
            if f.full[n] > 0 {
                self.h[(f.y0 + n / f.w) * MAP_W + f.x0 + n % f.w] = f.full[n].saturating_sub(sunk).max(f.left[n]);
            }
        }
        let area = [f.x0, f.x0 + f.w, f.y0, f.y0 + rows];
        if k >= 1.0 {
            self.falling.remove(at);
            self.state[site] = Built::Stands;
        }
        self.relight(area, true);
    }

    /// Get a building ready to fall.
    pub fn start_fall(&mut self, site: usize) {
        if self.falling.iter().any(|f| f.site == site) {
            return;
        }
        self.state[site] = Built::Falls;
        self.falling.push(self.shapes[site].clone());
    }

    /// Heights of a building from whole to heap.
    fn shape(&self, site: usize) -> Falling {
        let q = self.sites[site];
        let reach = q.reach();
        let c = CELLS as f32;
        let x0 = ((q.pos.x - reach + HALF_W) * c).max(0.0) as usize;
        let x1 = (((q.pos.x + reach + HALF_W) * c) as usize + 1).min(MAP_W);
        let y0 = ((q.pos.y - reach) * c).max(0.0) as usize;
        let y1 = (((q.pos.y + reach) * c) as usize + 1).min(self.rows);
        let w = x1 - x0;
        let mut f = Falling { site, x0, y0, w, full: Vec::new(), left: Vec::new(), give: Vec::new() };
        for y in y0..y1 {
            for x in x0..x1 {
                let p = q.to_local(vec2(x as f32 / c - HALF_W, y as f32 / c));
                let full = profile(&q, p);
                let left = rubble(&q, p);
                let n = 0.5 + 0.5 * noise(p.x * 0.30 + q.pos.x, p.y * 0.30, 3) + 0.25 * noise(p.x * 1.1, p.y * 1.1, 4);
                f.full.push(if full > 0.0 { ((q.base + full) * H_SCALE) as u16 } else { 0 });
                f.left.push(((q.base + left) * H_SCALE) as u16);
                f.give.push((n.clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
        f
    }

    /// Move a falling building to `k` between standing (0) and heap (1).
    pub fn set_fall(&mut self, site: usize, k: f32) {
        let Some(at) = self.falling.iter().position(|f| f.site == site) else { return };
        let f = &self.falling[at];
        let q = self.sites[site];
        let rows = f.full.len() / f.w;
        let drop = q.tall * k * k * H_SCALE;
        for j in 0..rows {
            for i in 0..f.w {
                let n = j * f.w + i;
                if f.full[n] == 0 {
                    continue;
                }
                let sink = drop * (0.75 + f.give[n] as f32 / 255.0 * 0.9);
                let v = (f.full[n] as f32 - sink).max(0.0) as u16;
                let v = v.max(f.left[n]);
                self.h[(f.y0 + j) * MAP_W + f.x0 + i] = if k >= 1.0 { f.left[n] } else { v };
            }
        }
        let area = [f.x0, f.x0 + f.w, f.y0, f.y0 + rows];
        if k >= 1.0 {
            self.falling.remove(at);
            self.state[site] = Built::Lies;
        }
        // The shadow reaches as far as the tower was tall.
        self.relight(area, true);
    }

    /// Heights in a block of cells changed:
    /// send the block again.
    /// `sky` says that they changed how open the
    /// sky is around them.
    /// That is only for the eye,
    /// so it is worked out later:
    /// see `open_skies`.
    pub(super) fn relight(&mut self, area: [usize; 4], sky: bool) {
        self.find_tops(area);
        self.changed.push(area);
        if sky && !self.unseen && !self.skies.contains(&area) {
            self.skies.push(area);
        }
    }

    /// Work out how open the sky is around one of the blocks that changed,
    /// the one that waits longest.
    /// Gives
    /// the block,
    /// in cells,
    /// whose normals have to be sent again.
    pub fn open_skies(&mut self) -> Option<[usize; 4]> {
        if self.skies.is_empty() {
            return None;
        }
        let mut a = self.skies.remove(0);
        // What lies in it, or is nearly the same, goes along.
        self.skies.retain(|b| {
            let both = [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])];
            let size = |a: &[usize; 4]| (a[1] - a[0]) * (a[3] - a[2]);
            let along = size(&both) <= size(&a) + size(b) / 2;
            if along {
                a = both;
            }
            !along
        });
        let pad = 11;
        let u = [(a[0] / CELLS).saturating_sub(pad), (a[1] / CELLS + pad).min(UNITS_W), (a[2] / CELLS).saturating_sub(pad), (a[3] / CELLS + pad).min(self.rows / CELLS)];
        self.open_sky(u[0], u[1], u[2], u[3]);
        Some(u.map(|v| v * CELLS))
    }

    /// The heights of a stretch of the map,
    /// two samples for each unit.
    /// Rows before the start and past
    /// the end repeat the first and the last one.
    pub fn half_heights(&self, from: i64, rows: usize) -> Vec<u16> {
        let last = self.rows as i64 / 2 - 1;
        let mut out = Vec::with_capacity(rows * HALF);
        for y in from..from + rows as i64 {
            let r = y.clamp(0, last) as usize * 2 * MAP_W;
            out.extend(self.h[r..r + MAP_W].iter().step_by(2));
        }
        out
    }

    /// Pack shadows for one stretch of the ring,
    /// `lo` rows from the start.
    /// Heights in units.
    pub fn pack_shade(tex: Tex, mut level: Vec<f32>, lo: i64, out: &mut Vec<Patch>) {
        let (mut w, mut h) = (HALF, level.len() / HALF);
        let mut at = lo.rem_euclid(RING as i64 / 2) as usize;
        for mip in 0..MAP_MIPS {
            // The ring starts over at its end.
            let first = (RING / 2 >> mip) - at;
            for (a, b, y) in [(0, first.min(h), at), (first.min(h), h, 0)] {
                if b > a {
                    let data = level[a * w..b * w].iter().flat_map(|&v| half_float(v).to_le_bytes()).collect();
                    out.push(Patch { tex, mip: mip as u32, x: 0, y: y as u32, w: w as u32, h: (b - a) as u32, data });
                }
            }
            let (nw, nh) = (w / 2, h / 2);
            if mip + 1 < MAP_MIPS {
                let mut next = Vec::with_capacity(nw * nh);
                for j in 0..nh {
                    let (p, q) = (&level[j * 2 * w..][..w], &level[(j * 2 + 1) * w..][..w]);
                    next.extend(p.chunks_exact(2).zip(q.chunks_exact(2)).map(|(p, q)| (p[0] + p[1] + q[0] + q[1]) * 0.25));
                }
                level = next;
            }
            (w, h, at) = (nw, nh, at / 2);
        }
    }

    // --- Packing for the graphics card -------------------------------------------------------

    /// Pack only the colours of a block,
    /// given in half units.
    /// It grows so its smaller copies line up.
    pub fn pack_colour(&self, x0: usize, x1: usize, y0: usize, y1: usize, out: &mut Vec<Patch>) {
        const T: usize = 1 << (MAP_MIPS - 1);
        let (x0, x1) = (x0 / T * T, x1.next_multiple_of(T).min(HALF));
        let (y0, y1) = (y0 / T * T, y1.next_multiple_of(T).min(self.rows / 2 / T * T));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let mut data = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
        for y in y0..y1 {
            data.extend(self.col[y * HALF + x0..y * HALF + x1].iter().flatten());
        }
        smaller(Tex::Colour, x0, y0 % (RING / 2), x1 - x0, y1 - y0, data, half_colour, out);
    }

    /// Pack a block of the map.
    /// The block grows to whole 64-cell tiles so every mip level lines up.
    pub fn pack(&self, x0: usize, x1: usize, y0: usize, y1: usize, out: &mut Vec<Patch>) {
        const T: usize = 1 << (HEIGHT_MIPS - 1);
        let x0 = x0 / T * T;
        let x1 = x1.next_multiple_of(T).min(MAP_W);
        let y0 = y0 / T * T;
        let y1 = y1.next_multiple_of(T).min(self.rows / T * T);
        if y1 <= y0 || x1 <= x0 {
            return;
        }
        let (w, hh) = (x1 - x0, y1 - y0);
        let at = |x: usize, y: usize| self.h[y.min(self.rows - 1) * MAP_W + x.min(MAP_W - 1)];
        let ring = |y: usize, div: usize| ((y % RING) / div) as u32;

        // Heights: exact value, and the highest corner of the cell for skipping ahead.
        let floor = (WATER * H_SCALE) as u16;
        let mut level: Vec<u16> = Vec::with_capacity(w * hh);
        let mut data = Vec::with_capacity(w * hh * 4);
        for y in y0..y1 {
            for x in x0..x1 {
                let h = at(x, y);
                let m = h.max(at(x + 1, y)).max(at(x, y + 1)).max(at(x + 1, y + 1)).max(floor);
                level.push(m);
                data.extend_from_slice(&h.to_le_bytes());
                data.extend_from_slice(&m.to_le_bytes());
            }
        }
        out.push(Patch { tex: Tex::Height, mip: 0, x: x0 as u32, y: ring(y0, 1), w: w as u32, h: hh as u32, data });
        let (mut lw, mut lh) = (w, hh);
        for mip in 1..HEIGHT_MIPS {
            let (nw, nh) = (lw / 2, lh / 2);
            let mut next = Vec::with_capacity(nw * nh);
            let mut data = Vec::with_capacity(nw * nh * 4);
            for y in 0..nh {
                for x in 0..nw {
                    let i = y * 2 * lw + x * 2;
                    let m = level[i].max(level[i + 1]).max(level[i + lw]).max(level[i + lw + 1]);
                    next.push(m);
                    data.extend_from_slice(&m.to_le_bytes());
                    data.extend_from_slice(&m.to_le_bytes());
                }
            }
            let div = 1 << mip;
            out.push(Patch { tex: Tex::Height, mip: mip as u32, x: (x0 / div) as u32, y: ring(y0, div), w: nw as u32, h: nh as u32, data });
            level = next;
            (lw, lh) = (nw, nh);
        }

        self.pack_normals(x0, x1, y0, y1, out);
        self.pack_colour(x0 / 2, x1 / 2, y0 / 2, y1 / 2, out);
        let mut data = Vec::with_capacity(w * hh / 16);
        for y in y0 / CELLS..y1 / CELLS {
            data.extend_from_slice(&self.ids[y * UNITS_W + x0 / CELLS..y * UNITS_W + x1 / CELLS]);
        }
        out.push(Patch { tex: Tex::Id, mip: 0, x: (x0 / CELLS) as u32, y: ring(y0, CELLS), w: (w / CELLS) as u32, h: (hh / CELLS) as u32, data });
    }

    /// Pack only which way the surface faces,
    /// how open the sky is,
    /// and how sharp the edge is.
    /// The block grows
    /// so that its smaller copies line up.
    pub fn pack_normals(&self, x0: usize, x1: usize, y0: usize, y1: usize, out: &mut Vec<Patch>) {
        const T: usize = 1 << (MAP_MIPS - 1);
        let (x0, x1) = (x0 / T * T, x1.next_multiple_of(T).min(MAP_W));
        let (y0, y1) = (y0 / T * T, y1.next_multiple_of(T).min(self.rows / T * T));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (w, hh) = (x1 - x0, y1 - y0);
        let at = |x: usize, y: usize| self.h[y.min(self.rows - 1) * MAP_W + x.min(MAP_W - 1)];
        let mut data = Vec::with_capacity(w * hh * 4);
        for y in y0..y1 {
            let (ya, yb) = (y.saturating_sub(1), y + 1);
            for x in x0..x1 {
                let xa = x.saturating_sub(1);
                let f = |x: usize, y: usize| at(x, y) as f32;
                let (l, r) = (f(xa, y), f(x + 1, y));
                let (d, u) = (f(x, ya), f(x, yb));
                let (ld, rd, lu, ru) = (f(xa, ya), f(x + 1, ya), f(xa, yb), f(x + 1, yb));
                let s = CELLS as f32 / (8.0 * H_SCALE);
                let gx = ((r - l) * 2.0 + (rd - ld) + (ru - lu)) * s;
                let gy = ((u - d) * 2.0 + (lu - ld) + (ru - rd)) * s;
                let inv = 1.0 / (gx * gx + gy * gy + 1.0).sqrt();
                let bend = (f(x, y) * 4.0 - l - r - d - u) / H_SCALE;
                let ao = {
                    let (ix, iy) = (x / CELLS, y / CELLS);
                    let (tx, ty) = ((x % CELLS) as f32 / CELLS as f32, (y % CELLS) as f32 / CELLS as f32);
                    let g = |a: usize, b: usize| self.ao[b.min(self.rows / CELLS - 1) * UNITS_W + a.min(UNITS_W - 1)] as f32;
                    lerp(lerp(g(ix, iy), g(ix + 1, iy), tx), lerp(g(ix, iy + 1), g(ix + 1, iy + 1), tx), ty)
                };
                data.push(((-gx * inv * 0.5 + 0.5) * 255.0 + 0.5) as u8);
                data.push(((-gy * inv * 0.5 + 0.5) * 255.0 + 0.5) as u8);
                data.push(ao as u8);
                data.push((128.0 + bend.clamp(-1.0, 1.0) * 127.0) as u8);
            }
        }
        smaller(Tex::Normal, x0, y0 % RING, w, hh, data, half_plain, out);
    }
}

/// Mip levels of the height texture that the ray march uses.
pub const HEIGHT_MIPS: usize = 7;

/// Sizes of the normal,
/// colour and shade pictures:
/// each is half the one before,
/// averaged,
/// so land
/// far away does not sparkle.
pub const MAP_MIPS: usize = 5;

/// Four neighbours as one.
type Halve = fn([[u8; 4]; 4]) -> [u8; 4];

/// Pack a picture and its smaller copies.
#[allow(clippy::too_many_arguments)]
fn smaller(tex: Tex, x: usize, y: usize, mut w: usize, mut h: usize, mut data: Vec<u8>, halve: Halve, out: &mut Vec<Patch>) {
    for mip in 0..MAP_MIPS {
        let next = if mip + 1 < MAP_MIPS {
            let at = |x: usize, y: usize| -> [u8; 4] { data[(y * w + x) * 4..][..4].try_into().unwrap() };
            let mut next = Vec::with_capacity(data.len() / 4);
            for j in 0..h / 2 {
                for i in 0..w / 2 {
                    let (i, j) = (i * 2, j * 2);
                    next.extend_from_slice(&halve([at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)]));
                }
            }
            next
        } else {
            Vec::new()
        };
        out.push(Patch { tex, mip: mip as u32, x: (x >> mip) as u32, y: (y >> mip) as u32, w: w as u32, h: h as u32, data });
        (w, h, data) = (w / 2, h / 2, next);
    }
}

fn half_plain(p: [[u8; 4]; 4]) -> [u8; 4] {
    std::array::from_fn(|c| ((p[0][c] as u16 + p[1][c] as u16 + p[2][c] as u16 + p[3][c] as u16 + 2) / 4) as u8)
}

/// Colours average as light does.
/// The fourth number says how much a spot glows in its own colour,
/// so it is averaged by the light it gives.
fn half_colour(p: [[u8; 4]; 4]) -> [u8; 4] {
    if p[0] == p[1] && p[0] == p[2] && p[0] == p[3] {
        return p[0];
    }
    static TABLES: std::sync::LazyLock<([f32; 256], [u8; 4096])> = std::sync::LazyLock::new(|| {
        let light = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).power(2.4) };
        let code = |v: f32| if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.power(1.0 / 2.4) - 0.055 };
        (std::array::from_fn(|i| light(i as f32 / 255.0)), std::array::from_fn(|i| (code(i as f32 / 4095.0) * 255.0 + 0.5) as u8))
    });
    let (light, code) = &*TABLES;
    let mut sum = [0.0f32; 3];
    let (mut glow, mut all) = (0.0, 0.0);
    for q in p {
        let mut l = 0.0;
        for c in 0..3 {
            let v = light[q[c] as usize];
            sum[c] += v;
            l += v;
        }
        all += l;
        glow += l * q[3] as f32;
    }
    let c = |v: f32| code[(v * 0.25 * 4095.0 + 0.5) as usize];
    [c(sum[0]), c(sum[1]), c(sum[2]), if all > 0.0 { (glow / all + 0.5) as u8 } else { 0 }]
}

/// 16-bit float for a plain,
/// non-negative number.
pub fn half_float(v: f32) -> u16 {
    if v < 6.2e-5 {
        return 0;
    }
    let b = v.to_bits();
    let e = ((b >> 23) & 255) as i32 - 127 + 15;
    ((e as u32) << 10 | ((b >> 13) & 1023)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_round_trip() {
        for v in [0.0, 0.5, 1.0, 4.0, 63.97, 90.25] {
            let b = half_float(v) as u32;
            let e = (b >> 10) as i32;
            let back = if b == 0 { 0.0 } else { (1.0 + (b & 1023) as f32 / 1024.0) * f32::from_bits(((e - 15 + 127) as u32) << 23) };
            assert!((back - v).abs() < 0.07, "{v} became {back}");
        }
    }
}
