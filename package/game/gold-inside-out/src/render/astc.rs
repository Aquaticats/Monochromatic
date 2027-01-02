//! Pictures packed the way phones read them,
//! at a quarter of the size:
//! ASTC,
//! four by four pixels at a time.
//! A block that hides nothing has one line through its colours,
//! with sixteen steps along it.
//! One that is see-through somewhere has twelve steps on a line through colour and opacity together,
//! or,
//! for outlines,
//! a line for each of them with four steps.
//!
//! What:
//!     The ASTC block compressor for the Android build:
//!     it packs every four by four block of pixels into sixteen bytes in the ASTC format.
//! Why:
//!     Phones read ASTC pictures directly in their graphics chips,
//!     and the game packs its sheets that way at every start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function pack(px: Uint8Array, w: number): Uint8Array;
//! ```
/// Import the shared compressor helpers from the squeeze module.
/// What:
///     `ends` refits the two ends of a colour line for fixed steps,
///     `line` finds the line that the pixels differ along the most,
///     `seen_only` gives invisible pixels the colour of the rest and returns their weights,
///     and `shows` measures how far a pixel is from what it should be.
/// Why:
///     The ASTC block builder uses the same line fitting as the desktop BC7 packer,
///     so both packers share one implementation of these steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ends, line, seenOnly, shows } from './squeeze';
/// ```
use super::squeeze::{ends, line, seen_only, shows};
/// Import three- and four-number vectors.
/// What:
///     `Vec3` holds three 32-bit floats,
///     the sibling of `Vec2` and `Vec4`,
///     and `Vec4` holds four:
///     here the red,
///     green,
///     blue and opacity of a pixel.
/// Why:
///     The compressor treats each pixel as a `Vec4` and the colour-only parts as `Vec3`,
///     so the shared helpers work on the same types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vec3, Vec4 } from '@bevy';
/// ```
use bevy::math::{Vec3, Vec4};
/// Import the lazily computed global value.
/// What:
///     `LazyLock<T>` is a global that is created on its first use by running a closure,
///     and stays for the rest of the program.
///     It is the sibling of a plain `static` that is filled later by hand.
/// Why:
///     The lookup tables `TRITS` and the three `Shades` values take a few thousand steps to build,
///     so they are built once when first read instead of at program start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A module-level const computed on first access.
/// ```
use std::sync::LazyLock;

/// What:
///     `pub fn pack` packs one square picture given as bytes with four bytes a pixel into ASTC blocks,
///     four by four pixels per block,
///     so four bytes in give one byte out.
///     `w` is the picture's side in pixels and must be a multiple of four.
/// Why:
///     The Android build packs the game's sheets with it at every start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pack(px: Uint8Array, w: number): Uint8Array {
///   return blocks(px, w, block);
/// }
/// ```
/// Pack a square picture of four bytes a pixel.
/// Its side is a multiple of four.
pub fn pack(px: &[u8], w: usize) -> Vec<u8> {
    return super::squeeze::blocks(px, w, block)
}

/// What:
///     `static TRITS` is a lookup table of 243 bytes,
///     indexed by five digits of three values (0,
///     1 or 2) counted in base three,
///     giving the eight bits that the ASTC format stores them as.
///     Its entries start as 255 and every filled entry is overwritten once.
/// Why:
///     ASTC stores colour end points as bits plus a number of three-valued digits,
///     which saves space;
///     the table is built by walking every eight-bit pattern from 255 down to 0 so the first one that fits a pattern is kept,
///     which is the smallest number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRITS: Uint8Array = buildTritTable();
/// ```
/// Numbers are stored as a few plain bits and,
/// in most sizes,
/// one digit of three values.
/// `T` packs five of those digits into eight bits:
/// this finds the bits for them.
static TRITS: LazyLock<[u8; 243]> = LazyLock::new(|| {
    let mut all = [255u8; 243];
    for t in (0..=255u8).rev() {
        let bit = |k: u32| return t >> k & 1;
        let (c, t3, t4) = if t >> 2 & 7 == 7 {
            ((t >> 5) << 2 | t & 3, 2, 2)
        } else if t >> 5 & 3 == 3 {
            (t & 31, bit(7), 2)
        } else {
            (t & 31, t >> 5 & 3, bit(7))
        };
        let b = |k: u32| return c >> k & 1;
        let (t0, t1, t2) = if c & 3 == 3 {
            (b(3) << 1 | b(2) & !b(3) & 1, b(4), 2)
        } else if c >> 2 & 3 == 3 {
            (c & 3, 2, 2)
        } else {
            (b(1) << 1 | b(0) & !b(1) & 1, c >> 2 & 3, b(4))
        };
        let at = t0 as usize + 3 * (t1 as usize + 3 * (t2 as usize + 3 * (t3 as usize + 3 * t4 as usize)));
        // The smallest number that says it: what is cut off at the end of a list is then 0.
        all[at] = t;
    }
    return all
});

