//! The shapes of everything that moves,
//! and how one picture of one of them is drawn.
//! The sheets in the game are made with it (see main.rs),
//! and on a screen with many pixels the game itself draws larger pictures with it while it runs.
//!
//! What:
//!     The drawing library of the picture generator:
//!     it renders one model into a square picture of colour,
//!     coverage,
//!     surface direction,
//!     depth and glow,
//!     by marching a ray through the model's signed distance shape for every pixel.
//! Why:
//!     The `bake` program draws all picture sheets with it at build time,
//!     and the game calls the same code from `src/render/closeups.rs` to draw larger close-ups while flying.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function draw(m, i, j, size, ss): Px[];
//! // export function drawFast(m, i, j, size): Px[];
//! // export function surface(px, size): Uint8Array;
//! // export function depth(px, size): Float32Array;
//! ```
/// Declare the models module and its two helper modules.
/// What:
///     `mod models` is the crate's module of all the models in `bake/src/models.rs`,
///     `mod sdf` is the module of signed-distance shape helpers in `bake/src/sdf.rs`,
///     and `mod squadron` is the module of wing and body parts they share in `bake/src/squadron.rs`.
///     `mod models` is public because the bake program reads the list of models from it.
/// Why:
///     The library and the programs of the `bake` crate all use the same models and shape helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './models';
/// // sdf and squadron are private modules behind it
/// ```
pub mod models;
/// What:
///     `mod sdf` is the private module of signed-distance shape helpers in `bake/src/sdf.rs`:
///     spheres,
///     boxes,
///     capsules,
///     ellipsoids and their combinations.
/// Why:
///     `models` builds every model's shape function out of these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sdf from './sdf';
/// ```
mod sdf;
/// What:
///     `mod squadron` is the private module of the shared plane parts in `bake/src/squadron.rs`:
///     wings,
///     engines and other pieces that several models use.
/// Why:
///     The eight player planes and their enemy copies share these parts,
///     and both `models` and this crate use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as squadron from './squadron';
/// ```
mod squadron;

/// Import the vectors and helpers of the glam crate.
/// What:
///     `glam` is a small and fast linear algebra crate for Rust graphics programs.
///     `Vec2` is its two-number vector,
///     the sibling of `Vec3`,
///     `Vec3` is its three-number vector,
///     and `vec2(a, b)` and `vec3(x, y, z)` build them from plain numbers.
/// Why:
///     The drawing code works with directions and colours as `Vec3` and with picture positions and surface slopes as `Vec2`,
///     and glam's operations keep it short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vec2, Vec3, vec2, vec3 } from 'gl-matrix';
/// ```
use glam::{Vec2, Vec3, vec2, vec3};
/// Import the model record and the list of view directions.
/// What:
///     `Model` is the record of one moving thing,
///     and `Views` is the enum of the directions its pictures are drawn from.
/// Why:
///     `frame_basis`,
///     `place`,
///     `draw` and `draw_fast` read a model's `views` and match on the `Views` variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Model, Views } from './models';
/// ```
use models::{Model, Views};

