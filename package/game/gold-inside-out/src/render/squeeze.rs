//! Pictures packed the way graphics cards read them,
//! at a quarter of the size:
//! BC7,
//! in two of its modes.
//! In mode 6,
//! four by four pixels share one line through colour and opacity,
//! and each of them says in four bits how far along that line it lies.
//! In mode 5,
//! for outlines,
//! colour and opacity have a line each,
//! with two bits a pixel.
//!
//! What:
//!     The BC7 block compressor for the desktop build:
//!     it packs four by four blocks of pixels into sixteen bytes,
//!     and also has the block walker `blocks` and the one-channel packer `parts` that the ASTC packer shares.
//! Why:
//!     Graphics cards read BC7 pictures directly,
//!     and the desktop build packs its sheets that way at every start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function squeeze(px: Uint8Array, w: number): Uint8Array;
//! // export function blocks(px, w, block): Uint8Array;
//! // export function parts(px, w, which): Uint8Array;
//! ```
/// Import three- and four-number vectors.
/// What:
///     `Vec4` is Bevy's vector of four 32-bit floats,
///     the sibling of `Vec3` and `Vec2`,
///     and `Vec3` is the three-number one.
///     Here a `Vec4` is the red,
///     green,
///     blue and opacity of a pixel;
///     a `Vec3` is colour alone.
/// Why:
///     The compressor works on pixels as `Vec4` values and on their colour as `Vec3`,
///     so the line fitting and error measurement use vectors throughout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vec3, Vec4 } from '@bevy';
/// ```
use bevy::math::{Vec3, Vec4};

/// What:
///     `const STEPS` lists how far along the colour line each of the 16 BC7 steps lies in 64ths.
/// Why:
///     `steps` measures each pixel's error against these positions,
///     and `block` passes the same positions back to `ends`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEPS = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];
/// ```
/// How far along the line each of the sixteen steps lies,
/// in 64ths.
const STEPS: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

/// What:
///     `const FEW` lists how far along each of the four steps of mode 5 lies in 64ths.
/// Why:
///     In mode 5 colour and opacity each have two bits per pixel,
///     and these are the positions those four values stand for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEW = [0, 21, 43, 64];
/// ```
const FEW: [u32; 4] = [0, 21, 43, 64];

/// What:
///     `pub fn squeeze` packs a square picture of four bytes a pixel into BC7 blocks,
///     four by four pixels per block,
///     so four bytes in give one byte out.
///     `w` is the picture's side in pixels and must be a multiple of four.
/// Why:
///     The desktop build packs the game's sheets with it at every start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function squeeze(px: Uint8Array, w: number): Uint8Array {
///   return blocks(px, w, block);
/// }
/// ```
/// Pack a square picture of four bytes a pixel.
/// Its side is a multiple of four.
pub fn squeeze(px: &[u8], w: usize) -> Vec<u8> {
    return blocks(px, w, block)
}

/// What:
///     `pub fn blocks` walks a picture four by four pixels at a time and calls the given packing function on each block,
///     collecting the sixteen bytes each one returns.
///     `block` is a closure or function that takes the 16 pixels and returns the 16 packed bytes.
/// Why:
///     Both the BC7 packer and the ASTC packer walk the picture the same way,
///     so they share this loop and differ only in their own `block` function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blocks(px: Uint8Array, w: number, block: (four: number[][]) => number[]): Uint8Array { ... }
/// ```
/// Go through a picture four by four pixels at a time.
pub fn blocks(px: &[u8], w: usize, block: impl Fn(&[[u8; 4]; 16]) -> [u8; 16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(px.len() / 4);
    let mut four = [[0u8; 4]; 16];
    for y in (0..px.len() / 4 / w).step_by(4) {
        for x in (0..w).step_by(4) {
            for (j, row) in four.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let at = ((y + j) * w + x) * 4;
                for (p, q) in row.iter_mut().zip(px[at..at + 16].as_chunks::<4>().0.iter()) {
                    p.copy_from_slice(q);
                }
            }
            out.extend_from_slice(&block(&four));
        }
    }
    return out
}