/// What:
///     `struct Shades` holds the values from 0 to 255 that a colour channel can take with a given number of plain bits and one digit of three values,
///     and a lookup table of the nearest such value for every number from 0 to 255.
///     `bits` is how many plain bits each colour has,
///     and `near` maps an input value to the stored code and to the value that code stands for.
/// Why:
///     The ASTC block format stores colour ends as plain bits plus one three-valued digit,
///     so every colour end has to be rounded to one of these values before it is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shades = { bits: number; near: [number, number][] /* 256 entries: code, value */ };
/// ```
/// The values from 0 to 255 that a colour can take with one digit and some bits,
/// and for each colour the nearest of them:
/// how it is stored,
/// and what it is.
struct Shades {
    /// How many plain bits each colour has,
    /// besides the shared three-valued digit:
    /// 4 for outlines,
    /// 5 for see-through blocks and 6 for solid blocks.
    bits: u32,
    /// For each colour value from 0 to 255,
    /// the code of the nearest storable value and the value that code stands for.
    near: [(u8, u8); 256],
}
/// What:
///     `impl Shades` builds the shades for one number of plain bits and maps a pixel to its nearest storable values.
/// Why:
///     `block`,
///     `apart` and `write` need to round colour ends to what the ASTC format can store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Shades {
///   constructor(bits: number);
///   value(v: Vec4): Vec4;
/// }
/// ```
impl Shades {
    /// What:
    ///     `fn new(bits: u32) -> Self` builds the `Shades` table for `bits` plain bits per colour,
    ///     by working out the 255-representable values of that encoding and finding the nearest one for every value from 0 to 255.
    /// Why:
    ///     The three static tables `CLEAR`,
    ///     `SOLID` and `OUTLINE` are built this way once,
    ///     and lookups then make rounding cheap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Shades(bits: number): Shades { ... }
    /// ```
    fn new(bits: u32) -> Self {
        let value = |code: u32| {
            let (low, d) = (code & ((1 << bits) - 1), code >> bits);
            let a = if low & 1 == 1 { 511 } else { 0 };
            let k = |n: u32| return low >> n & 1;
            // Which of the bits stands where, and what the digit counts, as the format says.
            let (b, c) = match bits {
                4 => (k(3) << 8 | k(2) << 7 | k(1) << 6 | k(3) << 2 | k(2) << 1 | k(1), 22),
                5 => (k(4) << 8 | k(3) << 7 | k(2) << 6 | k(1) << 5 | k(4) << 1 | k(3), 11),
                _ => (k(5) << 8 | k(4) << 7 | k(3) << 6 | k(2) << 5 | k(1) << 4 | k(5), 5),
            };
            let t = (d * c + b) ^ a;
            return a & 0x80 | t >> 2
        };
        let near = std::array::from_fn(|v| {
            let best = (0..3u32 << bits).min_by_key(|c| return value(*c).abs_diff(v as u32)).unwrap();
            return (best as u8, value(best) as u8)
        });
        return Shades { bits, near }
    }
    /// What:
    ///     `fn value(&self, v: Vec4) -> Vec4` rounds a pixel's four channels to the nearest values that this shade table can store,
    ///     clamping each to 0 to 255 first.
    /// Why:
    ///     The colour ends chosen by line fitting often lie between storable values,
    ///     and the block has to record storable ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value(v: Vec4): Vec4 {
    ///   return v.map(x => this.near[clamp(round(x), 0, 255)][1]);
    /// }
    /// ```
    fn value(&self, v: Vec4) -> Vec4 {
        return Vec4::from_array(v.to_array().map(|channel| return self.near[channel.round().clamp(0.0, 255.0) as usize].1 as f32))
    }
}
/// What:
///     `static CLEAR` is the shade table used for blocks that are see-through somewhere,
///     where each colour has five plain bits and one three-valued digit.
/// Why:
///     See-through blocks use the 12-step line through colour and opacity,
///     which leaves five bits per colour end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLEAR = new Shades(5);
/// ```
static CLEAR: LazyLock<Shades> = LazyLock::new(|| return Shades::new(5));
/// What:
///     `static SOLID` is the shade table used for fully opaque blocks,
///     where each colour has six plain bits and one three-valued digit.
/// Why:
///     Opaque blocks use the 16-step line through colour,
///     so they can spend one more bit on each colour end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOLID = new Shades(6);
/// ```
static SOLID: LazyLock<Shades> = LazyLock::new(|| return Shades::new(6));
/// What:
///     `static OUTLINE` is the shade table used for the outline mode,
///     where each colour has four plain bits and one three-valued digit.
/// Why:
///     Outline blocks store colour and opacity on separate lines with four steps each,
///     so each colour end has one bit fewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUTLINE = new Shades(4);
/// ```
static OUTLINE: LazyLock<Shades> = LazyLock::new(|| return Shades::new(4));

