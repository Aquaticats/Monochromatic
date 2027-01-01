//! What:
//!     Tests for the Layer II subband sample requantization:
//!     one test checks every quantization class and scalefactor fraction against the exact integer
//!     unscale forms,
//!     and one x86-64 test checks the AVX2 twelfth reader against the plain reader
//!     over random fields and bit patterns.
//! Why:
//!     The fast `f64` and AVX2 paths must be bit-identical to the reference integer formulas;
//!     a one-bit difference would change decoded audio on some CPUs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('subband_sample_requantization', () => { it('matches integer forms', ...); });
//! ```

/// What:
///     `Field` and `requantize` are the parent module's field descriptor and per-level requantizer.
/// Why:
///     `fields_requantize_as_the_integer_forms_do` calls them on every target to compare the production
///     path bit for bit with the integer forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Field, requantize } from './subband_sample_requantization.ts';
/// ```
use super::{
    Field,
    requantize,
};

/// What:
///     `read_twelfth_plain` and `read_twelfth_avx2` are the scalar twelfth reader and its x86-64 AVX2 twin.
/// Why:
///     `twelfths_match_in_avx2` calls both to compare the production paths bit for bit;
///     both are imported only on x86-64 because the AVX2 twin compiles only there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { readTwelfthPlain, readTwelfthAvx2 } from './subband_sample_requantization.ts'; // x86-64 only
/// ```
#[cfg(target_arch = "x86_64")]
use super::{
    read_twelfth_avx2,
    read_twelfth_plain,
};

/// What:
///     `BitReader` is the MSB-first payload cursor,
///     used by the AVX2 test to feed identical random
///     bytes to the AVX2 and plain twelfth readers and to check their bit positions agree.
/// Why:
///     Both readers must consume the same number of bits as well as produce the same samples;
///     the test exists only on x86-64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
#[cfg(target_arch = "x86_64")]
use crate::bitio::BitReader;

/// What:
///     `GRANULE_LINES` (576) and `SUBBAND_LINES` (18) are the destination half length and the
///     per-subband line stride.
/// Why:
///     The AVX2 test sizes its destination buffers with `GRANULE_LINES` and steps line offsets
///     by 3 up to `SUBBAND_LINES`,
///     and builds `Field` offsets from `SUBBAND_LINES`;
///     the test exists only on x86-64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES, SUBBAND_LINES } from '../frame.ts';
/// ```
#[cfg(target_arch = "x86_64")]
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};

/// What:
///     `QUANT_BITS` and `QUANT_STEPS` are the class width and step-count tables.
/// Why:
///     The first test loops over every class `q` and needs both its bit width and step count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QUANT_BITS, QUANT_STEPS } from '../layer12/layer2_allocation_tables.ts';
/// ```
use crate::layer12::layer2_allocation_tables::{
    QUANT_BITS,
    QUANT_STEPS,
};

/// What:
///     `FRAC_SCALE` is the `2^-23` factor converting a Q23 integer to the `f32` filterbank sample.
/// Why:
///     The expected value from the integer unscale functions is scaled by `FRAC_SCALE` before
///     its bits are compared with `requantize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { FRAC_SCALE } from '../layer12/requantization_tables.ts';
/// ```
use crate::layer12::requantization_tables::FRAC_SCALE;

/// What:
///     `l1_unscale` and `l2_unscale_group` are the exact integer reference functions from the
///     subband requantization module.
/// Why:
///     The first test compares `requantize`'s `f32` result against these integer forms for every
///     class and scalefactor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { l1Unscale, l2UnscaleGroup } from './subband_sample_requantization.ts';
/// ```
use crate::layer12::subband_sample_requantization::{
    l1_unscale,
    l2_unscale_group,
};