/// What:
///     `pub fn parts` packs only some of the four bytes of each pixel,
///     each on its own:
///     `which` names the byte positions to take,
///     and each becomes eight bytes per four by four block (a BC4 block for one part or a BC5 pair).
/// Why:
///     The land's slope pictures store their two channels with less precision than colour,
///     and `parts` packs just those channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parts(px: Uint8Array, w: number, which: number[]): Uint8Array { ... }
/// ```
/// Pack some of the four bytes,
/// each on its own:
/// eight bytes for four by four pixels,
/// two ends and in three bits how far between them each pixel lies.
/// One of them is BC4,
/// two are BC5.
/// Good for slopes.
pub fn parts(px: &[u8], w: usize, which: &[usize]) -> Vec<u8> {
    let mut out = Vec::with_capacity(px.len() / 8 * which.len());
    for y in (0..px.len() / 4 / w).step_by(4) {
        for x in (0..w).step_by(4) {
            for &k in which {
                let v: [u8; 16] = std::array::from_fn(|i| return px[((y + i / 4) * w + x + i % 4) * 4 + k]);
                out.extend(slope(v));
            }
        }
    }
    return out
}
/// What:
///     `fn slope(v: [u8; 16]) -> [u8; 8]` packs the 16 one-byte values of a block into the eight bytes of a BC4 block:
///     the highest value,
///     the lowest value,
///     and three bits per pixel saying where it lies between them.
/// Why:
///     `parts` calls it for each channel of a slope picture,
///     where the highest and lowest value of the block are enough to describe it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slope(v: number[]): number[] {
///   // write max, min and 16 three-bit steps little-endian
/// }
/// ```
fn slope(v: [u8; 16]) -> [u8; 8] {
    let (hi, lo) = (*v.iter().max().unwrap(), *v.iter().min().unwrap());
    let mut bits = hi as u64 | (lo as u64) << 8;
    if hi > lo {
        for (i, byte) in v.into_iter().enumerate() {
            // Steps from the higher end: 0, then 2 to 7, then 1.
            let step = ((hi - byte) as u32 * 14 + (hi - lo) as u32) / (2 * (hi - lo) as u32);
            let code = match step {
                0 => 0,
                7 => 1,
                s => s as u64 + 1,
            };
            bits |= code << (16 + i * 3);
        }
    }
    return bits.to_le_bytes()
}