/// What:
///     `pub const PAD: f32 = 1.06` is how much larger than the unit ball the picture's square is,
///     so that the model's edges never touch the next picture in the sheet.
///     `f32` is the 32-bit floating-point type,
///     the sibling of `f64` with more precision and twice the size.
/// Why:
///     Every model fits in a ball of radius 1,
///     and this margin keeps a pixel of one picture from bleeding into its neighbour when the sheet is filtered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAD = 1.06;
/// ```
/// Pictures show a little more than the unit ball,
/// so edges never touch the neighbour.
pub const PAD: f32 = 1.06;
/// What:
///     `const CHASE_ROLL: f32 = 100.0` is how far the chase pictures turn around the model,
///     in degrees,
///     from straight behind to one side.
/// Why:
///     `frame_basis` and `place` map the picture's columns to that range of roll angles,
///     and the shaders do the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHASE_ROLL = 100.0;
/// ```
const CHASE_ROLL: f32 = 100.0;
/// What:
///     `const CHASE_LOW: f32 = 4.0` is the lowest angle above the tail that a chase picture is drawn from,
///     in degrees.
/// Why:
///     `frame_basis` and `place` map the picture's rows from this angle up to `CHASE_HIGH`,
///     so the pictures cover from nearly level behind to high above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHASE_LOW = 4.0;
/// ```
const CHASE_LOW: f32 = 4.0;
/// What:
///     `const CHASE_HIGH: f32 = 80.0` is the highest angle above the tail that a chase picture is drawn from,
///     in degrees.
/// Why:
///     It is the top of the row range that `frame_basis` and `place` use for chase pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHASE_HIGH = 80.0;
/// ```
const CHASE_HIGH: f32 = 80.0;
/// What:
///     `const ABOVE_MAX: f32 = 100.0` is how far from straight above the directions of the above and half pictures reach,
///     in degrees.
///     Going past 90 degrees lets a model be seen a little from below.
/// Why:
///     `frame_basis` and `place` spread the disc of directions up to this tilt,
///     so the game can light the model from any side it is seen from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ABOVE_MAX = 100.0;
/// ```
const ABOVE_MAX: f32 = 100.0;

/// What:
///     `pub fn frame_basis(v: Views, i: u32, j: u32) -> (Vec3, Vec3, Vec3)` gives the three directions of one picture of a model:
///     from the model to the viewer,
///     the picture's right and the picture's up.
///     `v` is the model's list of views,
///     and `i` and `j` are the picture's column and row in that view's grid.
/// Why:
///     The picture generator and the game's close-up drawing need the same directions,
///     and the ground shader's `frame_dir` must say the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function frameBasis(v: Views, i: number, j: number): [Vec3, Vec3, Vec3] {
///   // chase: roll and elevation; above/half: direction on a tilted disc
/// }
/// ```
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
            return (f, up.cross(f), up)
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
            return (f, up.cross(f), up)
        }
    }
}

/// What:
///     `pub fn place(v: Views, d: Vec3) -> Vec2` turns a direction `d` from the model to the viewer into where that viewer lies between the pictures of `v`,
///     with 0 to 1 on both axes.
///     For the right side only,
///     unless all sides are drawn.
/// Why:
///     The shaders look up the picture nearest to how a plane is seen from the camera with the same mapping,
///     which is `grid_of` in pictures.wgsl.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function place(v: Views, d: Vec3): Vec2 { ... }
/// ```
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
    return at.clamp(Vec2::ZERO, Vec2::ONE)
}

/// What:
///     `pub struct Px` is one finished pixel of a picture:
///     its colour,
///     how much of it is covered,
///     its surface direction as seen from the picture,
///     its depth and its glow.
///     `Vec3` is the three-number vector of colour,
///     `Vec2` is the two-number surface slope,
///     and `f32` is the 32-bit float used for the other numbers,
///     the sibling of `f64`.
/// Why:
///     The picture generator and the game's close-ups read these pixels to write the colour and surface sheets,
///     and later picture stages read them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Px = { col: Vec3; a: number; n: Vec2; depth: number; glow: number };
/// ```
#[derive(Clone, Copy)]
pub struct Px {
    /// The colour of the pixel,
    /// three channels from 0 to 1.
    pub col: Vec3,
    /// How much of the pixel the model covers,
    /// from 0 for nothing to 1 for full.
    pub a: f32,
    /// Which way the visible surface faces as seen from the picture:
    /// across in `x` and up in `y`.
    pub n: Vec2,
    /// How far the surface is from the model's middle along the view.
    pub depth: f32,
    /// How much the surface glows,
    /// from 0 to 1.
    pub glow: f32,
}