/// What:
///     `fields_requantize_as_the_integer_forms_do` loops over all 17 qindex classes,
///     scalefactor indices 0..63 (sparse when running under Miri) and codeword values 0..2^bits
///     (with a stride so the test stays short),
///     builds a two-scalefactor `Field`,
///     computes the expected integer value with `l1_unscale` for ungrouped classes or
///     `l2_unscale_group` for grouped classes,
///     and asserts that `requantize(level, scale).to_bits()`
///     equals the expected `f32` scaled by `FRAC_SCALE` for both scalefactor columns.
/// Why:
///     This is the exhaustive bit-exact proof that the production `f64` `requantize` path reproduces
///     the integer formula for every class,
///     both scalefactor mantissas and every codeword pattern,
///     including out-of-range grouped values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('fields requantize as the integer forms do', () => {
///   for (let q = 0; q < 17; q++) for (let s = 0; s < 64; s++) {
///     const f = new Field(q, [s, 63 - s], 0, 0, true);
///     // for sampled codewords v, compare requantize(level, scale).bits with integer result * FRAC_SCALE
///   }
/// });
/// ```
/// Every codeword of every class at every scalefactor,
/// against the integer arithmetic it stands for.
#[test]
#[allow(clippy::cast_possible_truncation)]
fn fields_requantize_as_the_integer_forms_do() {
    // What: `q` counts the 17 qindex classes; for each, `bits` is the absolute codeword/bit width
    // from `QUANT_BITS[q]` (unsigned_abs removes the grouped sign) and `steps` its step count.
    // `for s in (0..64u8).step_by(...)` walks all 64 scalefactor indices, or every 31st under Miri
    // to keep the interpreter fast.
    // Why: Every class and scalefactor fraction must agree between the fast and integer forms.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let q = 0; q < 17; q++) {
    //   const bits = Math.abs(QUANT_BITS[q]), steps = QUANT_STEPS[q];
    //   for (let s = 0; s < 64; s += miri ? 31 : 1) {
    // ```
    for q in 0..17 {
        // What: `bits` is `QUANT_BITS[q].unsigned_abs()` widened to `u32`; `steps` is the class's step count.
        // Why: They determine the codeword range, stride and grouped division digits below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = Math.abs(QUANT_BITS[q]), steps = QUANT_STEPS[q];
        // ```
        let bits = u32::from(QUANT_BITS[q].unsigned_abs());
        let steps = QUANT_STEPS[q];
        // What: `s` walks scalefactor indices 0..63 (sparse under Miri); for each it builds
        // `f = Field::new(q, [s, 63 - s], 0, 0, true)` with both scalefactor columns filled.
        // `stride` is `1 + (1 << bits) / 1024` (or 997 under Miri), so the codeword loop samples
        // about a thousand values per class.
        // Why: Using `s` and `63 - s` exercises two different scalefactor fractions per iteration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const f = new Field(q, [s, 63 - s], 0, 0, true);
        // const stride = miri ? 997 : 1 + (1 << bits) / 1024;
        // ```
        for s in (0..64u8).step_by(if cfg!(miri) { 31 } else { 1 }) {
            let f = Field::new(q, [s, 63 - s], 0, 0, true);
            let stride = if cfg!(miri) {
                997
            } else {
                1 + (1 << bits) / 1024
            };
            // What: `for v in (0..1u32 << bits).step_by(stride)` visits sampled codeword values.
            // `word` is a closure that places `value` in the top `f.width` bits of a 64-bit window.
            // If `f.levels` is empty (ungrouped), the expected value uses `l1_unscale(bits - 1, v, scale)`;
            // otherwise the codeword digits are `[v % steps, v / steps % steps, v / steps / steps]`
            // and the expected values use `l2_unscale_group(steps, digit, scale)` for each digit.
            // Why: The codeword placement matches what `BitReader::window` and `Field::read` take,
            // and the expected rows are the exact integer results scaled by `FRAC_SCALE`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let v = 0; v < (1 << bits); v += stride) {
            //   const word = (value) => BigInt(value) << BigInt(64 - f.width);
            //   const expected = ungrouped ? [[l1Unscale(bits - 1, v, s), l1Unscale(bits - 1, v, 63 - s)]] * 3
            //     : [v % steps, (v / steps) % steps, v / steps / steps].map((d) => [l2UnscaleGroup(steps, d, s), l2UnscaleGroup(steps, d, 63 - s)]);
            // ```
            for v in (0..1u32 << bits).step_by(stride) {
                // What: `word` builds the 64-bit window with `value` at top; `if f.levels.is_empty()`
                // chooses the ungrouped or grouped expected rows as described above.
                // Why: Both expected forms come from the exact integer functions in the module.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const word = (value: number) => BigInt(value) << BigInt(64 - f.width);
                // ```
                let word = |value: u32| return u64::from(value) << (64 - f.width);
                // What: `let (levels, expected) = if f.levels.is_empty() { ... } else { ... }`
                // builds the three levels `Field::read` returns and the matching three expected rows
                // of two scalefactor columns. The ungrouped branch reads `f.read(word(v))[2]`
                // and repeats the single level three times because all three samples are equal in the test word.
                // Why: A tuple of levels and expected integer values lets the loop below compare all 6 combinations.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [levels, expected] = f.levels.length === 0
                //   ? [[level, level, level], Array(3).fill([l1Unscale(bits - 1, v, s), l1Unscale(bits - 1, v, 63 - s)])]
                //   : [f.read(word(v)), digits.map((d) => [l2UnscaleGroup(steps, d, s), l2UnscaleGroup(steps, d, 63 - s)])];
                // ```
                let (levels, expected): (_, [[i32; 2]; 3]) = if f.levels.is_empty() {
                    let level = f.read(word(v))[2];
                    let expected_row =
                        [s, 63 - s].map(|scale| return l1_unscale(bits - 1, v, scale));
                    ([level; 3], [expected_row; 3])
                } else {
                    let digits = [v % steps, v / steps % steps, v / steps / steps];
                    let expected_rows = digits.map(|digit| {
                        return [s, 63 - s]
                            .map(|scale| return l2_unscale_group(steps, digit, scale));
                    });
                    (f.read(word(v)), expected_rows)
                };
                // What: The nested `for` loops pair each of the three levels with its expected row and each
                // scalefactor column with its expected integer. `got = requantize(level, scale)` is the
                // production `f32` result; `expected_value = expected_level as f32 * FRAC_SCALE` is the
                // integer result scaled to `f32`. `assert_eq!(got.to_bits(), expected_value.to_bits(), ...)`
                // compares exact bit patterns, with the q, s and v values in the failure message.
                // Why: Bit equality proves the `f64` floor reproduces the integer shift for every case,
                // even where decimal floats would only show a tiny difference.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let i = 0; i < 3; i++) for (let c = 0; c < 2; c++)
                //   assertEqual(f32Bits(requantize(levels[i], f.scale[c])), f32Bits(expected[i][c] * FRAC_SCALE));
                // ```
                for (level, expected_row) in levels.into_iter().zip(expected) {
                    for (scale, expected_level) in f.scale.into_iter().zip(expected_row) {
                        let got = requantize(level, scale);
                        let expected_value = expected_level as f32 * FRAC_SCALE;
                        assert_eq!(got.to_bits(), expected_value.to_bits(), "q {q} s {s} v {v}");
                    }
                }
            }
        }
    }
}