/// What:
///     `pub fn seen_only(p: &mut [Vec4; 16]) -> Option<[f32; 16]>` gives the pixels of a block that are fully transparent the average colour of those that show,
///     and returns how much each pixel should count in the line fit.
///     It returns `None` when no pixel of the block shows at all.
/// Why:
///     Fully transparent pixels have no colour of their own,
///     so letting them take the colour of the rest keeps them from bending the fitted line,
///     and the weights give invisible pixels little say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seenOnly(p: Vec4[]): number[] | null {
///   if (sum of opacity <= 0) return null;
///   // replace invisible pixels with the mean colour, return weights
/// }
/// ```
/// What nobody sees takes the colour of the rest,
/// so that it does not bend the line.
/// Gives how much each pixel counts,
/// or nothing if none of them can be seen.
pub fn seen_only(p: &mut [Vec4; 16]) -> Option<[f32; 16]> {
    let seen: f32 = p.iter().map(|q| return q.w).sum();
    if seen <= 0.0 {
        return None;
    }
    let mean = p.iter().map(|q| return *q * q.w).sum::<Vec4>() / seen;
    let mut weight = [1.0f32; 16];
    for (q, w) in p.iter_mut().zip(&mut weight) {
        if q.w == 0.0 {
            *q = mean.truncate().extend(0.0);
        }
        *w = 0.15 + 0.85 * q.w / 255.0;
    }
    return Some(weight)
}
/// What:
///     `pub fn line(p: &[Vec4; 16], weight: &[f32; 16]) -> (Vec4, Vec4)` finds the two ends of the line through the block's pixels along which they differ most,
///     weighted by `weight`:
///     it builds the scatter matrix of the pixels around their weighted middle and follows its strongest direction with five power steps.
/// Why:
///     Both packers start their fit with this line,
///     and `ends` then adjusts its two ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function line(p: Vec4[], weight: number[]): [Vec4, Vec4] { ... }
/// ```
/// The two ends of the line along which the pixels differ most.
pub fn line(p: &[Vec4; 16], weight: &[f32; 16]) -> (Vec4, Vec4) {
    let mid = p.iter().zip(weight).map(|(q, w)| return *q * *w).sum::<Vec4>() / weight.iter().sum::<f32>();
    let mut m = [Vec4::ZERO; 4];
    for (q, w) in p.iter().zip(weight) {
        let d = *q - mid;
        for (k, row) in m.iter_mut().enumerate() {
            *row += d * d[k] * *w;
        }
    }
    let mut way = m.iter().copied().max_by(|a, b| return a.length_squared().total_cmp(&b.length_squared())).unwrap().normalize_or(Vec4::X);
    for _ in 0..5 {
        way = (m[0] * way.x + m[1] * way.y + m[2] * way.z + m[3] * way.w).normalize_or(way);
    }
    let (lo, hi) = p.iter().zip(weight).filter(|(_, w)| return **w > 0.03).map(|(q, _)| return (*q - mid).dot(way)).fold((0.0f32, 0.0f32), |(a, b), t| return (a.min(t), b.max(t)));
    return (mid + way * lo, mid + way * hi)
}
/// What:
///     `pub fn ends(p, weight, part)` fits the best two ends of the line when each pixel's step `part(i)` along it is already known:
///     it solves the two linear least-squares equations for the start and the end.
///     It returns `None` when the system is too close to singular to solve.
/// Why:
///     `block` calls it after assigning steps to a line,
///     so the ends move to the positions that best fit those steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ends(p: Vec4[], weight: number[], part: (i: number) => number): [Vec4, Vec4] | null { ... }
/// ```
/// With the step of each pixel known,
/// the best ends follow from them.
pub fn ends(p: &[Vec4; 16], weight: &[f32; 16], part: impl Fn(usize) -> f32) -> Option<(Vec4, Vec4)> {
    let (mut aa, mut ab, mut bb, mut pa, mut pb) = (0.0f32, 0.0f32, 0.0f32, Vec4::ZERO, Vec4::ZERO);
    for i in 0..16 {
        let (t, w) = (part(i), weight[i]);
        let s = 1.0 - t;
        (aa, ab, bb) = (aa + s * s * w, ab + s * t * w, bb + t * t * w);
        (pa, pb) = (pa + p[i] * s * w, pb + p[i] * t * w);
    }
    let det = aa * bb - ab * ab;
    return (det >= 1e-4).then(|| return ((pa * bb - pb * ab) / det, (pb * aa - pa * ab) / det))
}
/// What:
///     `pub fn shows(was: Vec4, q: Vec4) -> f32` measures how far the pixel `q` is from the pixel `was` it should have become,
///     counting colour by how much it shows and opacity on its own.
/// Why:
///     The packers compare the single-line mode and the outline mode by this error,
///     and keep whichever fits the block better.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shows(was: Vec4, q: Vec4): number {
///   const d = (q.rgb * q.a - was.rgb * was.a) / 255;
///   return d.lengthSquared() + (q.a - was.a) ** 2;
/// }
/// ```
/// How far a pixel is from what it was,
/// as far as it shows.
pub fn shows(was: Vec4, q: Vec4) -> f32 {
    let d = (q.truncate() * q.w - was.truncate() * was.w) / 255.0;
    return d.length_squared() + (q.w - was.w).powi(2)
}

