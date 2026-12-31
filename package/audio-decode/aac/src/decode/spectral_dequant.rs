//! What:
//!     Spectral tuple decoding for a whole run and its fused dequantisation.
//!     Each quantized coefficient `q` becomes `sign(q) * |q|^(4/3) * 2^(0.25 * (scalefactor - 100))`:
//!     for example `q = 4` gives magnitude `4^(4/3) = 6.3496`,
//!     and scalefactor 100 gives gain 1,
//!     while scalefactor 104 multiplies by `2^1 = 2` (about 6 dB louder) and scalefactor 96 by 0.5.
//!     `decode_run` writes the integers `q` into a scratch slice;
//!     `decode_run_dequant` multiplies by the gain and applies `|q|^(4/3)` in the same loop,
//!     writing `f32` coefficients straight into the channel's coefficient buffer.
//!     The two operations touch the same values in the same order,
//!     so the fused path produces bit-identical floats to the two-pass path (`fused_dequant_matches_two_pass`).
//! Why:
//!     Entropy decoding and dequantisation are the first two steps after the bitstream:
//!     they turn variable-length codes into the spectral coefficients the inverse transforms consume.
//!     Fusing removes a pass over the integer scratch buffer for every band without changing a single bit of output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function decodeRun<DIM extends 2 | 4>(cbn: number, fb: FastBook, r: BitReader, out: Int32Array): void;
//! export function decodeRunDequant<DIM extends 2 | 4>(cbn: number, fb: FastBook, r: BitReader, out: Float32Array, gain: number, small: SmallPow43, pow43: Float32Array): void;
//! ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `super::spectral_bit_cache::{Cache, lut_of, tuple}` provide the 64-bit bit cache and one-tuple step;
///     `super::spectral_fast_table::{ESC, FAST_BITS, FastBook, KIND_FULL, KIND_MASK}` describe the flat table;
///     `CODEBOOKS` is the per-codebook metadata array;
///     `BitReader` is the frame bit reader;
///     `Result` is the package's result alias.
/// Why:
///     A decode run walks tuples through the cache,
///     indexes the flat table by `FAST_BITS`,
///     and reads codebook metadata to size its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cache, lutOf, tuple } from './spectral_bit_cache.ts';
/// import { ESC, FAST_BITS, FastBook, KIND_FULL, KIND_MASK } from './spectral_fast_table.ts';
/// import { CODEBOOKS } from '../codebook.ts';
/// import { BitReader } from '../bits.ts';
/// import type { Result } from '../error.ts';
/// ```
/// What:
///     `spectral_bit_cache` is the sibling module holding the 64-bit look-ahead cache;
///     `Cache` holds the window and position,
///     `lut_of` re-types the table slice and `tuple` decodes one tuple.
/// Why:
///     The band functions create one cache at the reader's position and step it per tuple or chunk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cache, lutOf, tuple } from './spectral_bit_cache.ts';
/// ```
use super::spectral_bit_cache::{
    Cache,
    lut_of,
    tuple,
};
/// What:
///     `ESC`,
///     `FAST_BITS`,
///     `FastBook`,
///     `KIND_FULL` and `KIND_MASK` are the flat table's layout constants and type from `spectral_fast_table.rs`.
/// Why:
///     The fused loop indexes by `FAST_BITS` and checks the `KIND_FULL` and `ESC` bits of each entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ESC, FAST_BITS, FastBook, KIND_FULL, KIND_MASK } from './spectral_fast_table.ts';
/// ```
use super::spectral_fast_table::{
    ESC,
    FAST_BITS,
    FastBook,
    KIND_FULL,
    KIND_MASK,
};
/// What:
///     `Result<T>` is the package's `Result<T, Error>` alias.
/// Why:
///     The band decoders propagate a truncated-stream error to the channel loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Result } from '../error.ts';
/// ```
use crate::Result;
/// What:
///     `BitReader` is the checked MSB-first reader over the compressed frame.
/// Why:
///     Each band starts its cache from the reader's position and writes the final position back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `CODEBOOKS` is the metadata array indexed by codebook number.
/// Why:
///     The band decoders read the tuple size and escape rules from the codebook's row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CODEBOOKS } from '../codebook.ts';
/// ```
use crate::codebook::CODEBOOKS;
/// What:
///     `OnceLock` is the standard library's thread-safe single-initialization cell.
/// Why:
///     The signed-power tables and the small `|q|^(4/3)` table are built once per process in such a cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a module-level optional holds the once-built value in TS.
/// ```
use std::sync::OnceLock;

