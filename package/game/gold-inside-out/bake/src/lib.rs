//! The shapes of everything that moves,
//! and how one picture of one of them is drawn.
//! The sheets in the
//! game are made with it (see main.rs),
//! and on a screen with many pixels the game itself draws larger
//! pictures with it while it runs.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

pub mod models;
mod sdf;
mod squadron;

use glam::{Vec2, Vec3, vec2, vec3};
use models::{Model, Views};

/// Pictures show a little more than the unit ball,
/// so edges never touch the neighbour.
pub const PAD: f32 = 1.06;
const CHASE_ROLL: f32 = 100.0;
const CHASE_LOW: f32 = 4.0;
const CHASE_HIGH: f32 = 80.0;
const ABOVE_MAX: f32 = 100.0;

/// Direction from the model to the viewer for one picture,
/// and the picture's right and up.
/// The ground shader's `frame_dir` must say the same.
pub fn frame_basis(v: Views, i: u32, j: u32) -> (Vec3, Vec3, Vec3) {
    match v {
        Views::Chase { cols, rows } => {
            let a = (CHASE_ROLL * i as f32 / (cols - 1) as f32).to_radians();
            let b = (CHASE_LOW + (CHASE_HIGH - CHASE_LOW) * j as f32 / (rows - 1) as f32).to_radians();
            let f = vec3(a.sin() * b.cos(), -b.sin(), a.cos() * b.cos());
            let up = (Vec3::Y - f * f.y).normalize();
            (f, up.cross(f), up)
        }
        Views::Above { .. } | Views::Half { .. } => {
            let g = match v {
                Views::Half { cols, rows } => vec2(i as f32 / (cols - 1) as f32, j as f32 / (rows - 1) as f32 * 2.0 - 1.0),
                Views::Above { n } => vec2(i as f32, j as f32) / (n - 1) as f32 * 2.0 - Vec2::ONE,
                _ => unreachable!(),
            };
            let l = g.length();
            let th = l.min(1.0) * ABOVE_MAX.to_radians();
            let dir = if l > 1e-5 { g / l } else { vec2(1.0, 0.0) };
            let f = vec3(th.sin() * dir.x, th.sin() * dir.y, th.cos());
            // Turn the y axis by the shortest turn that brings z to f.
            let up = Vec3::Y - (f + Vec3::Z) * (f.y / (1.0 + f.z));
            (f, up.cross(f), up)
        }
    }
}

/// Where a direction to the viewer lies between the pictures,
/// 0 to 1 on both axes.
/// For the right side only,
/// unless all sides are drawn.
/// The game's shaders do the same:
/// `grid_of` in pictures.wgsl.
pub fn place(v: Views, d: Vec3) -> Vec2 {
    let at = match v {
        Views::Chase { .. } => {
            let (a, b) = (d.x.atan2(d.z).to_degrees(), (-d.y).clamp(-1.0, 1.0).asin().to_degrees());
            vec2(a / CHASE_ROLL, (b - CHASE_LOW) / (CHASE_HIGH - CHASE_LOW))
        }
        Views::Above { .. } | Views::Half { .. } => {
            let th = d.z.clamp(-1.0, 1.0).acos().to_degrees().min(ABOVE_MAX) / ABOVE_MAX;
            let g = vec2(d.x, d.y).normalize_or_zero() * th;
            vec2(if matches!(v, Views::Half { .. }) { g.x } else { g.x * 0.5 + 0.5 }, g.y * 0.5 + 0.5)
        }
    };
    at.clamp(Vec2::ZERO, Vec2::ONE)
}

#[derive(Clone, Copy)]
pub struct Px {
    pub col: Vec3,
    pub a: f32,
    pub n: Vec2,
    pub depth: f32,
    pub glow: f32,
}

fn normal(m: &Model, p: Vec3) -> Vec3 {
    let e = 0.0016;
    let d = |v: Vec3| (m.shape)(p + v * e).0 - (m.shape)(p - v * e).0;
    vec3(d(Vec3::X), d(Vec3::Y), d(Vec3::Z)).normalize_or(Vec3::Z)
}