/// What:
///     `struct End` is one end of a BC7 colour line as it is stored:
///     seven bits for each of its four parts and one shared higher bit.
///     The four parts are red,
///     green,
///     blue and opacity.
/// Why:
///     A BC7 end has 31 bits in all,
///     which this split into four 7-bit parts plus `more` lets `write` place in the block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type End = { part: [number, number, number, number]; more: number };
/// ```
/// One end of the line as it is stored:
/// seven bits for each part and one more that they share.
#[derive(Clone, Copy)]
struct End {
    /// The low seven bits of the four parts of the end:
    /// red,
    /// green,
    /// blue and opacity.
    part: [u8; 4],
    /// The shared eighth bit.
    more: u8,
}
/// What:
///     `impl End` rounds a colour to the nearest storable end and turns one back into its four values and its stored bits.
/// Why:
///     `block` rounds both ends before fitting the steps,
///     and `write` writes them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class End {
///   static near(v: Vec4): End;
///   bytes(): number[];
///   value(): Vec4;
/// }
/// ```
impl End {
    /// What:
    ///     `fn near(v: Vec4) -> Self` rounds a colour to the nearest `End` that the format can store,
    ///     trying both values of the shared bit and keeping the closer one.
    ///     `v` is clamped to 0 to 255 first.
    /// Why:
    ///     Fitted ends may have fractions or sit between storable values,
    ///     and the block must store a real end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static near(v: Vec4): End { ... }
    /// ```
    /// The nearest one there is.
    fn near(v: Vec4) -> Self {
        let clamped = v.clamp(Vec4::ZERO, Vec4::splat(255.0));
        let one = |more: u8| {
            let q = ((clamped - more as f32) * 0.5 + 0.5).floor().clamp(Vec4::ZERO, Vec4::splat(127.0));
            let e = End { part: q.to_array().map(|part| return part as u8), more };
            return (e, e.value().distance_squared(clamped))
        };
        let (a, b) = (one(0), one(1));
        if a.1 <= b.1 { return a.0 } else { return b.0 }
    }
    /// What:
    ///     `fn bytes(self) -> [u32; 4]` gives the four parts of the end as their eight stored bits:
    ///     each seven-bit part shifted up by one and the shared bit placed at the bottom.
    /// Why:
    ///     `value` and `write` read the end in this stored form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytes(): number[] {
    ///   return this.part.map(v => (v << 1) | this.more);
    /// }
    /// ```
    fn bytes(self) -> [u32; 4] {
        return self.part.map(|v| return (v as u32) << 1 | self.more as u32)
    }
    /// What:
    ///     `fn value(self) -> Vec4` turns the stored bits of the end back into its four numbers from 0 to 255.
    /// Why:
    ///     `near` uses it to measure how far a candidate end is from the colour it must store,
    ///     and `steps` needs the real colour of the end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value(): Vec4 {
    ///   return Vec4.fromArray(this.bytes());
    /// }
    /// ```
    fn value(self) -> Vec4 {
        return Vec4::from_array(self.bytes().map(|v| return v as f32))
    }
}

/// What:
///     `fn steps(p, weight, a, b)` assigns each pixel of a block the step along the line from `a` to `b` that is nearest to it,
///     and returns those steps plus the weighted total error against the step positions.
/// Why:
///     `block` calls it to measure a fitted line and to pick the best of its refits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function steps(p: Vec4[], weight: number[], a: End, b: End): [number[], number] { ... }
/// ```
/// Which step each pixel takes between two ends,
/// and how far off they are together.
fn steps(p: &[Vec4; 16], weight: &[f32; 16], a: End, b: End) -> ([u8; 16], f32) {
    let (from, line) = (a.value(), b.value() - a.value());
    let scale = 15.0 / line.length_squared().max(1e-6);
    let (mut at, mut off) = ([0u8; 16], 0.0);
    for i in 0..16 {
        let k = ((p[i] - from).dot(line) * scale + 0.5).clamp(0.0, 15.0) as u8;
        at[i] = k;
        off += (from + line * (STEPS[k as usize] as f32 / 64.0)).distance_squared(p[i]) * weight[i];
    }
    return (at, off)
}