/// What:
///     `SignedPowers` holds two tables that map the signed lanes of a packed FULL entry directly to
///     their dequantised `f32` values:
///     `pairs` has 256 `f32` entries indexed by a byte lane (books 5 to 11,
///     dim 2),
///     and `quads` has 16 entries indexed by a nibble lane (books 1 to 4,
///     dim 4).
///     The arrays are `[f32; 256]` and `[f32; 16]`,
///     fixed-size arrays owned inline in one static.
/// Why:
///     The packed bits in a table entry are already signed indices into these tables,
///     so the hot loop reads a float with one mask and index,
///     no sign extension and no exponentiation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SignedPowers = { pairs: Float32Array; quads: Float32Array };
/// ```
struct SignedPowers {
    /// What:
    ///     `pairs` maps each byte lane pattern to `sign(q) * |q|^(4/3)` for the `i8` value that byte signs to;
    ///     most entries serve magnitudes 0 to 16 that pair books produce,
    ///     the remainder covers the byte range.
    /// Why:
    ///     A `u8` mask from the entry selects the exact dequantised value of a dim-2 coefficient.
    pairs: [f32; 256],
    /// What:
    ///     `quads` maps each four-bit nibble to `sign(q) * |q|^(4/3)` for the signed nibble value (-8 to 7).
    /// Why:
    ///     A shift and mask from a dim-4 entry selects the dequantised value of a whole-number coefficient.
    quads: [f32; 16],
}

/// What:
///     `signed_powers()` returns the process-wide [`SignedPowers`] tables,
///     built once on first use.
/// Why:
///     The two arrays together are 272 floats and the dequantisation formula uses `powf`;
///     building them once and sharing them across frames saves an exponentiation per coefficient.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let powers: SignedPowers | undefined;
/// function signedPowers(): SignedPowers { /* build once */ }
/// ```
fn signed_powers() -> &'static SignedPowers {
    // What:
    //     `static POWERS: OnceLock<SignedPowers> = OnceLock::new()` declares the process-wide once-initialized slot,
    //     and `POWERS.get_or_init(build_signed_powers)` initializes it with the named builder and returns a shared reference.
    // Why:
    //     `build_signed_powers` takes no arguments, so a function item can be passed without a closure
    //     and the initialization is thread-safe and lock-free after first use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // static let POWERS: SignedPowers | undefined;
    // if (!POWERS) POWERS = buildSignedPowers();
    // return POWERS;
    // ```
    /// What:
    ///     `POWERS` is the process-wide `OnceLock` slot holding the built signed-lane power tables.
    /// Why:
    ///     Every band uses the same tables,
    ///     so one shared value avoids rebuilding 272 floats and their `powf` calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static const POWERS = new OnceLock<SignedPowers>();
    /// ```
    static POWERS: OnceLock<SignedPowers> = OnceLock::new();
    return POWERS.get_or_init(build_signed_powers);
}

