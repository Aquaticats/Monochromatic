//! Counts what the ground shader reads from the height map per pixel,
//! by walking the same rays here:
//! first a coarse look for each square of pixels,
//! then every pixel from there.
//! `raycount [width of the land in pixels, 3840] [side of a square, 8] [level at which pixels start, 2]`

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

use bevy::math::{Vec2, Vec3, vec2};
use gold_inside_out::{render::View, world::{level::Level, terrain::*}};

struct Map {
    mips: Vec<(usize, Vec<u16>)>,
    land: Terrain,
}
impl Map {
    fn top(&self, cell: Vec2, lv: usize) -> f32 {
        let (w, ref m) = self.mips[lv];
        m[(cell.y.max(0.0) as usize).min(m.len() / w - 1) * w + (cell.x.max(0.0) as usize).min(w - 1)] as f32 / 256.0
    }
    fn h(&self, p: Vec2) -> f32 {
        self.land.surface(vec2(p.x / 4.0 - 256.0, p.y / 4.0))
    }
}
#[derive(Default, Clone, Copy)]
struct Work {
    steps: u32,
    reads: u32,
}

/// The same as `march` in ground.wgsl.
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
    t
}

/// The same as `look` in ground.wgsl:
/// how far a whole square of pixels sees before land can begin.
/// `e` is how much wider the bundle of rays gets on each side for one unit of depth:
/// across,
/// along,
/// and down.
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
    t
}

fn main() {
    let n = |i: usize, or: usize| std::env::args().nth(i).and_then(|v| v.parse().ok()).unwrap_or(or);
    let (wide, square, first) = (n(1, 3840), n(2, 8), n(3, 2));
    let land = Terrain::grow(&Level::stage_one());
    // The whole pyramid of highest points.
    let mut mips: Vec<(usize, Vec<u16>)> = Vec::new();
    let (w, h) = (MAP_W, land.rows);
    let at = |x: usize, y: usize| land.h[y.min(h - 1) * w + x.min(w - 1)];
    let mut cur: Vec<u16> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); at(x, y).max(at(x + 1, y)).max(at(x, y + 1)).max(at(x + 1, y + 1)).max(1024) }).collect();
    let mut cw = w;
    for _ in 0..HEIGHT_MIPS {
        let ch = cur.len() / cw;
        let (nw, nh) = (cw / 2, ch / 2);
        let next = (0..nw * nh).map(|i| { let (x, y) = (i % nw * 2, i / nw * 2); cur[y * cw + x].max(cur[y * cw + x + 1]).max(cur[(y + 1) * cw + x]).max(cur[(y + 1) * cw + x + 1]) }).collect();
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
        let ray = |x: f32, y: f32| v.fwd + v.right * (x / wide as f32 * 2.0 - 1.0) * v.k + v.up * (1.0 - y / high as f32 * 2.0) * v.k * v.aspect;
        let (mut old, mut fine, mut coarse, mut pixels, mut wrong, mut most) = (Work::default(), Work::default(), Work::default(), 0u32, 0u32, 0u32);
        let begin = |rd: Vec3| ((108.0 - v.pos.z) / rd.z).max(8.0);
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
                for (to, w) in [(&mut old, a), (&mut fine, b), (&mut coarse, c)] {
                    to.steps += w.steps;
                    to.reads += w.reads;
                }
            }
        }
        let per = |v: u32| v as f32 / pixels as f32;
        let share = 1.0 / (square * square) as f32;
        println!("camera at {cy:5}: before {:.1} steps, {:.1} reads a pixel; now {:.1} steps (most {most}), {:.1} reads and {:.1} for the coarse look; {wrong} of {pixels} differ", per(old.steps), per(old.reads), per(fine.steps), per(fine.reads), per(coarse.reads) * share);
        all_old.reads += old.reads;
        all_new.reads += fine.reads;
        count += pixels;
    }
    println!("all: {:.1} reads a pixel before, {:.1} now", all_old.reads as f32 / count as f32, all_new.reads as f32 / count as f32);
}
