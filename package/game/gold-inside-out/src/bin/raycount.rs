//! Counts what the ground shader reads from the height map per pixel,
//! by walking the same rays here:
//! first a coarse look for each square of pixels,
//! then every pixel from there.
//! `raycount [width of the land in pixels, 3840] [side of a square, 8] [level at which pixels start, 2]`
//!
//! What:
//!     A measuring program that repeats the ray walk of the land shader `ground.wgsl` on the computer
//!     and counts how many height map reads the old way and the new way need for every pixel.
//!     Both ways walk every `skip`th pixel of seven camera positions along the valley.
//! Why:
//!     The land is drawn for the whole screen every frame,
//!     and the coarse look per square of pixels saves most height map reads;
//!     this program measures the saving and checks that both ways meet the land at the same place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node raycount.ts [wide=3840] [square=8] [first=2]
//! // counts height map reads per pixel for the ground shader's ray walk
//! ```

/// What:
///     `bevy::math` re-exports the 2D and 3D vector types of the `glam` crate with their `f32` components:
///     `Vec2` is a pair of floats and `Vec3` a triple,
///     and `vec2` builds a `Vec2`.
///     Their siblings are the 64-bit `DVec2` and `DVec3` and the integer `IVec2` and `IVec3`.
/// Why:
///     The ray walk and the terrain queries work in 3D and in map cells with two coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vector2, Vector3, vec2 } from 'three';
/// ```
use bevy::math::{Vec2, Vec3, vec2};
/// What:
///     `gold_inside_out` is the game's own library crate.
///     `render::View` is the camera above the valley:
///     its position `pos`,
///     its forward `fwd`,
///     up `up` and right `right` directions,
///     its half-angle tangent `k` and its picture aspect.
///     `world::level::Level` describes the one stage,
///     and `world::terrain::*` brings `Terrain`,
///     the height map with its surface heights,
///     the map width `MAP_W` in cells and `HEIGHT_MIPS`,
///     the number of levels of its pyramid of highest points.
/// Why:
///     The program places the same camera the game uses and walks the same terrain data as the shader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { View } from '../render/view';
/// import { Level } from '../world/level';
/// import * as terrain from '../world/terrain';
/// ```
use gold_inside_out::{render::View, world::{level::Level, terrain::*}};

/// What:
///     `Map` holds the two views of the land the ray walk reads:
///     `mips`,
///     the pyramid of highest points,
///     and `land`,
///     the grown terrain itself.
/// Why:
///     The coarse levels answer "is anything in this block higher than the ray" cheaply,
///     and the terrain gives the exact surface at the finest level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Map = { mips: [number, Uint16Array][]; land: Terrain };
/// ```
struct Map {
    /// One row for each level of the pyramid of highest points:
    /// its width in cells and the highest height of each block,
    /// as unsigned 16-bit numbers in 1/256ths of a game unit.
    mips: Vec<(usize, Vec<u16>)>,
    /// The grown terrain,
    /// which gives the exact surface height of the land.
    land: Terrain,
}
/// What:
///     `impl Map` holds the two queries the ray walk makes on the land:
///     `top` for a block's highest point in the pyramid,
///     and `h` for the exact surface height at a spot.
/// Why:
///     The walk reads coarse blocks while it skips and exact heights only at the finest level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Map { top(cell: Vec2, lv: number): number; h(p: Vec2): number; }
/// ```
impl Map {
    /// What:
    ///     `top` gives the highest point of the block `cell` at level `lv` of the pyramid,
    ///     in game units,
    ///     with the cell moved inside the map when it lies outside.
    /// Why:
    ///     The walk tests the ray against this highest point to skip a whole block in one step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function top(cell: Vec2, lv: number): number {
    ///   const [w, m] = this.mips[lv];
    ///   return m[clampY(cell.y) * w + clampX(cell.x)] / 256;
    /// }
    /// ```
    fn top(&self, cell: Vec2, lv: usize) -> f32 {
        let (w, ref m) = self.mips[lv];
        return m[(cell.y.max(0.0) as usize).min(m.len() / w - 1) * w + (cell.x.max(0.0) as usize).min(w - 1)] as f32 / 256.0
    }
    /// What:
    ///     `h` gives the exact surface height of the land at the world spot `p`,
    ///     water included,
    ///     in game units.
    ///     The world has four map cells per game unit,
    ///     and its x is moved so the middle of the valley stands at zero.
    /// Why:
    ///     At the finest level the walk compares the ray against the real surface it would hit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function h(p: Vec2): number {
    ///   return this.land.surface(vec2(p.x / 4 - 256, p.y / 4));
    /// }
    /// ```
    fn h(&self, p: Vec2) -> f32 {
        return self.land.surface(vec2(p.x / 4.0 - 256.0, p.y / 4.0))
    }
}

/// What:
///     `Work` counts what one ray or one coarse look cost:
///     `steps` is the number of walk steps it took,
///     and `reads` is the number of height map reads those steps made.
/// Why:
///     The program sums these over pixels to say how many reads each way needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Work = { steps: number; reads: number };
/// ```
#[derive(Default, Clone, Copy)]
struct Work {
    /// Number of walk steps taken.
    steps: u32,
    /// Number of height map reads made.
    reads: u32,
}