/// What:
///     `build_signed_powers()` fills the `pairs` and `quads` tables from the shared `|q|^(4/3)` table:
///     for `pairs`,
///     each index `i` in `0..256` becomes a `u8`,
///     `byte.cast_signed()` reinterprets it as `i8`
///     (-128 to 127),
///     widens to `i32`,
///     and `dequant_with(table, q)` looks up its signed power;
///     for `quads`,
///     each index `i` in `0..16` is widened to `i32`,
///     `nibble << 28 >> 28` sign-extends its low four bits (-8 to 7),
///     and `dequant_with` looks up that value.
/// Why:
///     Building the tables from the one shared power table guarantees every entry agrees with `dsp::dequant_with`;
///     the byte and nibble repacking lets the dot path index by raw table bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildSignedPowers(): SignedPowers {
///   const table = pow43Table();
///   const pairs = new Float32Array(256), quads = new Float32Array(16);
///   for (let i = 0; i < 256; i++) pairs[i] = dequantWith(table, (i << 24) >> 24);
///   for (let i = 0; i < 16; i++) quads[i] = dequantWith(table, (i << 28) >> 28);
///   return { pairs, quads };
/// }
/// ```
fn build_signed_powers() -> SignedPowers {
    // What:
    //     `let table = crate::dsp::pow43_table();` borrows the shared `|q|^(4/3)` lookup table of `f32` values.
    // Why:
    //     Both loops read the same table, so borrowing it once avoids a second static lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = pow43Table();
    // ```
    let table = crate::dsp::pow43_table();
    // What:
    //     `let mut pairs = [0f32; 256];` allocates the fixed 256-entry array on the stack to fill.
    // Why:
    //     The struct needs an array value, and filling it in a loop avoids a closure in `array::from_fn`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pairs = new Float32Array(256);
    // ```
    let mut pairs = [0f32; 256];
    // What:
    //     `for (i, slot) in pairs.iter_mut().enumerate()` visits every slot with its index;
    //     `u8::try_from(i)` converts the index to a byte with an explicit expect for the 0..255 range,
    //     and `byte.cast_signed()` reinterprets the same bits as `i8`.
    // Why:
    //     The table index is the unsigned byte pattern in the entry; the coefficient it stands for is that byte read as signed.
    // Gotcha:
    //     `cast_signed()` reinterprets, it does not change the bits; byte `0xFF` is `-1`, not `255`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 256; i++) {
    //   const byte = i;
    //   pairs[i] = dequantWith(table, (byte << 24) >> 24);
    // }
    // ```
    for (i, slot) in pairs.iter_mut().enumerate() {
        let byte = u8::try_from(i).expect("pair index fits in u8");
        *slot = crate::dsp::dequant_with(table, i32::from(byte.cast_signed()));
    }
    // What:
    //     `let mut quads = [0f32; 16];` and the loop fill each nibble index:
    //     `let nibble = i32::try_from(i).expect("quad index fits in i32");`
    //     and `dequant_with(table, nibble << 28 >> 28)` sign-extends the four bits before the lookup.
    // Why:
    //     A dim-4 table entry stores each value in a four-bit lane, and `i << 28 >> 28` is the sign extension
    //     the decode loop will perform; precomputing it removes those shifts from the loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quads = new Float32Array(16);
    // for (let i = 0; i < 16; i++) quads[i] = dequantWith(table, (i << 28) >> 28);
    // ```
    let mut quads = [0f32; 16];
    for (i, slot) in quads.iter_mut().enumerate() {
        let nibble = i32::try_from(i).expect("quad index fits in i32");
        *slot = crate::dsp::dequant_with(table, nibble << 28 >> 28);
    }
    // What:
    //     `return SignedPowers { pairs, quads };` wraps both filled arrays in the struct and returns it.
    // Why:
    //     The tail struct value is what the `OnceLock` stores for every later decode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pairs, quads };
    // ```
    return SignedPowers {
        pairs,
        quads,
    };
}

/// What:
///     `SmallPow43` holds a 32-element copy of the shared `|q|^(4/3)` table for magnitudes 0 to 16 (padded to 32
///     so a magnitude needs no bounds check);
///     `[f32; 32]` is a fixed array inside the struct.
///     `SmallPow43::dequant(pow43, q)` returns `|q|^(4/3)` with `q`'s sign without a branch on the sign:
///     for `|q| < 32` it takes `self.0[|q|]` and ORs the sign bit (`(q as u32) & 0x8000_0000`) into the float's bits;
///     for larger magnitudes it falls back to `dsp::dequant_with`.
/// Why:
///     Setting the sign bit of a non-negative float is exactly its negation,
///     so `|q|^(4/3)` with a random sign
///     becomes one table load and one bitwise OR instead of a branch that mispredicts half the time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SmallPow43 {
///   private values: Float32Array;
///   static get(): SmallPow43;
///   dequant(pow43: Float32Array, q: number): number;
/// }
/// ```
pub struct SmallPow43 {
    /// What:
    ///     `values: [f32; 32]` holds `|q|^(4/3)` for magnitudes 0 to 16 with padding to index 31
    ///     so a lookup needs no bounds check.
    ///     `[f32; 32]` is a fixed compile-time array owned inline,
    ///     the sibling of `Vec<f32>` (growable heap array) and `&[f32]` (borrowed slice).
    /// Why:
    ///     The array is tiny and copied once into the process-wide instance;
    ///     a fixed array lets the compiler keep the length known and the struct free of heap allocation.
    values: [f32; 32],
}