/// What:
///     `const SIXTEEN` is the table of the 16 steps of a solid block's colour line:
///     how far along the line each step lies in 64ths,
///     and which of the 16 four-bit step codes stores it.
/// Why:
///     `steps` and `write` read it to place and store each pixel's step on a solid block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIXTEEN: [number, number][] = [[0,0], [4,1], ...];
/// ```
/// How far along the line each step lies,
/// in 64ths,
/// and how that step is stored.
const SIXTEEN: [(u8, u8); 16] = [(0, 0), (4, 1), (8, 2), (12, 3), (17, 4), (21, 5), (25, 6), (29, 7), (35, 8), (39, 9), (43, 10), (47, 11), (52, 12), (56, 13), (60, 14), (64, 15)];
/// What:
///     `const TWELVE` is the table of the 12 steps of a see-through block's line:
///     how far along the line each step lies in 64ths,
///     and which of the 12 step codes stores it.
/// Why:
///     See-through blocks use 12 steps,
///     whose codes are not in numeric order,
///     so the table maps between the step number and the stored code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TWELVE: [number, number][] = [[0,0], [5,4], ...];
/// ```
const TWELVE: [(u8, u8); 12] = [(0, 0), (5, 4), (11, 8), (17, 2), (23, 6), (28, 10), (36, 11), (41, 7), (47, 3), (53, 9), (59, 5), (64, 1)];
/// What:
///     `const FOUR` is the table of the four steps of an outline block's lines:
///     how far along each line each step lies in 64ths,
///     and its step code.
/// Why:
///     Outline blocks store colour and opacity separately with two bits per pixel each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOUR: [number, number][] = [[0,0], [21,1], [43,2], [64,3]];
/// ```
const FOUR: [(u8, u8); 4] = [(0, 0), (21, 1), (43, 2), (64, 3)];