/// What:
///     The same as `march` in ground.wgsl.
///     `march` walks a ray from `ro` in direction `rd` from distance `from` on to the land,
///     one level of the pyramid of highest points at a time:
///     it skips blocks the ray passes above,
///     and at the finest level interpolates between two surface heights to find where the ray enters the land.
///     It counts its steps and reads in `w` and returns the distance along the ray where it hit,
///     or 640.0 when it reaches the farthest distance the shader looks.
/// Why:
///     Repeating the shader's walk here counts the height map reads per pixel,
///     which a shader on the graphics card cannot report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function march(map: Map, ro: Vec3, rd: Vec3, from: number, first: number, w: Work): number {
///   // walk the pyramid from `first` down to exact cells, skipping blocks above the ray
/// }
/// ```
fn march(map: &Map, ro: Vec3, rd: Vec3, from: f32, first: usize, w: &mut Work) -> f32 {
    let m0 = vec2((ro.x + 256.0) * 4.0, ro.y * 4.0);
    let mut dm = vec2(rd.x, rd.y) * 4.0;
    if dm.x.abs() < 1e-5 {
        dm.x = 1e-5;
    }
    let inv = Vec2::ONE / dm;
    let side = vec2((dm.x > 0.0) as u8 as f32, (dm.y > 0.0) as u8 as f32);
    let (mut t, mut lv) = (from, first);
    for _ in 0..224 {
        if t > 640.0 {
            return 640.0;
        }
        w.steps += 1;
        let size = (1 << lv) as f32;
        let m = m0 + dm * t;
        let cell = ((m + dm.signum() * 0.004) / size).floor();
        let te2 = ((cell + side) * size - m0) * inv;
        let te = te2.x.min(te2.y).max(t);
        w.reads += 1;
        let top = map.top(cell, lv);
        let (z0, z1) = (ro.z + rd.z * t, ro.z + rd.z * te);
        if z0.min(z1) > top {
            t = te;
            lv = (lv + 1).min(6);
            continue;
        }
        if lv == 0 {
            w.reads += 4;
            let (d0, d1) = (z0 - map.h(m), z1 - map.h(m0 + dm * te));
            if d0 <= 0.0 {
                return t;
            }
            if d1 <= 0.0 {
                return t + (te - t) * d0 / (d0 - d1);
            }
            t = te;
            continue;
        }
        if z0 > top {
            t = ((top - ro.z) / rd.z).clamp(t, te);
        }
        lv -= 1;
    }
    return t
}

/// What:
///     The same as `look` in ground.wgsl:
///     how far a whole square of pixels sees before land can begin.
///     `e` is how much wider the bundle of rays gets on each side for one unit of depth:
///     across,
///     along,
///     and down.
///     It walks from `from` at the level of a 32-cell block,
///     grows the bundle with each step and returns the distance where the bundle is a fifth of the square,
///     counting its steps and its four reads per level in `w`.
/// Why:
///     Every pixel of one square can begin its own walk from that distance,
///     which saves the coarse part of the walk for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function look(map: Map, ro: Vec3, rd: Vec3, from: number, e: Vec3, w: Work): number {
///   // walk from a coarse level, widening the bundle of rays with depth, until it is as wide as the square
/// }
/// ```
fn look(map: &Map, ro: Vec3, rd: Vec3, from: f32, e: Vec3, w: &mut Work) -> f32 {
    let m0 = vec2((ro.x + 256.0) * 4.0, ro.y * 4.0);
    let dm = vec2(rd.x, rd.y) * 4.0;
    let e2 = vec2(e.x, e.y) * 4.0;
    let fall = rd.z - e.z;
    let (mut t, mut lv) = (from, 5usize);
    for _ in 0..96 {
        if t > 640.0 {
            return 640.0;
        }
        let size = (1 << lv) as f32;
        let room = Vec2::splat(size) - e2 * 2.0 * t;
        if room.min_element() < size * 0.2 {
            // The bundle is as wide as the squares here.
            if lv >= 6 {
                return t;
            }
            return t;
        }
        w.steps += 1;
        let d2 = room / (dm.abs() + e2);
        let te = t + d2.min_element() * 0.999;
        let lo = (m0 + dm * t - e2 * t).min(m0 + dm * te - e2 * te);
        let c = (lo / size).floor();
        w.reads += 4;
        let top = map.top(c, lv).max(map.top(c + Vec2::X, lv)).max(map.top(c + Vec2::Y, lv)).max(map.top(c + Vec2::ONE, lv));
        if ro.z + fall * te > top {
            t = te;
            lv = (lv + 1).min(6);
            continue;
        }
        if fall < 0.0 {
            t = ((top - ro.z) / fall).clamp(t, te);
        }
        if lv == 0 {
            return t;
        }
        lv -= 1;
    }
    return t
}