/// What:
///     The `impl SmallPow43` block holds `get` (the process-wide instance) and `dequant` (one coefficient).
/// Why:
///     Callers hold the shared instance across a band and call `dequant` for each integer tuple value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SmallPow43 { static get(): SmallPow43; dequant(pow43: Float32Array, q: number): number; }
/// ```
impl SmallPow43 {
    /// What:
    ///     `SmallPow43::get()` returns the process-wide instance built once by `build_small_pow43`
    ///     through `static T: OnceLock<SmallPow43>` and `T.get_or_init(build_small_pow43)`.
    /// Why:
    ///     `get_or_init` with a named function item takes no closure,
    ///     and one shared instance serves every channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static get(): SmallPow43 { if (!instance) instance = buildSmallPow43(); return instance; }
    /// ```
    pub fn get() -> &'static Self {
        // What:
        //     `static T: OnceLock<SmallPow43> = OnceLock::new();` declares the once-initialized slot.
        // Why:
        //     A static lives for the process, matching the returned `&'static Self` reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // static T: OnceLock<SmallPow43> = new OnceLock();
        // ```
        /// What:
        ///     `T` is the process-wide `OnceLock` slot holding the small `|q|^(4/3)` table.
        /// Why:
        ///     Every channel's dequantiser uses this one table,
        ///     so it is built once per process.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// static const T = new OnceLock<SmallPow43>();
        /// ```
        /// What:
        ///     `T` is the process-wide `OnceLock` slot holding the small `|q|^(4/3)` table.
        /// Why:
        ///     Every channel's dequantiser uses this one table,
        ///     so it is built once per process.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// static const T = new OnceLock<SmallPow43>();
        /// ```
        static T: OnceLock<SmallPow43> = OnceLock::new();
        // What:
        //     `return T.get_or_init(build_small_pow43);` initializes the slot with the named builder and returns the reference.
        // Why:
        //     Future calls hit the initialized slot without rebuilding the array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return T.getOrInit(buildSmallPow43);
        // ```
        return T.get_or_init(build_small_pow43);
    }

    /// What:
    ///     `dequant(&self, pow43, q)` returns `|q|^(4/3)` with `q`'s sign.
    ///     `a = q.unsigned_abs()` is the magnitude as `u32` (no overflow even for `i32::MIN`);
    ///     when `a < 32`,
    ///     `sign = (q as u32) & 0x8000_0000` isolates the float sign bit
    ///     and `f32::from_bits(self.values[a as usize].to_bits() | sign)` sets it on the non-negative table value;
    ///     otherwise the magnitude is outside the small table and `dsp::dequant_with(pow43, q)` evaluates it.
    ///     The `#[inline(always)]` makes this one table load inside the caller's loop.
    /// Why:
    ///     Almost every non-escaped coefficient has magnitude at most 16,
    ///     and branchless sign application avoids a misprediction on random coefficient signs.
    /// Gotcha:
    ///     `to_bits` and `from_bits` reinterpret the 32 bits between `f32` and `u32`;
    ///     ORing the sign bit is the exact negation for a non-negative float,
    ///     including zero only when `|q| = 0` would give `-0.0` if the sign bit were set,
    ///     but `q == 0` has sign bit 0 so the result is +0.0.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dequant(pow43: Float32Array, q: number): number {
    ///   const a = Math.abs(q);
    ///   if (a < 32) {
    ///     const bits = floatBits(this.values[a]) | (q < 0 ? 0x80000000 : 0);
    ///     return bitsToFloat(bits);
    ///   }
    ///   return dequantWith(pow43, q);
    /// }
    /// ```
    #[inline(always)]
    pub(super) fn dequant(
        &self,
        pow43: &[f32],
        q: i32,
    ) -> f32 {
        // What:
        //     `let a = q.unsigned_abs();` stores the magnitude of `q` as `u32` for indexing and comparison.
        // Why:
        //     The table index and the `< 32` check both need a non-negative value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = Math.abs(q);
        // ```
        let a = q.unsigned_abs();
        // What:
        //     `if a < 32` takes the table path; otherwise `return crate::dsp::dequant_with(pow43, q);` evaluates the formula.
        // Why:
        //     Escaped book-11 values can be up to 8191, far beyond the 32-entry small table,
        //     while ordinary tuple values are at most 16.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (a >= 32) return dequantWith(pow43, q);
        // ```
        if a < 32 {
            // What:
            //     `let sign = (q as u32) & 0x8000_0000;` keeps only the sign bit of the 32-bit pattern of `q`;
            //     `f32::from_bits(self.values[a as usize].to_bits() | sign)` sets that bit on the positive table value;
            //     `return` hands the signed float back.
            //     The attribute allows the sign-loss cast because the bits are deliberately read as a mask.
            // Why:
            //     The bitwise OR removes the sign branch; the table value is never negative.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sign = (q >>> 0) & 0x80000000;
            // return bitsToFloat(floatBits(this.values[a]) | sign);
            // ```
            #[allow(clippy::cast_sign_loss, reason = "isolating the sign bit")]
            let sign = (q as u32) & 0x8000_0000;
            return f32::from_bits(self.values[a as usize].to_bits() | sign);
        } else {
            // What:
            //     `return crate::dsp::dequant_with(pow43, q);` falls back to the shared table or formula for large magnitudes.
            // Why:
            //     Values beyond the small table are rare escapes and must still match the two-pass path exactly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return dequantWith(pow43, q);
            // ```
            return crate::dsp::dequant_with(pow43, q);
        }
    }
}