/// What:
///     `fn steps(p, weight, a, b, to)` assigns each of the 16 pixels of a block the step along the colour line from `a` to `b` that is nearest to it,
///     and returns those steps plus how far off in total the pixels are,
///     weighted by `weight` and measured against the step positions in `to`.
/// Why:
///     `block` repeats this after refitting the line ends,
///     and keeps the fit with the smallest total error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function steps(p: Vec4[], weight: number[], a: Vec4, b: Vec4, to: [number, number][]): [[number, number][], number] { ... }
/// ```
/// Which step each pixel takes between two ends,
/// and how far off they are together.
fn steps(p: &[Vec4; 16], weight: &[f32; 16], a: Vec4, b: Vec4, to: &[(u8, u8)]) -> ([u8; 16], f32) {
    let line = b - a;
    let most = to.len() as f32 - 1.0;
    let scale = most / line.length_squared().max(1e-6);
    let (mut at, mut off) = ([0u8; 16], 0.0);
    for i in 0..16 {
        let k = ((p[i] - a).dot(line) * scale + 0.5).clamp(0.0, most) as u8;
        at[i] = k;
        off += (a + line * (to[k as usize].0 as f32 / 64.0)).distance_squared(p[i]) * weight[i];
    }
    return (at, off)
}

/// What:
///     `fn block(four: &[[u8; 4]; 16]) -> [u8; 16]` packs one block of 16 pixels into 16 ASTC bytes.
///     A block of one colour becomes a flat block,
///     a block with invisible pixels fits one line through colour and opacity,
///     a solid block fits one line through colour with 16 steps,
///     and a see-through block with more than 200 error is also tried as an outline with separate colour and opacity lines and the better one is kept.
/// Why:
///     `pack` calls it for every four by four block of the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function block(four: [number, number, number, number][]): number[] { ... }
/// ```
fn block(four: &[[u8; 4]; 16]) -> [u8; 16] {
    let mut p = four.map(|q| return Vec4::from_array(q.map(|v| return v as f32)));
    if four.iter().all(|q| return q == &four[0]) {
        return flat(four[0]);
    }
    let Some(weight) = seen_only(&mut p) else { return flat((p.iter().sum::<Vec4>() / 16.0).to_array().map(|v| return v as u8)) };
    let solid = four.iter().all(|q| return q[3] == 255);
    let (shades, to): (&Shades, &[(u8, u8)]) = if solid { (&SOLID, &SIXTEEN) } else { (&CLEAR, &TWELVE) };
    let (line_a, line_b) = line(&p, &weight);
    let (mut a, mut b) = (shades.value(line_a), shades.value(line_b));
    let (mut at, mut off) = steps(&p, &weight, a, b, to);
    for _ in 0..2 {
        let Some((end_a, end_b)) = ends(&p, &weight, |i| return to[at[i] as usize].0 as f32 / 64.0) else { break };
        let (refit_a, refit_b) = (shades.value(end_a), shades.value(end_b));
        let (t, o) = steps(&p, &weight, refit_a, refit_b, to);
        if o >= off {
            break;
        }
        (a, b, at, off) = (refit_a, refit_b, t, o);
    }
    if off < 200.0 || solid {
        return write(a, b, at, None, solid);
    }
    // An outline: does it look better with opacity on a line of its own?
    let first: f32 = (0..16).map(|i| return shows(p[i], a + (b - a) * (to[at[i] as usize].0 as f32 / 64.0))).sum();
    let (c, d, at2, lit) = apart(&p);
    let part = |k: u8| return FOUR[k as usize].0 as f32 / 64.0;
    let second: f32 = (0..16).map(|i| return shows(p[i], c.truncate().lerp(d.truncate(), part(at2[i])).extend(c.w + (d.w - c.w) * part(lit[i])))).sum();
    if second < first { return write(c, d, at2, Some(lit), false) } else { return write(a, b, at, None, false) }
}