/// What a ray meets.
#[derive(Clone, Copy)]
struct Hit {
    col: Vec3,
    n: Vec3,
    depth: f32,
    glow: f32,
}

/// Follow the ray through `o` against `f`,
/// from `t` on.
fn ray(m: &Model, f: Vec3, o: Vec3, mut t: f32) -> Option<Hit> {
    let r2 = o.length_squared();
    if r2 > 1.0 {
        return None;
    }
    let half = (1.0 - r2).sqrt() + 0.01;
    t = t.max(-half);
    for _ in 0..110 {
        let p = o - f * t;
        let (d, mat) = (m.shape)(p);
        if d < 0.0011 {
            let n = normal(m, p);
            let paint = (m.paint)(mat, p, n);
            // Corners get less light.
            let mut occ = 0.0;
            for k in 1..=5 {
                let h = 0.035 * k as f32;
                occ += (h - (m.shape)(p + n * h).0).max(0.0) / h * 0.62f32.powi(k);
            }
            let ao = (1.0 - occ * 0.62).clamp(0.25, 1.0);
            return Some(Hit { col: paint.alb * (ao + (1.0 - ao) * paint.glow), n, depth: p.dot(f), glow: paint.glow });
        }
        t += d * STEP;
        if t > half {
            break;
        }
    }
    None
}
/// The shapes say a little too much about how far away they are.
const STEP: f32 = 0.86;

/// A pixel from its `ss` by `ss` samples;
/// `t` is where their rays may start.
fn pixel(m: &Model, (f, u, v): (Vec3, Vec3, Vec3), (x, y): (usize, usize), size: usize, ss: usize, t: f32) -> Option<(Hit, f32)> {
    let mut sum = Hit { col: Vec3::ZERO, n: Vec3::ZERO, depth: 0.0, glow: 0.0 };
    let mut hits = 0;
    for s in 0..ss * ss {
        let sx = (x as f32 + ((s % ss) as f32 + 0.5) / ss as f32) / size as f32 * 2.0 - 1.0;
        let sy = 1.0 - (y as f32 + ((s / ss) as f32 + 0.5) / ss as f32) / size as f32 * 2.0;
        if let Some(h) = ray(m, f, (u * sx + v * sy) * PAD, t) {
            sum.col += h.col;
            sum.n += h.n;
            sum.depth += h.depth;
            sum.glow += h.glow;
            hits += 1;
        }
    }
    (hits > 0).then(|| {
        let k = 1.0 / hits as f32;
        (Hit { col: sum.col * k, n: sum.n.normalize_or(f), depth: sum.depth * k, glow: sum.glow * k }, hits as f32 / (ss * ss) as f32)
    })
}

/// One picture,
/// with the same care for every pixel.
pub fn draw(m: &Model, i: u32, j: u32, size: usize, ss: usize) -> Vec<Px> {
    draw_from(m, frame_basis(m.views, i, j), size, ss)
}
/// The same from any side:
/// towards the viewer,
/// right and up.
pub fn draw_from(m: &Model, way: (Vec3, Vec3, Vec3), size: usize, ss: usize) -> Vec<Px> {
    let px = (0..size * size).map(|k| pixel(m, way, (k % size, k / size), size, ss, -9.0)).collect();
    finish(px, way, size, 10)
}