/// What:
///     `build_small_pow43()` copies the first 32 entries of `dsp::pow43_table()` into a new [`SmallPow43`].
///     `values.copy_from_slice(&source[..32])` copies equal-length slices after the scratch array is zero-filled.
/// Why:
///     The small table holds magnitudes 0 to 16 plus padding to index 31 without a bounds check,
///     and copying from the shared table guarantees the exact same `f32` values as `dequant_with`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildSmallPow43(): SmallPow43 {
///   const source = pow43Table();
///   const values = new Float32Array(32);
///   values.set(source.subarray(0, 32));
///   return new SmallPow43(values);
/// }
/// ```
fn build_small_pow43() -> SmallPow43 {
    // What:
    //     `let source = crate::dsp::pow43_table();` borrows the shared power table.
    // Why:
    //     It is the single source of `|q|^(4/3)` values, so the small copy cannot drift from the big one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = pow43Table();
    // ```
    let source = crate::dsp::pow43_table();
    // What:
    //     `let mut values = [0f32; 32];` is the 32-element fixed array to fill.
    // Why:
    //     `SmallPow43` wraps an array by value, so a stack array must exist before copying into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = new Float32Array(32);
    // ```
    let mut values = [0f32; 32];
    // What:
    //     `values.copy_from_slice(&source[..32])` copies the first 32 floats from the shared table.
    // Why:
    //     Both slices are 32 elements; the slice panics if the table were shorter, which cannot happen for its fixed length 8208.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // values.set(source.subarray(0, 32));
    // ```
    values.copy_from_slice(&source[..32]);
    // What:
    //     `return SmallPow43 { values };` wraps the array in the struct and returns it.
    // Why:
    //     The `OnceLock` stores this value once for every channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new SmallPow43(values);
    // ```
    return SmallPow43 {
        values,
    };
}