/// What:
///     `fn block(four: &[[u8; 4]; 16]) -> [u8; 16]` packs one block of 16 pixels into 16 BC7 bytes.
///     A block of one colour becomes two equal ends with no steps,
///     an all-invisible block becomes the average colour,
///     a block with small error or full opacity uses mode 6,
///     and a see-through block with more than 200 error also tries mode 5 with separate colour and opacity lines and keeps the better one.
/// Why:
///     `squeeze` calls it for every four by four block of the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function block(four: [number, number, number, number][]): number[] { ... }
/// ```
fn block(four: &[[u8; 4]; 16]) -> [u8; 16] {
    let mut p = four.map(|q| return Vec4::from_array(q.map(|v| return v as f32)));
    if four.iter().all(|q| return q == &four[0]) {
        let e = End::near(p[0]);
        return write(e, e, [0; 16]);
    }
    let Some(weight) = seen_only(&mut p) else {
        let e = End::near(p.iter().sum::<Vec4>() / 16.0);
        return write(e, e, [0; 16]);
    };
    let (line_a, line_b) = line(&p, &weight);
    let (mut a, mut b) = (End::near(line_a), End::near(line_b));
    let (mut at, mut off) = steps(&p, &weight, a, b);
    for _ in 0..2 {
        let Some((end_a, end_b)) = ends(&p, &weight, |i| return STEPS[at[i] as usize] as f32 / 64.0) else { break };
        let (refit_a, refit_b) = (End::near(end_a), End::near(end_b));
        let (t, o) = steps(&p, &weight, refit_a, refit_b);
        if o >= off {
            break;
        }
        (a, b, at, off) = (refit_a, refit_b, t, o);
    }
    if off < 200.0 || four.iter().all(|q| return q[3] == 255) {
        return write(a, b, at);
    }
    // An outline: does it look better with opacity on a line of its own?
    let (from, way) = (a.value(), b.value() - a.value());
    let first: f32 = (0..16).map(|i| return shows(p[i], from + way * (STEPS[at[i] as usize] as f32 / 64.0))).sum();
    let two = Two::fit(&p);
    let second: f32 = (0..16).map(|i| return shows(p[i], two.pixel(i))).sum();
    if second < first { return two.write() } else { return write(a, b, at) }
}

