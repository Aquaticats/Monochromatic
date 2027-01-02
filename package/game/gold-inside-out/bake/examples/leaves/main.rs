//! How well the game puts a thing together from its three nearest pictures,
//! for sides in between:
//! against the shape itself.
//! Prints how far off each way of doing it is,
//! and writes pictures of it.
//! `cargo run --release --manifest-path bake/Cargo.toml --example leaves -- side folder names...`
//!
//! What:
//!     An example program of the `bake` crate that compares two ways of reading the pictures of one model
//!     at a side that lies between three of the drawn pictures:
//!     `guess` steps a ray onto each picture's depth a few times,
//!     and `meet` walks along each picture to find where the shape's surface crosses the ray.
//!     It prints how far off each way is against a carefully drawn picture of that side,
//!     and writes a PNG picture with the truth and both ways for each look.
//! Why:
//!     The game shows a side between drawn pictures by blending its three nearest ones with a weight for each,
//!     and this program checks how close that comes to the shape itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node leaves.ts <side> <folder> <model...>
//! // compares guess and meet on picture sides between the drawn ones and writes a PNG
//! ```

/// What:
///     `bake` is the game's own crate that holds the shapes of everything that moves and the way one picture is drawn.
///     `PAD` is 1.06,
///     how much bigger than the unit ball a picture shows so that edges never touch the neighbour.
///     `Px` is one pixel of a drawn picture:
///     its colour,
///     coverage,
///     surface direction,
///     depth and glow.
///     `draw_fast` draws one picture quickly the way the game's large close-ups are drawn,
///     `draw_from` draws one picture from any side with the chosen care,
///     and `frame_basis` gives the direction towards the viewer and the picture's right and up for a numbered side.
///     `models::*` brings the `Model` type,
///     the `Views` enum and `all()`,
///     the list of every model.
///     `place` says where a direction lies between the drawn sides,
///     0 to 1 on both axes.
/// Why:
///     The program draws the three nearest pictures of each look with `draw_fast`,
///     draws the truth with `draw_from`,
///     and uses `place` to search for the direction that a look stands for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PAD, Px, drawFast, drawFrom, frameBasis, place } from '../src/lib';
/// import { all, Model, Views } from '../src/models';
/// ```
use bake::{PAD, Px, draw_fast, draw_from, frame_basis, models::*, place};
/// What:
///     `glam` is a small and fast linear algebra crate for 2D and 3D vectors.
///     `Vec2`,
///     `Vec3` and `Vec4` are tuples of two,
///     three and four 32-bit floats (`f32`),
///     and `vec2` and `vec3` build them.
///     Their siblings are the 64-bit `DVec*` and the integer `IVec*` types.
/// Why:
///     Rays and picture sides are 3D vectors,
///     a pixel colour with its coverage is a `Vec4`,
///     and a place in a picture is a `Vec2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vector2, Vector3, Vector4, vec2, vec3 } from 'three';
/// ```
use glam::{Vec2, Vec3, Vec4, vec2, vec3};
/// What:
///     `std::collections::HashMap` is Rust's standard hash table from keys to values,
///     like a JS `Map`.
///     Its sibling `BTreeMap` keeps its keys sorted.
/// Why:
///     `pics` keeps each drawn picture by its two grid numbers,
///     so the threads that need one get the same drawn picture again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<[number, number], Pic>()
/// ```
use std::collections::HashMap;