/// What:
///     `fn normal(m: &Model, p: Vec3) -> Vec3` gives the direction the model's surface faces at point `p`,
///     by sampling the shape's distance on both sides of `p` along each axis a small step `e` apart.
///     `&Model` borrows the model read-only.
/// Why:
///     `ray` needs a surface direction at every point where a ray meets the shape,
///     to light the paint and to record the slope in the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normal(m: Model, p: Vec3): Vec3 {
///   const e = 0.0016;
///   const d = (v: Vec3) => shapeAt(m, p + v * e) - shapeAt(m, p - v * e);
///   return new Vec3(d(X), d(Y), d(Z)).normalizeOr(Z);
/// }
/// ```
fn normal(m: &Model, p: Vec3) -> Vec3 {
    let e = 0.0016;
    let d = |v: Vec3| return (m.shape)(p + v * e).0 - (m.shape)(p - v * e).0;
    return vec3(d(Vec3::X), d(Vec3::Y), d(Vec3::Z)).normalize_or(Vec3::Z)
}

/// What:
///     `struct Hit` is what one ray met on the model:
///     the paint colour after shading,
///     the surface direction,
///     the depth along the ray and the glow.
/// Why:
///     `ray` returns one of these when it hits the shape,
///     and `pixel` averages many of them into one picture pixel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Hit = { col: Vec3; n: Vec3; depth: number; glow: number };
/// ```
/// What a ray meets.
#[derive(Clone, Copy)]
struct Hit {
    /// The paint colour at the hit,
    /// already shaded for corners that get less light.
    col: Vec3,
    /// The direction the surface faces there.
    n: Vec3,
    /// How far the hit is along the view.
    depth: f32,
    /// How much the paint glows there,
    /// from 0 to 1.
    glow: f32,
}

/// What:
///     `fn ray(m: &Model, f: Vec3, o: Vec3, mut t: f32) -> Option<Hit>` marches a ray through the model's shape until it comes within about 0.001 of the surface,
///     taking at most 110 steps.
///     `o` is the pixel's point on the picture plane,
///     `f` is the direction from the model to the viewer,
///     and `t` is the distance from which the march may start.
///     It returns `None` when the ray misses the unit ball or runs past it.
/// Why:
///     Every sample of every pixel in a picture comes from one of these marches,
///     and the step `STEP` leaves a little room so the ray does not overshoot thin parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ray(m: Model, f: Vec3, o: Vec3, t: number): Hit | null { ... }
/// ```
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
    return None
}
/// What:
///     `const STEP: f32 = 0.86` is the share of the distance to the surface that each ray step takes.
///     The sibling of this 32-bit float is `f64`,
///     which has more precision than measured distances need.
/// Why:
///     Taking a little less than the full distance keeps rays from stepping through thin wings and struts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP = 0.86;
/// ```
/// The shapes say a little too much about how far away they are.
const STEP: f32 = 0.86;

/// What:
///     `fn pixel(m, (f, u, v), (x, y), size, ss, t) -> Option<(Hit, f32)>` draws one pixel of a picture:
///     it casts `ss` by `ss` rays across the pixel's square and averages the hits into one `Hit`,
///     also returning the share of samples that hit.
///     `(f, u, v)` are the view's directions,
///     `size` is the picture's side in pixels,
///     and `t` is where each ray may start.
///     It returns `None` when no sample hit.
/// Why:
///     Averaging several samples per pixel gives smooth edges,
///     and the hit share becomes the pixel's coverage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pixel(m: Model, basis: [Vec3, Vec3, Vec3], at: [number, number], size: number, ss: number, t: number): [Hit, number] | null { ... }
/// ```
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
    return (hits > 0).then(|| {
        let k = 1.0 / hits as f32;
        return (Hit { col: sum.col * k, n: sum.n.normalize_or(f), depth: sum.depth * k, glow: sum.glow * k }, hits as f32 / (ss * ss) as f32)
    })
}