/// What:
///     `decode_run<const DIM: usize>(cbn, fb, r, out)` decodes `out.len() / DIM` tuples of spectral book `cbn`
///     into the integer scratch slice `out`:
///     `cb = CODEBOOKS[cbn as usize]` is the metadata,
///     `lut = lut_of(fb)` the fixed 2048-entry table,
///     `c = Cache::new(r)` starts the bit cache at the reader's position;
///     `for o in out.as_chunks_mut::<DIM>().0` walks the slice in non-overlapping `DIM`-element chunks
///     and copies each decoded tuple into its chunk,
///     propagating errors with `?`.
///     Finally `r.set_position(c.pos)` keeps the caller's reader at the cache's new bit position.
/// Why:
///     A spectral band is a run of tuples of one codebook;
///     one call decodes a whole band,
///     and the const generic `DIM` lets the compiler unroll the 2-value and 4-value cases.
///     Leftover elements when `out.len()` is not a multiple of `DIM` are left untouched;
///     callers pass whole tuples only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeRun<DIM extends 2 | 4>(cbn: number, fb: FastBook, r: BitReader, out: Int32Array): void {
///   const cb = CODEBOOKS[cbn], lut = lutOf(fb), c = Cache.new(r);
///   for (let i = 0; i < out.length; i += DIM) out.set(tuple<DIM>(cbn, cb, lut, c), i);
///   r.setPosition(c.pos);
/// }
/// ```
#[inline(always)]
pub fn decode_run<const DIM: usize>(
    cbn: u8,
    fb: &FastBook,
    r: &mut BitReader,
    out: &mut [i32],
) -> Result<()> {
    // What:
    //     `let cb = CODEBOOKS[cbn as usize];` copies the small `Codebook` metadata row;
    //     `let lut = lut_of(fb);` borrows the table as a fixed 2048-entry slice;
    //     `let mut c = Cache::new(r);` creates the bit cache over the reader's data and position.
    // Why:
    //     `tuple` needs all three for every chunk, and copying the four-byte codebook metadata avoids a reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cb = CODEBOOKS[cbn];
    // const lut = lutOf(fb);
    // const c = Cache.new(r);
    // ```
    let cb = CODEBOOKS[cbn as usize];
    let lut = lut_of(fb);
    let mut c = Cache::new(r);
    // What:
    //     `for o in out.as_chunks_mut::<DIM>().0` splits `out` into `&mut [i32; DIM]` chunks (the `.0` of `as_chunks_mut` is the chunks slice);
    //     `o.copy_from_slice(&tuple::<DIM>(cbn, cb, lut, &mut c)?)` decodes one tuple and copies it into the chunk.
    // Why:
    //     Chunking once in the loop header lets the compiler know each destination has exactly `DIM` slots,
    //     and the `?` propagates a truncated-stream error to the channel decoder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < out.length; i += DIM) {
    //   out.set(tuple(cbn, cb, lut, c), i);
    // }
    // ```
    for o in out.as_chunks_mut::<DIM>().0 {
        o.copy_from_slice(&tuple::<DIM>(cbn, cb, lut, &mut c)?);
    }
    // What:
    //     `r.set_position(c.pos);` stores the cache's bit position back into the caller's reader; `return Ok(());` succeeds.
    // Why:
    //     The next band's decoder continues from the bit after this run, so the position must not be lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // r.setPosition(c.pos);
    // ```
    r.set_position(c.pos);
    return Ok(());
}