thread_local! {
    /// What:
    ///     How often a picture was read.
    ///     `thread_local!` declares a variable of which every thread has its own copy,
    ///     and `READS` is a `Cell<u64>` that starts at 0,
    ///     an unsigned 64-bit number that can be changed through a shared reference on one thread.
    /// Why:
    ///     Each look runs on its own thread,
    ///     and the count of picture reads of a look is summed into the printed "reads for each pixel" figure;
    ///     one counter per thread needs no lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // a module-level `let reads = 0` per worker
    /// ```
    static READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// What:
///     `Pic` is one drawn picture of a model with what the readers need beside its pixels:
///     the side it was drawn from,
///     where each pixel's colour,
///     depth and surface direction lie,
///     its size in pixels and the depth range of the shape it shows.
/// Why:
///     `guess` and `meet` read depth and colour at places that are not whole pixels,
///     and need the picture's field of view and depth limits to walk a ray into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pic = { f: Vec3; u: Vec3; v: Vec3; side: number; px: Px[]; deep: number[]; slab: [number, number] };
/// ```
struct Pic {
    /// Direction from the model towards the viewer of this picture.
    f: Vec3,
    /// Direction of the picture's right edge in the model's coordinates.
    u: Vec3,
    /// Direction of the picture's top edge in the model's coordinates.
    v: Vec3,
    /// Side length of the picture in pixels.
    side: usize,
    /// One pixel of the picture in row order:
    /// colour,
    /// coverage,
    /// surface direction,
    /// depth and glow.
    px: Vec<Px>,
    /// The depth alone at half the picture's width and height,
    /// in the same order,
    /// as `bake::depth` returns it.
    deep: Vec<f32>,
    /// Between which depths all of it lies.
    slab: (f32, f32),
}
/// What:
///     `impl Pic` holds the methods that read one picture:
///     `bil` blends four neighbouring pixels,
///     `depth`,
///     `colour` and `face` read the stored values at a place in the picture,
///     and `uv` turns a point of the model into that place.
/// Why:
///     Both ways of meeting the shape ask a picture for its values at places between whole pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Pic { bil(...); depth(uv: Vec2): number; colour(uv: Vec2): Vec4; face(uv: Vec2): Vec2; uv(x: Vec3): Vec2; }
/// ```
impl Pic {
    /// What:
    ///     `bil` reads a value at the picture position `uv` in 0..1 from a square picture `w` pixels wide
    ///     by blending the four nearest whole pixels:
    ///     `at` reads the value of one pixel and `mix` blends two values by a share from 0 to 1.
    ///     It is generic over the value type `T`,
    ///     which is a number or a vector,
    ///     and clamps the position just inside the edges.
    /// Why:
    ///     Depth,
    ///     colour and surface direction are all read between pixels,
    ///     and one blend serves all three and both picture sizes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function bil<T>(uv: Vec2, w: number, at: (c: number) => T, mix: (a: T, b: T, t: number) => T): T {
    ///   const p = uv * w - 0.5;
    ///   const [x, y] = [Math.floor(p.x), Math.floor(p.y)];
    ///   const [fx, fy] = [p.x - x, p.y - y];
    ///   return mix(mix(at(c), at(c + 1), fx), mix(at(c + w), at(c + w + 1), fx), fy);
    /// }
    /// ```
    fn bil<T: Copy>(uv: Vec2, w: usize, at: impl Fn(usize) -> T, mix: impl Fn(T, T, f32) -> T) -> T {
        let p = (uv.clamp(Vec2::splat(0.008), Vec2::splat(0.992)) * w as f32 - 0.5).max(Vec2::ZERO);
        let (x, y) = ((p.x as usize).min(w - 2), (p.y as usize).min(w - 2));
        let (fx, fy) = (p.x - x as f32, p.y - y as f32);
        let c = y * w + x;
        return mix(mix(at(c), at(c + 1), fx), mix(at(c + w), at(c + w + 1), fx), fy)
    }
    /// What:
    ///     `depth` gives the stored depth of the shape at picture position `uv`,
    ///     blended between the four nearest values of the half-size depth grid `deep`,
    ///     and adds one to this thread's count of picture reads.
    /// Why:
    ///     Both ways of meeting the shape compare the depth a picture says with the ray's own depth.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// depth(uv: Vec2): number {
    ///   reads++;
    ///   return bil(uv, this.side / 2, c => this.deep[c], (a, b, t) => a + (b - a) * t);
    /// }
    /// ```
    fn depth(&self, uv: Vec2) -> f32 {
        READS.with(|r| r.set(r.get() + 1));
        return Self::bil(uv, self.side / 2, |c| return self.deep[c], |a, b, t| return a + (b - a) * t)
    }
    /// What:
    ///     `colour` gives the colour and coverage of the picture at position `uv` as a `Vec4` (red,
    ///     green,
    ///     blue and coverage),
    ///     blended between the four nearest pixels,
    ///     and adds one to this thread's count of picture reads.
    /// Why:
    ///     `put` blends the three nearest pictures by weight and coverage to get the colour of a look.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// colour(uv: Vec2): Vec4 {
    ///   reads++;
    ///   return bil(uv, this.side, c => this.px[c].rgba(), (a, b, t) => a + (b - a) * t);
    /// }
    /// ```
    fn colour(&self, uv: Vec2) -> Vec4 {
        READS.with(|r| r.set(r.get() + 1));
        return Self::bil(uv, self.side, |c| return self.px[c].col.extend(self.px[c].a), |a, b, t| return a + (b - a) * t)
    }
    /// What:
    ///     `face` gives the stored surface direction of the shape at picture position `uv` as a `Vec2`,
    ///     blended between the four nearest pixels' `n` values.
    /// Why:
    ///     `meet` compares a sudden change of depth with the slope a real surface would have there,
    ///     as the stored surface direction says.
    ///     to tell a wall from a thin spike.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// face(uv: Vec2): Vec2 {
    ///   return bil(uv, this.side, c => this.px[c].n, (a, b, t) => a + (b - a) * t);
    /// }
    /// ```
    fn face(&self, uv: Vec2) -> Vec2 {
        return Self::bil(uv, self.side, |c| return self.px[c].n, |a, b, t| return a + (b - a) * t)
    }
    /// What:
    ///     `uv` projects the model-space point `x` into picture coordinates from 0 to 1:
    ///     how far `x` lies along the picture's right `u` and down from its top `v`,
    ///     scaled so that a ball of radius `PAD` fills the picture.
    /// Why:
    ///     All reads of depth,
    ///     colour and surface direction take 0..1 picture positions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// uv(x: Vec3): Vec2 {
    ///   return vec2(dot(x, this.u), -dot(x, this.v)) / PAD * 0.5 + 0.5;
    /// }
    /// ```
    fn uv(&self, x: Vec3) -> Vec2 {
        return vec2(x.dot(self.u), -x.dot(self.v)) / PAD * 0.5 + 0.5
    }
}

/// What:
///     As in the sheets:
///     guess the middle plane,
///     read its depth,
///     step there,
///     twice more.
///     `guess` meets the flat plane of the picture `l` from the ray at `ro` in direction `rd`,
///     reads the picture's depth at that place and moves the ray to it three times,
///     taking the whole first correction and then three quarters of each later one.
///     It returns where on the ray it settled,
///     a state of 1.0 meaning a hit,
///     and the place in the picture.
/// Why:
///     This is the simpler way the game's picture sheets read a side,
///     and `put` compares it with the slower `meet`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guess(l: Pic, ro: Vec3, rd: Vec3): [number, number, Vec2] {
///   let t = -dot(ro, l.f) / dot(rd, l.f);
///   let uv = l.uv(ro + rd * t);
///   for (let k = 0; k < 3; k++) {
///     const to = (l.depth(uv) - dot(ro, l.f)) / dot(rd, l.f);
///     t += (to - t) * (k === 0 ? 1 : 0.75);
///     uv = l.uv(ro + rd * t);
///   }
///   return [t, 1, uv];
/// }
/// ```
fn guess(l: &Pic, ro: Vec3, rd: Vec3) -> (f32, f32, Vec2) {
    let (rf, off) = (rd.dot(l.f), ro.dot(l.f));
    let mut t = -off / rf;
    let mut uv = l.uv(ro + rd * t);
    for k in 0..3 {
        let to = (l.depth(uv) - off) / rf;
        t += (to - t) * if k == 0 { 1.0 } else { 0.75 };
        uv = l.uv(ro + rd * t);
    }
    return (t, 1.0, uv)
}
/// The walk of a ray through one picture,
/// in a file of its own.
mod meet;
/// Import the second way of reading a picture.
///
/// What:
///     `meet` walks along a picture to the place where the ray crosses the shape,
///     and `var` reads one of its numbers from the environment.
/// Why:
///     `put` calls it beside `guess`,
///     so both ways are drawn and compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { meet } from './meet';
/// ```
use meet::{meet, var};

/// What:
///     `put` blends the pictures in `at` at one ray from `ro` in direction `rd` into one colour with coverage,
///     using `how` to read each picture:
///     0 calls `guess` and 1 calls `meet`.
///     Each picture comes with its weight.
///     A picture that finds nothing or lands outside 0..1 in its picture is skipped,
///     a state below -1 removes its weight from the known share,
///     and a state below 0 keeps only a small share `var("K", 0.003)` of it.
///     It returns a `Vec4` whose alpha is the smoothed share of weight found.
///     With `how` 1 and too little known weight it falls back to `guess`.
/// Why:
///     This is how the game mixes the three nearest pictures of a side,
///     and comparing its result with a carefully drawn picture says how good each way is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function put(at: [Pic, number][], ro: Vec3, rd: Vec3, how: number): Vec4 {
///   let col = Vec3.zero(), a = 0, known = 1;
///   for (const [l, w0] of at) { /* read with guess or meet, skip or weight, add colour */ }
///   if (how === 1 && known < 0.05 && a < 0.5 * known) return put(at, ro, rd, 0);
///   const t = clamp((clamp(a / max(known, 0.003), 0, 1) - 0.02) / 0.96, 0, 1);
///   return vec4(col.div(a).mul(smoothstep(t)), smoothstep(t));
/// }
/// ```
fn put(at: &[(&Pic, f32)], ro: Vec3, rd: Vec3, how: usize) -> Vec4 {
    let (mut col, mut a, mut known) = (Vec3::ZERO, 0.0, 1.0f32);
    for &(l, mut w) in at {
        let (_, state, uv) = if how == 0 { guess(l, ro, rd) } else { meet(l, ro, rd) };
        if state == 0.0 || uv.cmplt(Vec2::ZERO).any() || uv.cmpgt(Vec2::ONE).any() {
            continue;
        }
        if state < -1.0 {
            known -= w;
            continue;
        }
        if state < 0.0 {
            let k = var("K", 0.003);
            known -= w * (1.0 - k);
            w *= k;
        }
        let c = l.colour(uv);
        col += c.truncate() * w * c.w;
        a += w * c.w;
    }
    if how == 1 && known < 0.05 && a < 0.5 * known {
        return put(at, ro, rd, 0);
    }
    if a < 0.001 {
        return Vec4::ZERO;
    }
    let al = (a / known.max(var("M", 0.003))).min(1.0);
    let t = ((al - 0.02) / 0.96).clamp(0.0, 1.0);
    return (col / a * (t * t * (3.0 - 2.0 * t))).extend(t * t * (3.0 - 2.0 * t))
}

/// What:
///     `main` is where the program starts.
///     It reads the picture side length in pixels,
///     the folder to write pictures into and the model names from the arguments.
///     For each model it picks eight places between the drawn pictures,
///     draws the three nearest pictures of each place with `draw_fast` on four threads,
///     searches for the direction of the shape that each place stands for,
///     draws that direction's truth picture with `draw_from`,
///     and compares both ways of `put` against it:
///     how far off each way is on average,
///     which share of pixels is clearly wrong and how many picture reads each pixel cost.
///     It writes one PNG picture with truth,
///     guess and meet side by side for each place,
///     and prints the totals over all models.
/// Why:
///     A side between drawn pictures is shown by the game through its three nearest pictures,
///     and this program measures both ways of reading them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const side = Number(process.argv[2]);
///   const dir = process.argv[3];
///   const names = process.argv.slice(4);
///   for (const name of names) {
///     const looks = pickEightPlaces(model);
///     const pics = drawNeededPictures(model, looks, side);
///     const rows = looks.map(g => compareTruthGuessMeet(model, pics, g, 384));
///     printStats(name, rows);
///     writePng(`${dir}/${name}.png`, rows);
///   }
/// }
/// ```
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let side: usize = args.next().expect("a side length in pixels").parse()?;
    let dir = args.next().expect("a folder to write the pictures into");
    let names: Vec<String> = args.collect();
    let finer = ["mine", "crystal"];
    let mut sum = [[0.0f64; 2]; 2];
    let mut n = 0.0;
    for name in &names {
        let all = all();
        let m = all.iter().find(|m| return m.name == name).unwrap();
        let views = match m.views {
            Views::Above { n: grid } if finer.contains(&m.name) => Views::Above { n: grid * 2 - 1 },
            v => v,
        };
        let model = Model { views, ..*m };
        let (cols, rows) = match views {
            Views::Chase { cols, rows } | Views::Half { cols, rows } => (cols, rows),
            Views::Above { n: sides } => (sides, sides),
        };
        /// What:
        ///     `SHOTS` is the number of look directions tried for each model,
        ///     eight.
        /// Why:
        ///     Eight places spread between the drawn pictures are enough to see how each way of reading them does,
        ///     and make a picture eight rows tall.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const SHOTS = 8;
        /// ```
        const SHOTS: usize = 8;
        // Somewhere between the pictures, on the side the game shows: some in the middle of three, some close to one.
        let looks: Vec<Vec2> = (0..SHOTS)
            .map(|k| {
                let g = vec2([0.31, 0.12, 0.55, 0.73, 0.42, 0.65, 0.25, 0.5][k], [0.36, 0.22, 0.31, 0.27, 0.30, 0.42, 0.45, 0.2][k]) * vec2(cols as f32 - 1.0, rows as f32 - 1.0);
                return g.floor() + [vec2(0.35, 0.30), vec2(0.5, 0.2), vec2(0.7, 0.6), vec2(0.25, 0.65), vec2(0.12, 0.10), vec2(0.90, 0.95), vec2(0.45, 0.04), vec2(0.15, 0.80)][k]
            })
            .collect();
        // `MANY=1`: other sides, spread evenly.
        let spread: Vec<Vec2> = if var("MANY", 0.0) > 0.0 {
            (0..SHOTS).map(|k| return (k as f32 + var("MANY", 0.0) * 8.0) * vec2(0.754_877_7, 0.569_840_3)).map(|p| return (p - p.floor()) * vec2(cols as f32 - 1.01, (rows as f32 - 1.01) * 0.7) + vec2(0.0, rows as f32 * 0.1)).collect()
        } else {
            looks
        };
        let last = vec2(cols as f32 - 1.0, rows as f32 - 1.0);
        let corners = |g: Vec2| {
            let b = g.floor().min(last - 1.0);
            let t = g - b;
            let l = if t.x + t.y < 1.0 { [(b, 1.0 - t.x - t.y), (b + Vec2::X, t.x), (b + Vec2::Y, t.y)] } else { [(b + 1.0, t.x + t.y - 1.0), (b + Vec2::X, 1.0 - t.y), (b + Vec2::Y, 1.0 - t.x)] };
            let weights: f32 = l.iter().map(|(_, weight)| return weight * weight).sum();
            return l.map(|(p, w)| return ((p.x as u32, p.y as u32), w * w / weights))
        };
        let mut need: Vec<(u32, u32)> = spread.iter().flat_map(|&g| return corners(g).map(|c| return c.0)).collect();
        need.sort();
        need.dedup();
        let jobs = std::sync::Mutex::new(need);
        let pics = std::sync::Mutex::new(HashMap::new());
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    loop {
                        let Some((i, j)) = jobs.lock().expect("the corners to draw are only held to take one").pop() else { break };
                        let (f, u, v) = frame_basis(model.views, i, j);
                        let px = draw_fast(&model, i, j, side);
                        let deep = bake::depth(&px, side);
                        let slab = px.iter().filter(|p| return p.a > 0.0).fold((1.0f32, -1.0f32), |(a, b), p| return (a.min(p.depth), b.max(p.depth)));
                        pics.lock().expect("the drawn pictures are only held to add one").insert((i, j), Pic { f, u, v, side, px, deep, slab });
                    }
                });
            }
        });
        let all_pics = pics.into_inner().expect("no thread panics while drawing the pictures");
        let size = 384;
        let rows_out: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = spread
                .iter()
                .map(|&g| {
                    let (drawn, posed, corners_of) = (&all_pics, &model, &corners);
                    return s.spawn(move || {
                        // The direction whose place is g: from its nearest whole one on, by small steps.
                        let mut f = frame_basis(posed.views, g.x.round() as u32, g.y.round() as u32).0;
                        for _ in 0..200 {
                            let off = |turned: Vec3| return (place(posed.views, turned) * last - g).length();
                            let h = 0.02 * off(f).min(1.0);
                            for d in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
                                let q = (f + d * h).normalize();
                                if off(q) < off(f) {
                                    f = q;
                                }
                            }
                        }
                        let v = (Vec3::Y - f * f.y).normalize();
                        let u = v.cross(f);
                        let truth = draw_from(posed, (f, u, v), size, 2);
                        let at: Vec<(&Pic, f32)> = corners_of(g).iter().filter(|c| return c.1 > 0.02).map(|(c, w)| return (&drawn[c], *w)).collect();
                        let mut img = vec![truth.iter().map(|p| return (p.col * p.a).extend(p.a)).collect::<Vec<Vec4>>()];
                        for how in 0..2 {
                            img.push(
                                (0..size * size)
                                    .map(|c| {
                                        let (sx, sy) = (((c % size) as f32 + 0.5) / size as f32 * 2.0 - 1.0, 1.0 - ((c / size) as f32 + 0.5) / size as f32 * 2.0);
                                        return put(&at, (u * sx + v * sy) * PAD + f * 5.0, -f, how)
                                    })
                                    .collect(),
                            );
                        }
                        // Not the first way, only the second.
                        READS.with(|r| r.set(0));
                        let hits = (0..size * size).filter(|c| {
                            let (sx, sy) = (((c % size) as f32 + 0.5) / size as f32 * 2.0 - 1.0, 1.0 - ((c / size) as f32 + 0.5) / size as f32 * 2.0);
                            return put(&at, (u * sx + v * sy) * PAD + f * 5.0, -f, 1).w > 0.0
                        }).count();
                        img.push(vec![Vec4::splat(READS.with(|r| return r.get()) as f32 / (size * size) as f32), Vec4::splat(hits as f32)]);
                        return img
                    })
                })
                .collect();
            return handles.into_iter().map(|j| return j.join().expect("no thread panics while comparing the pictures")).collect()
        });
        print!("{name:16}");
        for how in 0..2 {
            let (mut off, mut far, mut seen) = (0.0f64, 0.0f64, 0.0f64);
            for r in &rows_out {
                for (a, b) in r[0].iter().zip(&r[how + 1]) {
                    if a.w > 0.0 || b.w > 0.0 {
                        let d = (*a - *b).abs().max_element() as f64;
                        off += d * d;
                        far += (d > 0.2) as u32 as f64;
                        seen += 1.0;
                    }
                }
            }
            print!("  {}: off {:.4}, clearly wrong {:5.2}%", ["guess", "meet"][how], (off / seen).sqrt(), far / seen * 100.0);
            sum[how][0] += (off / seen).sqrt();
            sum[how][1] += far / seen * 100.0;
        }
        n += 1.0;
        println!("  {:.1} reads for each pixel of its square", rows_out.iter().map(|r| return r[3][0].x).sum::<f32>() / rows_out.len() as f32);
        let (w, h) = (size * 3, size * SHOTS);
        let mut out = vec![0u8; w * h * 4];
        for (r, row) in rows_out.iter().enumerate() {
            for (k, img) in row.iter().take(3).enumerate() {
                for (c, p) in img.iter().enumerate() {
                    let o = ((r * size + c / size) * w + k * size + c % size) * 4;
                    let q = p.truncate() + vec3(0.16, 0.22, 0.30) * (1.0 - p.w);
                    out[o..o + 4].copy_from_slice(&[(q.x * 255.0) as u8, (q.y * 255.0) as u8, (q.z * 255.0) as u8, 255]);
                }
            }
        }
        let writer = std::io::BufWriter::new(std::fs::File::create(format!("{dir}/{name}.png"))?);
        let mut e = png::Encoder::new(writer, w as u32, h as u32);
        e.set_color(png::ColorType::Rgba);
        e.write_header()?.write_image_data(&out)?;
    }
    println!("all              guess: {:.4}, {:.2}%   meet: {:.4}, {:.2}%", sum[0][0] / n, sum[0][1] / n, sum[1][0] / n, sum[1][1] / n);
    return Ok(())
}