/// What:
///     `main` is where the program starts.
///     It reads the optional numbers `wide` (the width of the land in pixels),
///     `square` (the side of a square of pixels) and `first` (the level at which a pixel starts its own walk),
///     grows the terrain and builds the pyramid of highest points.
///     For seven positions of the camera along the valley it casts rays for every `skip`th pixel of the screen,
///     counts the steps and reads of the old way from level 5 and of the new way with one `look` per square,
///     counts the pixels where the two ways differ,
///     and prints a line for each camera position and the totals.
/// Why:
///     This is the whole measuring program:
///     it says how many reads the coarse look saves and whether it changes which land the rays meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const [wide, square, first] = [3840, 8, 2];
///   const map = buildMap();
///   for (const cy of [40, 380, 560, 1080, 1340, 1800, 2200]) {
///     const view = View.at(cy, 9 / 16);
///     // count old and new reads over sampled pixels, then print the line
///   }
/// }
/// ```
fn main() {
    let n = |i: usize, or: usize| return std::env::args().nth(i).and_then(|v| return v.parse().ok()).unwrap_or(or);
    let (wide, square, first) = (n(1, 3840), n(2, 8), n(3, 2));
    let land = Terrain::grow(&Level::stage_one());
    // The whole pyramid of highest points.
    let mut mips: Vec<(usize, Vec<u16>)> = Vec::new();
    let (w, h) = (MAP_W, land.rows);
    let at = |x: usize, y: usize| return land.h[y.min(h - 1) * w + x.min(w - 1)];
    let mut cur: Vec<u16> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); return at(x, y).max(at(x + 1, y)).max(at(x, y + 1)).max(at(x + 1, y + 1)).max(1024) }).collect();
    let mut cw = w;
    for _ in 0..HEIGHT_MIPS {
        let ch = cur.len() / cw;
        let (nw, nh) = (cw / 2, ch / 2);
        let next = (0..nw * nh).map(|i| { let (x, y) = (i % nw * 2, i / nw * 2); return cur[y * cw + x].max(cur[y * cw + x + 1]).max(cur[(y + 1) * cw + x]).max(cur[(y + 1) * cw + x + 1]) }).collect();
        mips.push((cw, std::mem::replace(&mut cur, next)));
        cw = nw;
    }
    let map = Map { mips, land };
    let high = wide * 9 / 16;
    // Some pixels of each square, and some squares.
    let skip = (wide / 480).max(1);
    let (mut all_old, mut all_new, mut count) = (Work::default(), Work::default(), 0u32);
    for cy in [40.0f32, 380.0, 560.0, 1080.0, 1340.0, 1800.0, 2200.0] {
        let v = View::at(cy, 9.0 / 16.0);
        let ray = |x: f32, y: f32| return v.fwd + v.right * (x / wide as f32 * 2.0 - 1.0) * v.k + v.up * (1.0 - y / high as f32 * 2.0) * v.k * v.aspect;
        let (mut old, mut fine, mut coarse, mut pixels, mut wrong, mut most) = (Work::default(), Work::default(), Work::default(), 0u32, 0u32, 0u32);
        let begin = |rd: Vec3| return ((108.0 - v.pos.z) / rd.z).max(8.0);
        for (i, py) in (0..high).step_by(skip).enumerate() {
            for (j, px) in (0..wide).step_by(skip).enumerate() {
                let rd = ray(px as f32 + 0.5, py as f32 + 0.5);
                let mut a = Work::default();
                let t_old = march(&map, v.pos, rd, begin(rd), 5, &mut a);
                // The square that this pixel lies in.
                let s = square as f32;
                let mid = ray((px / square) as f32 * s + s * 0.5, (py / square) as f32 * s + s * 0.5);
                let half = (s * 0.5 + 0.5) * 2.0 * v.k / wide as f32;
                let mut c = Work::default();
                let from = look(&map, v.pos, mid, begin(mid - v.up * half), Vec3::new(half, half * v.up.y, half * v.up.z), &mut c);
                let mut b = Work::default();
                let t_new = march(&map, v.pos, rd, from.max(begin(rd)), first, &mut b);
                if from > t_old + 0.01 || (t_new - t_old).abs() > 0.05 {
                    wrong += 1;
                }
                let _ = (i, j);
                pixels += 1;
                most = most.max(b.steps);
                for (to, work) in [(&mut old, a), (&mut fine, b), (&mut coarse, c)] {
                    to.steps += work.steps;
                    to.reads += work.reads;
                }
            }
        }
        let per = |steps: u32| return steps as f32 / pixels as f32;
        let share = 1.0 / (square * square) as f32;
        println!("camera at {cy:5}: before {:.1} steps, {:.1} reads a pixel; now {:.1} steps (most {most}), {:.1} reads and {:.1} for the coarse look; {wrong} of {pixels} differ", per(old.steps), per(old.reads), per(fine.steps), per(fine.reads), per(coarse.reads) * share);
        all_old.reads += old.reads;
        all_new.reads += fine.reads;
        count += pixels;
    }
    println!("all: {:.1} reads a pixel before, {:.1} now", all_old.reads as f32 / count as f32, all_new.reads as f32 / count as f32);
}