/// What:
///     `decode_run_dequant<const DIM: usize>` is [`decode_run`] fused with dequantisation:
///     it decodes each tuple and writes `dequant(q) * gain` straight into the `f32` coefficient slice `out`,
///     using `signed = signed_powers()` for FULL entries and `small = SmallPow43` with `pow43` for the escape,
///     slow and sign-outside-window fallbacks.
///     `gain` is the band's scalefactor gain `2^(0.25 * (sf - 100))` computed by the caller;
///     `r` is the frame bit reader;
///     `out.len()` must be a multiple of `DIM`.
///     For a FULL entry without `ESC`,
///     the four or two lane values index `signed.quads` or `signed.pairs` and multiply by `gain`;
///     any other entry is decoded once by `tuple::<DIM>` and each integer passes through `small.dequant(pow43, q) * gain`.
///     The bit cache is written back to `r` at the end.
/// Why:
///     This is the hot path of AAC-LC spectral decoding:
///     a band is decoded and dequantised in one pass over the bitstream,
///     skipping the integer scratch buffer entirely.
///     Every float is the same value the two-pass path writes,
///     bit for bit (`fused_dequant_matches_two_pass`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeRunDequant<DIM extends 2 | 4>(
///   cbn: number, fb: FastBook, r: BitReader, out: Float32Array, gain: number,
///   small: SmallPow43, pow43: Float32Array,
/// ): void { /* one table load per tuple plus lane lookup */ }
/// ```
#[inline(always)]
pub fn decode_run_dequant<const DIM: usize>(
    cbn: u8,
    fb: &FastBook,
    r: &mut BitReader,
    out: &mut [f32],
    gain: f32,
    small: &SmallPow43,
    pow43: &[f32],
) -> Result<()> {
    // What:
    //     `cb`, `lut`, `c` are the metadata, fixed table and bit cache as in `decode_run`;
    //     `signed = signed_powers()` borrows the process-wide signed-lane power tables.
    // Why:
    //     The fused loop needs the lane-to-float tables for FULL entries and the bit cache for the stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cb = CODEBOOKS[cbn], lut = lutOf(fb), c = Cache.new(r), signed = signedPowers();
    // ```
    let cb = CODEBOOKS[cbn as usize];
    let lut = lut_of(fb);
    let mut c = Cache::new(r);
    let signed = signed_powers();
    // What:
    //     `for o in out.as_chunks_mut::<DIM>().0` walks each output chunk of `DIM` floats.
    //     `if c.valid < FAST_BITS { c.load(); }` refills the 64-bit window when needed;
    //     `let e = lut[(c.buf >> (64 - FAST_BITS)) as usize]` reads the table entry for the next 11 bits.
    // Why:
    //     This is the same table lookup as `tuple`, kept inline so the common FULL path skips building an integer tuple.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < out.length; i += DIM) {
    //   if (c.valid < FAST_BITS) c.load();
    //   const e = lut[Number(c.buf >> BigInt(64 - FAST_BITS))];
    //   /* fast or fallback */
    // }
    // ```
    for o in out.as_chunks_mut::<DIM>().0 {
        if c.valid < FAST_BITS {
            c.load();
        }
        let e = lut[(c.buf >> (64 - FAST_BITS)) as usize];
        // What:
        //     `if e & (KIND_MASK | ESC) == KIND_FULL` takes the fused fast path only for a FULL entry without the escape flag;
        //     the expression checks that both kind bits equal FULL and the escape bit is clear in one comparison.
        //     `c.consume(e & 31)?` advances past the codeword and signs.
        //     For `DIM == 4`, `table = &signed.quads` and the four output slots read
        //     `table[((e >> 8) & 15) as usize] * gain` at shifts 8, 12, 16 and 20;
        //     for `DIM == 2`, `table = &signed.pairs` and the two slots read `table[((e >> 8) & 255) as usize] * gain`
        //     at shifts 8 and 16. `continue;` moves to the next chunk.
        // Why:
        //     Four (or two) masks and table loads turn the packed entry straight into dequantised, gained floats,
        //     with no integer array and no call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((e & (KIND_MASK | ESC)) === KIND_FULL) {
        //   c.consume(e & 31);
        //   if (DIM === 4) o.set([quads[(e >>> 8) & 15] * gain, quads[(e >>> 12) & 15] * gain, quads[(e >>> 16) & 15] * gain, quads[(e >>> 20) & 15] * gain]);
        //   else o.set([pairs[(e >>> 8) & 255] * gain, pairs[(e >>> 16) & 255] * gain]);
        //   continue;
        // }
        // ```
        if e & (KIND_MASK | ESC) == KIND_FULL {
            c.consume(e & 31)?;
            if DIM == 4 {
                let table = &signed.quads;
                o[0] = table[((e >> 8) & 15) as usize] * gain;
                o[1] = table[((e >> 12) & 15) as usize] * gain;
                o[2] = table[((e >> 16) & 15) as usize] * gain;
                o[3] = table[((e >> 20) & 15) as usize] * gain;
            } else {
                let table = &signed.pairs;
                o[0] = table[((e >> 8) & 255) as usize] * gain;
                o[1] = table[((e >> 16) & 255) as usize] * gain;
            }
            continue;
        }
        // What:
        //     `let t = tuple::<DIM>(cbn, cb, lut, &mut c)?;` decodes a full integer tuple through the generic/fallback route
        //     (which reads escape values, extra sign bits, long codewords or reports a truncated stream);
        //     `for (x, &q) in o.iter_mut().zip(&t) { *x = small.dequant(pow43, q) * gain; }`
        //     dequantises each integer with `SmallPow43::dequant` and applies the band gain.
        // Why:
        //     Escapes can exceed the packed lane range and slow symbols are not in the table,
        //     so these rare tuples take the same `|q|^(4/3)` path the two-pass code uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = tuple<DIM>(cbn, cb, lut, c);
        // for (let k = 0; k < DIM; k++) o[k] = small.dequant(pow43, t[k]) * gain;
        // ```
        let t = tuple::<DIM>(cbn, cb, lut, &mut c)?;
        for (x, &q) in o.iter_mut().zip(&t) {
            *x = small.dequant(pow43, q) * gain;
        }
    }
    // What:
    //     `r.set_position(c.pos);` writes the cache position back; `return Ok(());` reports success.
    // Why:
    //     The caller decodes the next band from the bit position the cache reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // r.setPosition(c.pos);
    // ```
    r.set_position(c.pos);
    return Ok(());
}