/// The same several times as fast:
/// neighbours share the way to the shape,
/// and only where something ends
/// or changes does a pixel get more than one sample.
/// `size` is a multiple of 8.
pub fn draw_fast(m: &Model, i: u32, j: u32, size: usize) -> Vec<Px> {
    const B: usize = 8;
    let way @ (f, u, v) = frame_basis(m.views, i, j);
    let mut px: Vec<Option<(Hit, f32)>> = vec![None; size * size];
    let n = size / B;
    let mut from = vec![f32::MAX; n * n];
    // How far the corner of a block is from its middle.
    let reach = (B as f32 + 1.0) * 2f32.sqrt() / size as f32 * PAD;
    for by in 0..n {
        for bx in 0..n {
            let mid = |b: usize| (b as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let o = (u * mid(bx) - v * mid(by)) * PAD;
            let r = (o.length() - reach).max(0.0);
            if r > 1.0 {
                continue;
            }
            let half = (1.0 - r * r).sqrt() + 0.01;
            let mut t = -half;
            while t <= half {
                let go = (m.shape)(o - f * t).0 * STEP - reach;
                if go < reach * 0.4 {
                    from[by * n + bx] = t;
                    for y in by * B..by * B + B {
                        for x in bx * B..bx * B + B {
                            px[y * size + x] = pixel(m, way, (x, y), size, 1, t);
                        }
                    }
                    break;
                }
                t += go;
            }
        }
    }
    // Where something ends: nine samples. Where only the paint or the slope changes: four.
    let mut more = vec![1u8; size * size];
    for y in 0..size {
        for x in 0..size {
            let c = y * size + x;
            for (o, there) in [(1, x + 1 < size), (size, y + 1 < size)] {
                if !there {
                    continue;
                }
                let need = match (&px[c], &px[c + o]) {
                    (None, None) => 1,
                    (Some((a, _)), Some((b, _))) => {
                        if (a.depth - b.depth).abs() > 0.06 {
                            3
                        } else if (a.col - b.col).abs().max_element() > 0.035 || a.n.dot(b.n) < 0.94 || (a.glow - b.glow).abs() > 0.05 {
                            2
                        } else {
                            1
                        }
                    }
                    _ => 3,
                };
                more[c] = more[c].max(need);
                more[c + o] = more[c + o].max(need);
            }
        }
    }
    for (c, &ss) in more.iter().enumerate() {
        let (x, y) = (c % size, c / size);
        let t = from[y / B * n + x / B];
        if ss > 1 && t < f32::MAX {
            px[c] = pixel(m, way, (x, y), size, ss as usize, t);
        }
    }
    // As far as in the small pictures, seen from the middle of the thing.
    finish(px, way, size, size * 10 / 192)
}

/// The surface of a picture at half its size:
/// which way it faces,
/// seen from the picture (rg),
/// its depth (b)
/// and its glow (a).
pub fn surface(px: &[Px], size: usize) -> Vec<u8> {
    let q8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let half = size / 2;
    let mut out = Vec::with_capacity(half * half * 4);
    for y in 0..half {
        for x in 0..half {
            let (mut n, mut d, mut g, mut w) = (Vec2::ZERO, 0.0, 0.0, 0.0);
            for k in 0..4 {
                let p = &px[(y * 2 + k / 2) * size + x * 2 + k % 2];
                let a = p.a + 0.001;
                n += p.n * a;
                d += p.depth * a;
                g += p.glow * a;
                w += a;
            }
            out.extend([q8(n.x / w * 0.5 + 0.5), q8(n.y / w * 0.5 + 0.5), q8(d / w * 0.5 + 0.5), q8(g / w)]);
        }
    }
    out
}

/// The depth alone,
/// at half the size, -1 to 1.
pub fn depth(px: &[Px], size: usize) -> Vec<f32> {
    let half = size / 2;
    (0..half * half)
        .map(|c| {
            let four = [0, 1, size, size + 1].map(|k| &px[c / half * 2 * size + c % half * 2 + k]);
            four.iter().map(|p| p.depth * (p.a + 0.001)).sum::<f32>() / four.iter().map(|p| p.a + 0.001).sum::<f32>()
        })
        .collect()
}

fn finish(px: Vec<Option<(Hit, f32)>>, (_, u, v): (Vec3, Vec3, Vec3), size: usize, spread: usize) -> Vec<Px> {
    let none = Px { col: Vec3::ZERO, a: 0.0, n: Vec2::ZERO, depth: 0.0, glow: 0.0 };
    let mut out: Vec<Px> = px.into_iter().map(|p| p.map_or(none, |(h, a)| Px { col: h.col, a, n: vec2(h.n.dot(u), h.n.dot(v)), depth: h.depth, glow: h.glow })).collect();
    // Spread the edge colours outwards so smoothing never picks up black.
    let mut known: Vec<bool> = out.iter().map(|p| p.a > 0.0).collect();
    let around = |c: usize| {
        let (x, y) = ((c % size) as i32, (c / size) as i32);
        [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)]
            .into_iter()
            .map(move |(dx, dy)| (x + dx, y + dy))
            .filter(move |&(a, b)| a >= 0 && b >= 0 && a < size as i32 && b < size as i32)
            .map(move |(a, b)| b as usize * size + a as usize)
    };
    let mut rim: Vec<usize> = (0..size * size).filter(|&c| !known[c] && around(c).any(|q| known[q])).collect();
    for _ in 0..spread {
        let new: Vec<Px> = rim
            .iter()
            .map(|&c| {
                let (mut p, mut w) = (none, 0.0);
                for q in around(c).filter(|&q| known[q]) {
                    p.col += out[q].col;
                    p.n += out[q].n;
                    p.depth += out[q].depth;
                    p.glow += out[q].glow;
                    w += 1.0;
                }
                Px { col: p.col / w, a: 0.0, n: p.n / w, depth: p.depth / w, glow: p.glow / w }
            })
            .collect();
        for (&c, p) in rim.iter().zip(new) {
            out[c] = p;
            known[c] = true;
        }
        let mut next: Vec<usize> = rim.iter().flat_map(|&c| around(c)).filter(|&q| !known[q]).collect();
        next.sort_unstable();
        next.dedup();
        rim = next;
    }
    out
}