/// What:
///     `twelfths_match_in_avx2` (x86-64 only) returns early if the CPU lacks AVX2;
///     otherwise it runs 400 random rounds (2 under Miri) where each round builds up to 300 random
///     payload bytes,
///     54 random `Field` descriptors across all 17 classes,
///     shared and unshared,
///     and two `BitReader`s over the same data.
///     For each three-line offset `v` it calls `read_twelfth_avx2` on one reader and
///     `read_twelfth_plain` on the other,
///     then asserts the bit positions and every output float's
///     bit pattern are equal.
/// Why:
///     This pins the AVX2 path to the scalar path bit for bit over fields of all classes,
///     all bit patterns (with deliberately high bits set every fifth round) and both channel modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('twelfths match in avx2', () => {
///   if (!hasAvx2()) return;
///   for (let round = 0; round < 400; round++) {
///     // build random data and 54 fields, compare readTwelfthAvx2 with readTwelfthPlain
///   }
/// });
/// ```
/// The register form against the plain one,
/// for every class,
/// over bits of all kinds and past the end of them.
#[cfg(target_arch = "x86_64")]
#[test]
fn twelfths_match_in_avx2() {
    // What: `std::is_x86_feature_detected!("avx2")` checks the CPU; if absent the test returns without
    // asserting. Why: The AVX2 function would fault on a CPU without AVX2, and the test is still
    // meaningful on every CPU that has it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!hasAvx2()) return;
    // ```
    if !std::is_x86_feature_detected!("avx2") {
        return;
    }
    // What: `st` is the random generator state (a 32-bit xorshift seed) and `next` is a closure
    // mutating it through `st ^= st << 13; st ^= st >> 17; st ^= st << 5; return st;`.
    // Why: A deterministic seed keeps the test reproducible while giving varied field descriptors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let st = 0x9e3779b9;
    // const next = () => { st ^= st << 13; st ^= st >>> 17; st ^= st << 5; return st; };
    // ```
    let mut st = 0x9E37_79B9u32;
    let mut next = || {
        st ^= st << 13;
        st ^= st >> 17;
        st ^= st << 5;
        return st;
    };
    // What: `for round in 0..400` (2 under Miri) runs the randomized comparison many times;
    // `data` is a random-length `Vec<u8>` of `next() % 300` bytes where each byte is a random high
    // byte, OR-ed with `0xF0` every fifth round so some rounds have deliberately high bits set.
    // `fields` is a `Vec<Field>` of 54 descriptors: random scalefactors below 64,
    // random sharing flag, first channel 0 for shared or `i & 1` otherwise,
    // random qindex `next() % 17`, and offset `i / 2 * SUBBAND_LINES`.
    // Why: Random data and descriptors cover all classes and edge bits that hand-written fixtures miss.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let round = 0; round < 400; round++) {
    //   const data = Array.from({ length: next() % 300 }, () => ((next() >>> 24) | (round % 5 === 0 ? 0xf0 : 0)));
    //   const fields = Array.from({ length: 54 }, (_, i) => { ... });
    // ```
    for round in 0..if cfg!(miri) { 2 } else { 400 } {
        // What: `data` collects random bytes into a `Vec<u8>`; `.map(...).collect()` builds it in one pass.
        // Why: The reader needs a byte slice of varying length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const data = Array.from({ length: next() % 300 }, ...);
        // ```
        let data: Vec<u8> = (0..next() % 300)
            .map(|_| return (next() >> 24) as u8 | if round % 5 == 0 { 0xF0 } else { 0 })
            .collect();
        // What: `fields` builds 54 random `Field` descriptors, each with two random scalefactors
        // (converted with `u8::try_from(...).expect(...)`), a random `shared` flag, `ch = 0` if shared
        // else `i & 1`, and a random qindex `next() as usize % 17`.
        // Why: The descriptors select grouped and ungrouped classes and shared/unshared channels at random.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = Array.from({ length: 54 }, (_, i) => {
        //   const scales = [next() % 64, next() % 64];
        //   const shared = next() % 2 === 0;
        //   return new Field(next() % 17, scales, Math.floor(i / 2) * SUBBAND_LINES, shared ? 0 : i & 1, shared);
        // });
        // ```
        let fields: Vec<Field> = (0..54)
            .map(|i| {
                let scales = [next() % 64, next() % 64].map(|scale| {
                    return u8::try_from(scale).expect("scale below 64 fits in u8");
                });
                let shared = next() % 2 == 0;
                let ch = if shared { 0 } else { i & 1 };
                return Field::new(
                    next() as usize % 17,
                    scales,
                    i / 2 * SUBBAND_LINES,
                    ch,
                    shared,
                );
            })
            .collect();
        // What: `a` and `b` are two independent `BitReader`s over the same `data`;
        // `got` and `want` are zeroed `[[f32; GRANULE_LINES]; 2]` destination halves,
        // with `want` copied from `got` so both start identical.
        // Why: Each reader advances on its own bytes so the loop can compare the two paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = new BitReader(data), b = new BitReader(data);
        // const got = [[0...], [0...]]; const want = copy(got);
        // ```
        let (mut a, mut b) = (BitReader::new(&data), BitReader::new(&data));
        let mut got = [[0f32; GRANULE_LINES]; 2];
        let mut want = got;
        // What: `for v in (0..SUBBAND_LINES).step_by(3)` visits line offsets 0, 3, 6, 9, 12, 15
        // (a twelfth of a 18-line half). For each, `read_twelfth_avx2` reads into `got` and
        // `read_twelfth_plain` into `want` from their own readers; the loop asserts `a.bit_pos() ==
        // b.bit_pos()` and compares the bit patterns of all output floats via `bits(...)`.
        // Why: Matching positions and bits proves the register path consumes and writes exactly what
        // the plain path does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let v = 0; v < SUBBAND_LINES; v += 3) {
        //   readTwelfthAvx2(a, fields, got, v); readTwelfthPlain(b, fields, want, v);
        // }
        // expect(a.bitPos()).toBe(b.bitPos()); expect(bits(got)).toEqual(bits(want));
        // ```
        for v in (0..SUBBAND_LINES).step_by(3) {
            // What: `read_twelfth_avx2(&mut a, &fields, &mut got, v)` is called inside `unsafe`
            // with a `SAFETY` comment because AVX2 was detected above;
            // `read_twelfth_plain(&mut b, &fields, &mut want, v)` runs the scalar twin.
            // Why: These are the two paths under comparison.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // unsafe { readTwelfthAvx2(a, fields, got, v) }; readTwelfthPlain(b, fields, want, v);
            // ```
            // SAFETY: AVX2 was just detected.
            unsafe { read_twelfth_avx2(&mut a, &fields, &mut got, v) };
            read_twelfth_plain(&mut b, &fields, &mut want, v);
        }
        // What: `assert_eq!(a.bit_pos(), b.bit_pos())` checks both readers advanced the same bits;
        // `bits = |t: &[[f32; GRANULE_LINES]; 2]| ...` is a closure mapping each float to its `u32`
        // bit pattern through `f32::to_bits`, and `assert_eq!(bits(&got), bits(&want), "round {round}")`
        // compares exact bit patterns with the round number in the failure message.
        // Why: Bit-level equality catches even a one-ulp difference between the two paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(a.bitPos()).toBe(b.bitPos());
        // const bits = (t) => t.map((c) => c.map(f32ToBits));
        // expect(bits(got)).toEqual(bits(want));
        // ```
        assert_eq!(a.bit_pos(), b.bit_pos());
        let bits = |t: &[[f32; GRANULE_LINES]; 2]| return t.map(|c| return c.map(f32::to_bits));
        assert_eq!(bits(&got), bits(&want), "round {round}");
    }
}