/// What:
///     `fn apart(p: &[Vec4; 16]) -> (Vec4, Vec4, [u8; 16], [u8; 16])` fits two lines to a block:
///     one through the colours of the pixels that show,
///     and one through their opacity.
///     It returns the two ends of both lines and each pixel's step on each.
/// Why:
///     Outline blocks store colour and opacity on separate lines,
///     and `block` calls this to try that mode when the single line fits badly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apart(p: Vec4[]): [Vec4, Vec4, number[], number[]] { ... }
/// ```
/// A line through colour,
/// which counts by how much of it shows,
/// and one through opacity.
fn apart(p: &[Vec4; 16]) -> (Vec4, Vec4, [u8; 16], [u8; 16]) {
    let flat = p.map(|q| return q.truncate().extend(0.0));
    let (colour_a, colour_b) = line(&flat, &p.map(|q| return q.w));
    let (lo, hi) = p.iter().fold((255.0f32, 0.0f32), |(low, high), q| return (low.min(q.w), high.max(q.w)));
    let (a, b) = (OUTLINE.value(colour_a.truncate().extend(lo)), OUTLINE.value(colour_b.truncate().extend(hi)));
    let pick = |from: f32, len: f32| return ((from / len.max(1e-6)) * 3.0 + 0.5).clamp(0.0, 3.0) as u8;
    let way: Vec3 = b.truncate() - a.truncate();
    return (a, b, p.map(|q| return pick((q.truncate() - a.truncate()).dot(way), way.length_squared())), p.map(|q| return pick(q.w - a.w, b.w - a.w)))
}

/// What:
///     `struct Bits` is a bit buffer that builds the 128 bits of one ASTC block:
///     the first field holds the bits being collected in a 128-bit unsigned integer,
///     and the second holds how many bits are already placed.
///     The siblings of `u128` are `u64` and `u32`.
/// Why:
///     `write` writes the block's mode,
///     colour ends and pixel steps bit by bit into one of these,
///     and converts it to 16 bytes at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Bits { value: bigint; placed: number; }
/// ```
struct Bits(/** Holds the bits placed so far with the lowest bit first. */ u128, /** How many bits have been placed so far. */ u32);
/// What:
///     `impl Bits` adds bits into the buffer and writes a list of encoded numbers.
/// Why:
///     `write` uses `put` for plain fields and `list` for the colour ends that mix bits and three-valued digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Bits methods: put(v, len), list(codes, bits)
/// ```
impl Bits {
    /// What:
    ///     `fn put(&mut self, v: u32, len: u32)` adds the lowest `len` bits of `v` at the current end of the buffer and advances the position.
    /// Why:
    ///     The ASTC block format is a sequence of fields of different bit lengths,
    ///     written one after another.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// put(v: number, len: number): void {
    ///   this.value |= BigInt(v) << BigInt(this.placed);
    ///   this.placed += len;
    /// }
    /// ```
    fn put(&mut self, v: u32, len: u32) {
        self.0 |= (v as u128) << self.1;
        self.1 += len;
    }
    /// What:
    ///     `fn list(&mut self, codes: &[u8], bits: u32)` writes a list of colour end codes,
    ///     each made of `bits` plain bits and one three-valued digit,
    ///     five at a time through the `TRITS` table.
    /// Why:
    ///     ASTC stores the digits of five values together in eight bits,
    ///     so the last group is padded with zeros.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// list(codes: number[], bits: number): void { ... }
    /// ```
    /// A list of numbers,
    /// each a digit of three values over some plain bits.
    fn list(&mut self, codes: &[u8], bits: u32) {
        for five in codes.chunks(5) {
            let digit = |i: usize| return five.get(i).map_or(0, |c| return (c >> bits) as usize);
            let t = TRITS[digit(0) + 3 * (digit(1) + 3 * (digit(2) + 3 * (digit(3) + 3 * digit(4))))] as u32;
            for (c, (from, len)) in five.iter().zip([(0, 2), (2, 2), (4, 1), (5, 2), (7, 1)]) {
                self.put(*c as u32 & ((1 << bits) - 1), bits);
                self.put(t >> from & ((1 << len) - 1), len);
            }
        }
    }
}