/// What:
///     `struct Two` is the guessed content of a mode 5 block:
///     two colour ends,
///     two opacity ends,
///     and the two-bit step of each pixel along each line.
/// Why:
///     Mode 5 stores colour and opacity on two lines of their own,
///     and `block` fits one of these to a see-through block to compare it with mode 6.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Two = { col: [number[], number[]]; see: [number, number]; at: number[]; lit: number[] };
/// ```
/// Mode 5:
/// a line through colour and one through opacity.
struct Two {
    /// The two colour ends,
    /// each three seven-bit values.
    col: [[u8; 3]; 2],
    /// The two opacity ends,
    /// each from 0 to 255.
    see: [u8; 2],
    /// The colour step of each of the 16 pixels.
    at: [u8; 16],
    /// The opacity step of each of the 16 pixels.
    lit: [u8; 16],
}
/// What:
///     `impl Two` fits mode 5 to a block,
///     turns each pixel's steps back into a colour and opacity,
///     and writes the block's 16 bytes.
/// Why:
///     `block` calls `Two::fit` and then compares `two.pixel` with the mode 6 result before `two.write` is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Two methods: fit(p), colour(k), opacity(k), pixel(i), write()
/// ```
impl Two {
    /// What:
    ///     `fn fit(p: &[Vec4; 16]) -> Self` fits a mode 5 block to 16 pixels:
    ///     it finds the strongest colour direction among the pixels that show,
    ///     takes its two ends,
    ///     takes the lowest and highest opacity,
    ///     and assigns each pixel the nearest two-bit step on each line.
    /// Why:
    ///     `block` needs a complete mode 5 guess to compare its error with the single-line mode.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fit(p: Vec4[]): Two { ... }
    /// ```
    fn fit(p: &[Vec4; 16]) -> Self {
        // Colour counts by how much of it shows.
        let all: f32 = p.iter().map(|q| return q.w).sum();
        let mid = p.iter().map(|q| return q.truncate() * q.w).sum::<Vec3>() / all;
        let mut m = [Vec3::ZERO; 3];
        for q in p {
            let d = q.truncate() - mid;
            for (k, row) in m.iter_mut().enumerate() {
                *row += d * d[k] * q.w;
            }
        }
        let mut way = m.iter().copied().max_by(|a, b| return a.length_squared().total_cmp(&b.length_squared())).unwrap().normalize_or(Vec3::X);
        for _ in 0..5 {
            way = (m[0] * way.x + m[1] * way.y + m[2] * way.z).normalize_or(way);
        }
        let (lo, hi) = p.iter().filter(|q| return q.w > 8.0).map(|q| return (q.truncate() - mid).dot(way)).fold((0.0f32, 0.0f32), |(a, b), t| return (a.min(t), b.max(t)));
        let end = |t: f32| return ((mid + way * t) * (127.0 / 255.0) + 0.5).clamp(Vec3::ZERO, Vec3::splat(127.0)).to_array().map(|v| return v as u8);
        let (a, b) = p.iter().fold((255.0f32, 0.0f32), |(a, b), q| return (a.min(q.w), b.max(q.w)));
        let mut t = Two { col: [end(lo), end(hi)], see: [a as u8, b as u8], at: [0; 16], lit: [0; 16] };
        for (i, q) in p.iter().enumerate() {
            let near = |f: &dyn Fn(u8) -> f32| return (0..4u8).min_by(|left, right| return f(*left).total_cmp(&f(*right))).unwrap();
            t.at[i] = near(&|k| return t.colour(k).distance_squared(q.truncate()));
            t.lit[i] = near(&|k| return (t.opacity(k) - q.w).abs());
        }
        return t
    }
    /// What:
    ///     `fn colour(&self, k: u8) -> Vec3` gives the colour at step `k` from 0 to 3 along the two colour ends,
    ///     widening each seven-bit end back to eight bits first.
    /// Why:
    ///     `fit` picks each pixel's step by distance from these colours,
    ///     and `pixel` rebuilds a pixel's colour with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// colour(k: number): Vec3 { ... }
    /// ```
    fn colour(&self, k: u8) -> Vec3 {
        // Seven bits, the highest of them once more at the end.
        let wide = |c: [u8; 3]| return Vec3::from_array(c.map(|v| return (v << 1 | v >> 6) as f32));
        return wide(self.col[0]).lerp(wide(self.col[1]), FEW[k as usize] as f32 / 64.0)
    }
    /// What:
    ///     `fn opacity(&self, k: u8) -> f32` gives the opacity at step `k` from 0 to 3 between the two opacity ends.
    /// Why:
    ///     `fit` picks each pixel's opacity step by distance from these values,
    ///     and `pixel` rebuilds a pixel's opacity with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// opacity(k: number): number {
    ///   const [a, b] = this.see;
    ///   return a + (b - a) * FEW[k] / 64;
    /// }
    /// ```
    fn opacity(&self, k: u8) -> f32 {
        let [a, b] = self.see.map(|v| return v as f32);
        return a + (b - a) * FEW[k as usize] as f32 / 64.0
    }
    /// What:
    ///     `fn pixel(&self, i: usize) -> Vec4` rebuilds the colour and opacity of pixel `i` from its two steps.
    /// Why:
    ///     `block` measures the error of the mode 5 fit with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pixel(i: number): Vec4 {
    ///   return this.colour(this.at[i]).extend(this.opacity(this.lit[i]));
    /// }
    /// ```
    fn pixel(&self, i: usize) -> Vec4 {
        return self.colour(self.at[i]).extend(self.opacity(self.lit[i]))
    }
    /// What:
    ///     `fn write(mut self) -> [u8; 16]` turns the fitted mode 5 block into its 16 BC7 bytes:
    ///     it swaps the ends of a line when the first pixel lies in its far half,
    ///     since the first pixel has only one bit on each line,
    ///     then writes the mode marker,
    ///     the colour and opacity ends,
    ///     and the two-bit steps.
    /// Why:
    ///     `block` calls it when mode 5 fits the block better than mode 6.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(): number[] { ... }
    /// ```
    fn write(mut self) -> [u8; 16] {
        // The first pixel has only one bit on each line.
        if self.at[0] > 1 {
            self.col.swap(0, 1);
            self.at = self.at.map(|k| return 3 - k);
        }
        if self.lit[0] > 1 {
            self.see.swap(0, 1);
            self.lit = self.lit.map(|k| return 3 - k);
        }
        let mut b = Bits(1 << 5, 8);
        for k in 0..3 {
            b.put(self.col[0][k], 7);
            b.put(self.col[1][k], 7);
        }
        b.put(self.see[0], 8);
        b.put(self.see[1], 8);
        for list in [self.at, self.lit] {
            for (i, k) in list.into_iter().enumerate() {
                b.put(k, if i == 0 { 1 } else { 2 });
            }
        }
        return b.0.to_le_bytes()
    }
}