/// What:
///     `pub fn draw(m: &Model, i: u32, j: u32, size: usize, ss: usize) -> Vec<Px>` draws one picture of a model from view `i` and `j`,
///     `size` pixels on a side,
///     with `ss` by `ss` samples in every pixel.
/// Why:
///     The picture generator draws every sheet picture with it,
///     and the leaves example draws its truth pictures with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function draw(m: Model, i: number, j: number, size: number, ss: number): Px[] {
///   return drawFrom(m, frameBasis(m.views, i, j), size, ss);
/// }
/// ```
/// One picture,
/// with the same care for every pixel.
pub fn draw(m: &Model, i: u32, j: u32, size: usize, ss: usize) -> Vec<Px> {
    return draw_from(m, frame_basis(m.views, i, j), size, ss)
}
/// What:
///     `pub fn draw_from(m: &Model, way, size, ss) -> Vec<Px>` is `draw` with the view given directly as the direction towards the viewer and the picture's right and up,
///     rather than as a column and row of the model's views.
/// Why:
///     The leaves example draws a model from a chosen direction with it,
///     and `draw` itself goes through this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawFrom(m: Model, way: [Vec3, Vec3, Vec3], size: number, ss: number): Px[] { ... }
/// ```
/// The same from any side:
/// towards the viewer,
/// right and up.
pub fn draw_from(m: &Model, way: (Vec3, Vec3, Vec3), size: usize, ss: usize) -> Vec<Px> {
    let px = (0..size * size).map(|k| return pixel(m, way, (k % size, k / size), size, ss, -9.0)).collect();
    return finish(px, way, size, 10)
}