/// What:
///     `fn write(a, b, at, lit, solid) -> [u8; 16]` turns one fitted block into its 16 ASTC bytes:
///     it puts the brighter colour end second,
///     writes the block mode bits,
///     the colour ends and the pixel steps,
///     reversing the step bits because ASTC stores them from the other end.
///     `lit` holds the opacity steps when colour and opacity have separate lines,
///     and `solid` says whether opacity is all 255.
/// Why:
///     `block` calls it with the chosen mode and the fitted ends and steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function write(a: Vec4, b: Vec4, at: number[], lit: number[] | null, solid: boolean): number[] { ... }
/// ```
fn write(mut a: Vec4, mut b: Vec4, mut at: [u8; 16], mut lit: Option<[u8; 16]>, solid: bool) -> [u8; 16] {
    let (shades, steps): (&Shades, &[(u8, u8)]) = match (solid, lit) {
        (true, _) => (&SOLID, &SIXTEEN),
        (_, None) => (&CLEAR, &TWELVE),
        _ => (&OUTLINE, &FOUR),
    };
    // The brighter end is always the second one. The other way round means something else.
    if b.truncate().element_sum() < a.truncate().element_sum() {
        std::mem::swap(&mut a, &mut b);
        let last = steps.len() as u8 - 1;
        at = at.map(|k| return last - k);
        lit = lit.map(|l| return l.map(|k| return last - k));
    }
    // Four by four steps: how many there are, whether opacity has its own, and how the ends are given.
    let mut bits = Bits(0, 0);
    let (size, high, two) = match steps.len() {
        16 => (0b100u32, 1, 0),
        12 => (0b011, 1, 0),
        _ => (0b100, 0, 1),
    };
    bits.put(size >> 1, 2);
    bits.put(0, 2);
    bits.put(size & 1, 1);
    bits.put(0b10, 2);
    bits.put(0, 2);
    bits.put(high, 1);
    bits.put(two, 1);
    bits.put(0, 2);
    bits.put(if solid { 8 } else { 12 }, 4);
    let mut codes = [0u8; 8];
    for k in 0..4 {
        codes[k * 2] = shades.near[a[k] as usize].0;
        codes[k * 2 + 1] = shades.near[b[k] as usize].0;
    }
    bits.list(&codes[..if solid { 6 } else { 8 }], shades.bits);
    // The steps come from the other end, backwards.
    let mut back = Bits(0, 0);
    match (steps.len(), lit) {
        (12, _) => back.list(&at.map(|k| return steps[k as usize].1), 2),
        (_, None) => at.iter().for_each(|k| back.put(*k as u32, 4)),
        (_, Some(opacity)) => {
            for (c, o) in at.iter().zip(&opacity) {
                back.put(*c as u32, 2);
                back.put(*o as u32, 2);
            }
            // The fourth part, opacity, is the one that goes by itself. Here two bits, last one first.
            back.put(3, 2);
        }
    }
    return (bits.0 | back.0.reverse_bits()).to_le_bytes()
}

/// What:
///     `fn flat(c: [u8; 4]) -> [u8; 16]` returns the 16 ASTC bytes of a block whose 16 pixels all have the colour `c`.
/// Why:
///     A one-colour block needs no line or steps,
///     so `block` uses this short form for both a uniform block and an all-invisible one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flat(c: [number, number, number, number]): number[] { ... }
/// ```
/// One colour all over.
fn flat(c: [u8; 4]) -> [u8; 16] {
    let mut b = [0xff; 16];
    (b[0], b[1]) = (0xfc, 0xfd);
    for (k, v) in c.into_iter().enumerate() {
        (b[8 + k * 2], b[9 + k * 2]) = (v, v);
    }
    return b
}

/// Import the tests of this file.
/// What:
///     `mod tests` is the module that holds the unit tests of `astc.rs`,
///     and the `#[path]` attribute takes them from the separate file `astc_tests.rs`.
///     It is compiled only in test builds,
///     as `#[cfg(test)]` says.
/// Why:
///     The tests live in their own file beside the code,
///     so the code file stays short and the tests are built only by the test task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // astc_tests.ts beside astc.rs
/// ```
#[cfg(test)]
#[path = "astc_tests.rs"]
mod tests;