/// What:
///     `struct Bits` is a bit buffer that builds the 128 bits of one BC7 block:
///     the first field holds the bits collected so far in a 128-bit unsigned integer,
///     and the second holds how many bits are placed.
///     The siblings of `u128` are `u64` and `u32`.
/// Why:
///     `Two::write` and the free `write` place the mode,
///     the ends and the pixel steps bit by bit into one of these and convert it to 16 bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Bits { value: bigint; placed: number; }
/// ```
struct Bits(/** Holds the bits placed so far with the lowest bit first. */ u128, /** How many bits have been placed so far. */ u32);
/// What:
///     `impl Bits` adds one field of a block at a time.
/// Why:
///     Both block writers use `put` for every field they write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Bits.put(v, len)
/// ```
impl Bits {
    /// What:
    ///     `fn put(&mut self, v: u8, len: u32)` adds the lowest `len` bits of `v` at the current end of the buffer and advances the position.
    /// Why:
    ///     The BC7 block is a sequence of fields of different bit lengths written one after another.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// put(v: number, len: number): void {
    ///   this.value |= BigInt(v) << BigInt(this.placed);
    ///   this.placed += len;
    /// }
    /// ```
    fn put(&mut self, v: u8, len: u32) {
        self.0 |= (v as u128) << self.1;
        self.1 += len;
    }
}

/// What:
///     `fn write(a, b, at) -> [u8; 16]` turns a fitted mode 6 block into its 16 BC7 bytes:
///     it swaps the two ends if the first pixel lies in the far half,
///     since that pixel has only three bits,
///     then writes the mode marker,
///     the ends and the steps.
/// Why:
///     `block` calls it for one-colour and all-invisible blocks,
///     for opaque blocks and for see-through blocks where mode 6 fits better than mode 5.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function write(a: End, b: End, at: number[]): number[] { ... }
/// ```
fn write(mut a: End, mut b: End, mut at: [u8; 16]) -> [u8; 16] {
    // The first pixel has only three bits: it must lie in the near half.
    if at[0] > 7 {
        std::mem::swap(&mut a, &mut b);
        at = at.map(|k| return 15 - k);
    }
    let mut bits = Bits(1 << 6, 7);
    for k in 0..4 {
        bits.put(a.part[k], 7);
        bits.put(b.part[k], 7);
    }
    bits.put(a.more, 1);
    bits.put(b.more, 1);
    for (i, k) in at.into_iter().enumerate() {
        bits.put(k, if i == 0 { 3 } else { 4 });
    }
    return bits.0.to_le_bytes()
}

/// Import the tests of this file.
/// What:
///     `mod tests` is the module that holds the unit tests of `squeeze.rs`,
///     and the `#[path]` attribute takes them from the separate file `squeeze_tests.rs`.
///     It is compiled only in test builds,
///     as `#[cfg(test)]` says.
/// Why:
///     The tests live in their own file beside the code,
///     so the code file stays short and the tests are built only by the test task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // squeeze_tests.ts beside squeeze.rs
/// ```
#[cfg(test)]
#[path = "squeeze_tests.rs"]
mod tests;