/// What:
///     `pub fn draw_fast(m: &Model, i: u32, j: u32, size: usize) -> Vec<Px>` draws one picture of a model much faster than `draw`,
///     by sharing one ray start between the 8 by 8 pixels of each block and giving a pixel more samples only where its neighbours differ in depth,
///     colour,
///     slope or glow.
///     `size` must be a multiple of 8.
///     Its edge spread is scaled to the picture size.
/// Why:
///     The game draws larger close-up pictures while flying,
///     where a frame cannot wait for the full per-pixel ray march of `draw`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawFast(m: Model, i: number, j: number, size: number): Px[] { ... }
/// ```
/// The same several times as fast:
/// neighbours share the way to the shape,
/// and only where something ends or changes does a pixel get more than one sample.
/// `size` is a multiple of 8.
pub fn draw_fast(m: &Model, i: u32, j: u32, size: usize) -> Vec<Px> {
    /// What:
    ///     `const B: usize = 8` is the side of the blocks of pixels that share one ray start,
    ///     in pixels.
    ///     `usize` is the address-sized unsigned integer,
    ///     the sibling of `u32` and `u64`.
    /// Why:
    ///     8 by 8 blocks are small enough that one start distance still fits all their pixels,
    ///     and `usize` indexes the pixel slices without casts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const B = 8;
    /// ```
    const B: usize = 8;
    let way @ (f, u, v) = frame_basis(m.views, i, j);
    let mut px: Vec<Option<(Hit, f32)>> = vec![None; size * size];
    let n = size / B;
    let mut from = vec![f32::MAX; n * n];
    // How far the corner of a block is from its middle.
    let reach = (B as f32 + 1.0) * 2f32.sqrt() / size as f32 * PAD;
    for by in 0..n {
        for bx in 0..n {
            let mid = |b: usize| return (b as f32 + 0.5) / n as f32 * 2.0 - 1.0;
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
    return finish(px, way, size, size * 10 / 192)
}

/// What:
///     `pub fn surface(px: &[Px], size: usize) -> Vec<u8>` builds the surface picture at half the size of a colour picture:
///     for each four pixels it averages the surface directions weighted by coverage,
///     then the depth and the glow,
///     and writes each of the four numbers as one byte from 0 to 255:
///     slope across and up,
///     depth and glow.
/// Why:
///     The game stores this smaller picture beside each colour sheet,
///     so the shaders know which way each lit surface faces and how deep it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function surface(px: Px[], size: number): Uint8Array {
///   // average 2x2 blocks into RGBA bytes: normal.x, normal.y, depth, glow
/// }
/// ```
/// The surface of a picture at half its size:
/// which way it faces,
/// seen from the picture (rg),
/// its depth (b) and its glow (a).
pub fn surface(px: &[Px], size: usize) -> Vec<u8> {
    let q8 = |v: f32| return (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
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
    return out
}

/// What:
///     `pub fn depth(px: &[Px], size: usize) -> Vec<f32>` gives the depth of a picture at half its size as numbers from -1 to 1,
///     averaging each four pixels weighted by coverage.
/// Why:
///     Some callers need the depth alone as numbers rather than bytes,
///     for example to compare or blur it without losing precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function depth(px: Px[], size: number): Float32Array {
///   // average 2x2 blocks weighted by coverage
/// }
/// ```
/// The depth alone,
/// at half the size, -1 to 1.
pub fn depth(px: &[Px], size: usize) -> Vec<f32> {
    let half = size / 2;
    return (0..half * half)
        .map(|c| {
            let four = [0, 1, size, size + 1].map(|k| return &px[c / half * 2 * size + c % half * 2 + k]);
            return four.iter().map(|p| return p.depth * (p.a + 0.001)).sum::<f32>() / four.iter().map(|p| return p.a + 0.001).sum::<f32>()
        })
        .collect()
}

/// What:
///     `fn finish(px, (_, u, v), size, spread) -> Vec<Px>` turns the raw hits of a picture into finished pixels:
///     it drops misses to transparent pixels,
///     turns each surface direction from a 3D vector into a `Vec2` across and up the picture,
///     and spreads the colour and values of covered edge pixels outward into uncovered neighbours for `spread` pixels.
/// Why:
///     Smoothing the picture later reads neighbouring pixels,
///     and without the spread it would pick up black outside the model's edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finish(px: (readonly [Hit, number])[], basis: [Vec3, Vec3, Vec3], size: number, spread: number): Px[] { ... }
/// ```
fn finish(px: Vec<Option<(Hit, f32)>>, (_, u, v): (Vec3, Vec3, Vec3), size: usize, spread: usize) -> Vec<Px> {
    let none = Px { col: Vec3::ZERO, a: 0.0, n: Vec2::ZERO, depth: 0.0, glow: 0.0 };
    let mut out: Vec<Px> = px.into_iter().map(|p| return p.map_or(none, |(h, a)| return Px { col: h.col, a, n: vec2(h.n.dot(u), h.n.dot(v)), depth: h.depth, glow: h.glow })).collect();
    // Spread the edge colours outwards so smoothing never picks up black.
    let mut known: Vec<bool> = out.iter().map(|p| return p.a > 0.0).collect();
    let around = |c: usize| {
        let (x, y) = ((c % size) as i32, (c / size) as i32);
        return [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)]
            .into_iter()
            .map(move |(dx, dy)| return (x + dx, y + dy))
            .filter(move |&(a, b)| return a >= 0 && b >= 0 && a < size as i32 && b < size as i32)
            .map(move |(a, b)| return b as usize * size + a as usize)
    };
    let mut rim: Vec<usize> = (0..size * size).filter(|&c| return !known[c] && around(c).any(|q| return known[q])).collect();
    for _ in 0..spread {
        let new: Vec<Px> = rim
            .iter()
            .map(|&c| {
                let (mut p, mut w) = (none, 0.0);
                for q in around(c).filter(|&q| return known[q]) {
                    p.col += out[q].col;
                    p.n += out[q].n;
                    p.depth += out[q].depth;
                    p.glow += out[q].glow;
                    w += 1.0;
                }
                return Px { col: p.col / w, a: 0.0, n: p.n / w, depth: p.depth / w, glow: p.glow / w }
            })
            .collect();
        for (&c, p) in rim.iter().zip(new) {
            out[c] = p;
            known[c] = true;
        }
        let mut next: Vec<usize> = rim.iter().flat_map(|&c| return around(c)).filter(|&q| return !known[q]).collect();
        next.sort_unstable();
        next.dedup();
        rim = next;
    }
    return out
}


/// Import the tests of this file.
/// What:
///     `mod tests` is the module that holds the unit tests of this file,
///     and the `#[path]` attribute takes them from the separate file `lib_tests.rs`.
///     It is compiled only in test builds,
///     as `#[cfg(test)]` says.
/// Why:
///     The tests live in their own file beside the code,
///     so the code file stays short and the tests are built only by the test task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lib_tests.ts beside lib.rs
/// ```
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