#[cfg(test)]
mod tests {
    use super::*;
    /// The way to a picture and the way back.
    #[test]
    fn every_picture_is_found_from_its_own_side() {
        for m in models::all() {
            let (c, r) = match m.views {
                Views::Chase { cols, rows } | Views::Half { cols, rows } => (cols, rows),
                Views::Above { n } => (n, n),
            };
            for (i, j) in (0..r).flat_map(|j| (0..c).map(move |i| (i, j))) {
                let f = frame_basis(m.views, i, j).0;
                let at = place(m.views, f) * vec2(c as f32 - 1.0, r as f32 - 1.0);
                // The corners of a disc lie outside of it.
                let g = vec2(i as f32 / (c - 1) as f32, j as f32 / (r - 1) as f32 * 2.0 - 1.0);
                let out = match m.views {
                    Views::Chase { .. } => false,
                    Views::Half { .. } => g.length() > 1.0,
                    Views::Above { .. } => vec2(g.x * 2.0 - 1.0, g.y).length() > 1.0,
                };
                assert!(out || at.distance(vec2(i as f32, j as f32)) < 0.01, "{} {i} {j}: {at}", m.name);
            }
        }
    }

    /// The game shows a mine from below by turning it inside out (`mirror_of` in pictures.wgsl).
    #[test]
    fn a_mine_is_the_same_inside_out() {
        let m = models::all().into_iter().find(|m| m.name == "mine").unwrap();
        for k in 0..4000 {
            let p = vec3((k % 17) as f32 / 8.5 - 1.0, (k % 23) as f32 / 11.5 - 1.0, (k % 29) as f32 / 14.5 - 1.0) * 0.97 + 0.0031;
            let ((a, i), (b, j)) = ((m.shape)(p), (m.shape)(-p));
            assert!((a - b).abs() < 1e-4 && (i == j || a > 0.05), "{p}: {a} {i} and {b} {j}");
            let (a, b) = ((m.paint)(3, p, Vec3::Z).alb, (m.paint)(3, -p, Vec3::Z).alb);
            assert!(a.distance(b) < 1e-4 || ((p.y.atan2(p.x) * 6.0).sin() - 0.55).abs() < 1e-3, "{p}");
        }
    }
}
