//! Inputs and comparisons shared by the SIMD oracle tests.
//!
//! What:
//!     This test-only module builds hostile sample values for comparing the scalar and vector decode kernels,
//!     checks whether two floats are bit-identical,
//!     and returns the signed zero that multiplies a coefficient to `-0.0`.
//!     Example:
//!     `hostile(0, 0)` and `hostile(0, 1)` give two different deterministic values,
//!     some of which are signed zeros,
//!     denormals,
//!     the edges of the finite range,
//!     infinities or NaN.
//! Why:
//!     The kernel oracle tests must agree on ordinary audio and on every edge case where floating-point arithmetic can
//!     differ by a sign of zero or a NaN payload;
//!     generating those cases from a seed keeps each test reproducible without huge fixture tables.
//! Gotcha:
//!     `hostile` never claims to be a uniform random generator;
//!     it is a small deterministic mixer chosen to hit the listed categories.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function hostile(seed: number, i: number): number;
//! export function same(a: number, b: number): boolean;
//! export function negativeZeroTimes(c: number): number;
//! ```

/// Inputs a decoder can be fed when the stream is hostile:
/// signed zeros,
/// denormals,
/// the edges of the finite range,
/// infinities and NaN,
/// between ordinary values at magnitudes from 1e-30 to 1e+8.
///
/// What:
///     `fn hostile(seed, i) -> f32` mixes `seed` and index `i` with wrapping integer arithmetic and bit shifts,
///     then picks one of several categories of `f32` value from the mixed state.
///     `seed` chooses a test stream and `i` chooses the sample within it;
///     `u32` is used for the bit mixing because the shifts and wrapping multiplies are defined on 32-bit words,
///     and `usize` is used for `i` because callers walk arrays by index.
///     Example:
///     an arm returning `f32::MIN_POSITIVE` gives the smallest normal positive float,
///     while a later arm builds a bit pattern with an exponent from 27 to 156,
///     covering magnitudes from roughly `1e-30` to `1e+8`.
/// Why:
///     Comparing two kernels on ordinary music values misses sign-of-zero and NaN differences;
///     one shared generator feeds both the scalar reference and the vector twin with the same hostile inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostile(seed: number, i: number): number {
///   let st = Math.imul(seed, 2654435761) + Math.imul(i, 40503);
///   st ^= st >>> 13; st = Math.imul(st, 0x5bd1e995); st ^= st >>> 15;
///   // choose a float from signed zeros, denormals, range edges, infinities, NaN, or ordinary values
///   return value;
/// }
/// ```
pub fn hostile(
    seed: u32,
    i: usize,
) -> f32 {
    // What: mix the seed and sample index into a 32-bit state with wrapping arithmetic and an xorshift step.
    // Why: every index gets a deterministic but irregular state without a table.
    // Gotcha: `wrapping_mul` and `wrapping_add` keep the arithmetic defined on overflow instead of panicking in debug builds.
    let mut st = seed
        .wrapping_mul(2_654_435_761)
        .wrapping_add(i as u32 * 40_503);
    // What: apply the first xorshift mixing step.
    // Why: shifting and XORing spreads bits into the lower positions used by the match below.
    st ^= st >> 13;
    st = st.wrapping_mul(0x5bd1_e995);
    // What: apply the second xorshift mixing step.
    // Why: the final state needs enough spread to reach every category arm evenly.
    st ^= st >> 15;
    // What: choose the sign as +1.0 or -1.0 from the state's lowest bit.
    // Why: half the values should exercise negative signs and signed zeros.
    let sign = if st & 1 == 0 { 1.0 } else { -1.0 };
    // What: pick one value category from the state modulo 20.
    // Why: each arm feeds a distinct floating-point edge case to the kernel under test.
    match st % 20 {
        // What: return negative zero.
        // Why: the sign of zero can change through multiplication and addition.
        0 => return -0.0,
        // What: return positive zero.
        // Why: the control pair to `-0.0` checks sign-bit handling.
        1 => return 0.0,
        // What: return the sign times a float built from the state's upper bits.
        // Why: this produces arbitrary bit patterns including denormals and extremes.
        2 => return sign * f32::from_bits(st >> 9),
        // What: return the sign times the smallest positive normal float.
        // Why: denormal and minimum-normal boundaries often behave differently in vector code.
        3 => return sign * f32::MIN_POSITIVE,
        // What: return the sign times 3.0e38, near the top of the finite range.
        // Why: large finite values test scaling overflow and underflow.
        4 => return sign * 3.0e38,
        // What: return the sign times the largest finite float.
        // Why: multiplication by a band scale can overflow this value.
        5 => return sign * f32::MAX,
        // What: on some seeds, return signed infinity.
        // Why: infinity tests propagation and the output-bound check.
        6 if seed % 8 == 0 => return sign * f32::INFINITY,
        // What: on another seed class, return NaN.
        // Why: NaN must propagate as NaN and be recognized as out of bounds by the decoder.
        7 if seed % 8 == 1 => return f32::NAN,
        // What: build a finite ordinary float by keeping the sign, mantissa and an exponent in the middle range.
        // Why: most arm values should look like audio magnitudes rather than only extremes.
        _ => return f32::from_bits((st & 0x807f_ffff) | (((st >> 23) % 130 + 27) << 23)),
    }
}

/// Bit-identical,
/// except that two NaNs match whatever their payloads.
///
/// What:
///     `fn same(a, b) -> bool` returns true when two `f32` values have the same bits,
///     or when both are NaN even if their payload bits differ.
///     `f32` is the decoder's sample precision;
///     its sibling `f64` would compare wider values the decoder does not use.
/// Why:
///     Vector and scalar kernels can produce NaNs with different payloads while both mean "not a number";
///     the oracle tests should accept those while requiring exact bits for every finite value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function same(a: number, b: number): boolean {
///   return Object.is(a, b) || (Number.isNaN(a) && Number.isNaN(b));
/// }
/// ```
pub fn same(
    a: f32,
    b: f32,
) -> bool {
    // What: compare the raw bit patterns, or accept when both values are NaN.
    // Why: finite values and signed zeros must match exactly, while NaN payloads are not meaningful.
    return a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
}

/// The signed zero whose product with `c` is `-0.0`:
/// a sum of such products is `+0.0` from a `+0.0` start and `-0.0` from a `-0.0` start.
///
/// What:
///     `fn negative_zero_times(c) -> f32` returns `0.0` when `c` is negative and `-0.0` otherwise.
///     `f32` is used because the product is a sample line value;
///     its sibling `f64` is not the spectrum element type.
/// Why:
///     Some kernels add products starting from a fixed zero;
///     a test uses this sign choice to check whether the accumulator's starting zero affects the result's zero sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function negativeZeroTimes(c: number): number { return Math.sign(c) < 0 ? 0 : -0; }
/// ```
pub fn negative_zero_times(c: f32) -> f32 {
    // What: check whether the coefficient `c` is negative.
    // Why: multiplying a negative value by +0.0 gives -0.0, while multiplying a positive value by -0.0 gives -0.0.
    if c.is_sign_negative() {
        // What: return +0.0 so a negative `c` times it yields -0.0.
        // Why: the product should have a negative zero sign.
        return 0.0;
    } else {
        // What: return -0.0 so a positive `c` times it also yields -0.0.
        // Why: the other sign combination matches here.
        return -0.0;
    }
}
