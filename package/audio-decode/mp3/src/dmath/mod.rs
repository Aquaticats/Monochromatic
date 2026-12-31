// Monochromatic: compile encoder-only math for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) only.
//! What:
//!     Deterministic maths functions copied from the Rust `libm` crate,
//!     version 0.2.16,
//!     which ported them from musl and FreeBSD's msun:
//!     `pow`,
//!     `sin`,
//!     `cos` and the helpers they need,
//!     plus encoder-only `exp`,
//!     `log`,
//!     `asinh`,
//!     `sinh`,
//!     `atanf`
//!     and the `f32` variants that exist only for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//! Why:
//!     A computer's built-in `powf`,
//!     `sin` and `cos` call the platform maths library,
//!     and two platforms can disagree in the last bit of the result.
//!     An MP3 encoder turns such a difference into different quantization decisions and a different file;
//!     the decoder's callers need the same rounding too:
//!     `powers.rs` builds its tables with `Det::dpowf`,
//!     `decode/requantize.rs` uses `2f64.dpowf` as its fallback
//!     and test reference,
//!     and `decode/imdct.rs`,
//!     `decode/synthesis.rs` and `decode/stereo.rs` call `Det::dcos`/`Det::dsin` for their table constants.
//!     Together they give the same samples on every computer so a song measures the same everywhere.
//!     These implementations use only IEEE 754 operations whose rounding every target rules the same way,
//!     and they live here so the crate has no runtime dependency and a `libm` update cannot change its output.
//!     A worked example:
//!     `2.dpowf(4.0 / 3.0)` is about `2.5198420997897464` (level 2's requantized amplitude);
//!     the system's `2f64.powf(4.0 / 3.0)` may be one unit in the last place different on another CPU,
//!     which would change the song's samples there by one 24-bit step.
//!     In the decoder these functions are called only while building the tables
//!     (`powers.rs` uses `dpowf`),
//!     never per audio frame,
//!     so their speed does not matter to playback;
//!     keeping them plain and exact is the point.
//!
//!     The functions are copied from
//!     <https://github.com/rust-lang/compiler-builtins>, which ported them from
//!     musl and FreeBSD's msun.
//!     [LICENSES/MIT.txt](../../LICENSES/MIT.txt) is their licence;
//!     each file keeps its own FreeBSD origin notice.
//!
//!     Changed from the original:
//!     the tests and the x87 paths are gone,
//!     table lookups are always bounds checked,
//!     and `sin` and `cos` do not reduce arguments beyond about 1.6 million (`f64`)
//!     or 4.2e8 (`f32`): the decoder only passes table angles, none above a few thousand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pow(x: number, y: number): number;
//! export function sin(x: number): number;
//! export function cos(x: number): number;
//! interface Det { dpowf(y: number): number; dcos(): number; dsin(): number; }
//! ```

/// What:
///     `force_eval!` expands to `std::hint::black_box(expression)`:
///     the expression is computed and its value passed through an opaque identity
///     function so the compiler cannot delete it as unused.
///     `macro_rules!` is Rust's compile-time text template (its siblings are a function
///     and a generic;
///     it is used here because it can accept any expression without naming its type).
/// Why:
///     The original C code calls `FORCE_EVAL` to make sure a computation such as `x / 2^120` really happens,
///     so a subnormal input still raises an inexact or underflow flag;
///     the compiler would otherwise drop an unused floating-point operation.
///     Floating-point flags are not observed in this decoder,
///     but keeping the evaluation preserves the exact arithmetic path the pinned-bit hash was recorded from.
/// Gotcha:
///     A macro expands where it is written;
///     it is not a function call and has no type of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forceEval(x: number): number { return blackBox(x); }
/// ```
macro_rules! force_eval {
    ($e:expr) => {
        std::hint::black_box($e)
    };
}

/// What:
///     `i!` expands to `array[index]` with no bounds check removed:
///     the macro exists only so the copied C code's `i!(BP, k)` table lookups read much like the original `bp[k]`.
///     `macro_rules!` is a compile-time text template,
///     not a runtime function.
/// Why:
///     The table constants are small fixed arrays and the indices are in range;
///     a plain indexing expression would already do the job,
///     and keeping the macro makes every lookup in `pow.rs` and `powf.rs` visibly bounds-checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: array[index] (throws RangeError if out of bounds in a checked wrapper).
/// ```
macro_rules! i {
    ($array:expr, $index:expr) => {
        $array[$index]
    };
}

/// What:
///     `asinh` is the module implementing inverse hyperbolic sine,
///     compiled only for tests.
/// Why:
///     The upstream pinned-bits test hashes the complete original library,
///     including this function;
///     the decoder itself never calls it,
///     so it is left out of release builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { asinh } from './asinh.ts';
/// ```
#[cfg(test)]
mod asinh;
/// What:
///     `atanf` is the module implementing single-precision arctangent,
///     compiled only for tests.
/// Why:
///     It is part of the upstream pinned-bits coverage and the decoder never needs it,
///     so it is kept out of release builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { atanf } from './atanf.ts';
/// ```
#[cfg(test)]
mod atanf;
/// What:
///     `cos` is the module implementing double-precision cosine.
/// Why:
///     It builds the cosine tables the decoder uses to compare samples across platforms,
///     and calls the shared `k_cos` and `rem_pio2` helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { cos } from './cos.ts';
/// ```
mod cos;
/// What:
///     `cosf` is the module implementing single-precision cosine,
///     compiled only for tests.
/// Why:
///     It is part of the upstream pinned-bits coverage;
///     the decoder computes angles in `f64` and casts once,
///     so no release code calls the `f32` version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { cosf } from './cosf.ts';
/// ```
#[cfg(test)]
mod cosf;
/// What:
///     `exp` is the module implementing double-precision `e^x`,
///     compiled only for tests.
/// Why:
///     Only the tests and the encoder path exercised by the pinned-bit hash need it;
///     the decoder's powers go through `pow`,
///     not `exp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { exp } from './exp.ts';
/// ```
#[cfg(test)]
mod exp;
/// What:
///     `expf` is the module implementing single-precision `e^x`,
///     compiled only for tests.
/// Why:
///     It is part of the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) and unused by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { expf } from './expf.ts';
/// ```
#[cfg(test)]
mod expf;
/// What:
///     `expm1` is the module implementing `e^x - 1` accurately near zero,
///     compiled only for tests.
/// Why:
///     It is hashed by the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) and unused by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { expm1 } from './expm1.ts';
/// ```
#[cfg(test)]
mod expm1;
/// What:
///     `k_cos` is the module implementing the short-interval cosine polynomial for `[-pi/4, pi/4]`.
/// Why:
///     `cos` uses it after reducing the angle to that small interval,
///     and `sin` uses it when the reduction lands an odd quarter-turn away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { k_cos } from './k_cos.ts';
/// ```
mod k_cos;
/// What:
///     `k_cosf` is the module implementing the single-precision short-interval cosine polynomial,
///     compiled only for tests.
/// Why:
///     It belongs to the pinned-bits coverage and is not used by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { k_cosf } from './k_cosf.ts';
/// ```
#[cfg(test)]
mod k_cosf;
/// What:
///     `k_sin` is the module implementing the short-interval sine polynomial for `[-pi/4, pi/4]`.
/// Why:
///     `sin` and `cos` reduce every angle into that interval and call this kernel to get the last bits of precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { k_sin } from './k_sin.ts';
/// ```
mod k_sin;
/// What:
///     `k_sinf` is the module implementing the single-precision short-interval sine polynomial,
///     compiled only for tests.
/// Why:
///     It is part of the pinned-bits coverage and is not used by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { k_sinf } from './k_sinf.ts';
/// ```
#[cfg(test)]
mod k_sinf;
/// What:
///     `log` is the module implementing the natural logarithm,
///     compiled only for tests.
/// Why:
///     It is hashed by the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) and not needed by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { log } from './log.ts';
/// ```
#[cfg(test)]
mod log;
/// What:
///     `log1p` is the module implementing `ln(1 + x)` accurately near zero,
///     compiled only for tests.
/// Why:
///     It belongs to the pinned-bits coverage and is not used by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { log1p } from './log1p.ts';
/// ```
#[cfg(test)]
mod log1p;
/// What:
///     `log2f` is the module implementing single-precision base-2 logarithm,
///     compiled only for tests.
/// Why:
///     It is hashed by the pinned-bits test and not used by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { log2f } from './log2f.ts';
/// ```
#[cfg(test)]
mod log2f;
/// What:
///     `pow` is the module implementing double-precision `x^y`,
///     the one maths function the decoder calls for real,
///     through `Det::dpowf`.
/// Why:
///     `powers.rs` builds the `level^(4/3)` and `2^(n/16)` tables with it,
///     so every machine rounds the same amplitudes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { pow } from './pow.ts';
/// ```
mod pow;
/// What:
///     `powf` is the module implementing single-precision `x^y`,
///     compiled only for tests.
/// Why:
///     It is part of the pinned-bits coverage;
///     the decoder's table builder uses the `f64` power.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { powf } from './powf.ts';
/// ```
#[cfg(test)]
mod powf;
/// What:
///     `rem_pio2` is the module implementing the reduction of a double-precision angle modulo pi/2,
///     returning the quadrant and the remainder in two parts.
/// Why:
///     `sin` and `cos` must reduce large angles without losing the low bits before evaluating their short polynomials;
///     the two-part remainder keeps about 100 bits of precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { rem_pio2 } from './rem_pio2.ts';
/// ```
mod rem_pio2;
/// What:
///     `rem_pio2f` is the module implementing single-precision angle reduction modulo pi/2,
///     compiled only for tests.
/// Why:
///     It belongs to the pinned-bits coverage and is not used by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { rem_pio2f } from './rem_pio2f.ts';
/// ```
#[cfg(test)]
mod rem_pio2f;
/// What:
///     `sin` is the module implementing double-precision sine.
/// Why:
///     It is the partner of `cos` for the deterministic trig functions the tables need,
///     built on `k_sin`,
///     `k_cos` and `rem_pio2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sin } from './sin.ts';
/// ```
mod sin;
/// What:
///     `sinf` is the module implementing single-precision sine,
///     compiled only for tests.
/// Why:
///     It is part of the pinned-bits coverage and not used by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sinf } from './sinf.ts';
/// ```
#[cfg(test)]
mod sinf;
/// What:
///     `sinh` is the module implementing the hyperbolic sine,
///     compiled only for tests.
/// Why:
///     It is hashed by the pinned-bits test and not used by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sinh } from './sinh.ts';
/// ```
#[cfg(test)]
mod sinh;

/// What:
///     The test-only imports of the remaining fifteen functions:
///     `asinh`,
///     `atanf`,
///     `cosf`,
///     `exp`,
///     `expf`,
///     `expm1`,
///     `k_cosf`,
///     `k_sinf`,
///     `log`,
///     `log1p`,
///     `log2f`,
///     `powf`,
///     `rem_pio2f`,
///     `sinf` and `sinh`.
/// Why:
///     The upstream pinned-bits test hashes all of them,
///     but no release code calls them,
///     so they are imported only under `#[cfg(test)]` and left out of the shipped library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only imports:
/// // import { asinh } from './asinh.ts'; ...
/// ```
// The upstream pinned-bits test exercises the complete original math library.
#[cfg(test)]
use self::{
    asinh::asinh,
    atanf::atanf,
    cosf::cosf,
    exp::exp,
    expf::expf,
    expm1::expm1,
    k_cosf::k_cosf,
    k_sinf::k_sinf,
    log::log,
    log1p::log1p,
    log2f::log2f,
    powf::powf,
    rem_pio2f::rem_pio2f,
    sinf::sinf,
    sinh::sinh,
};
/// What:
///     The six production imports from the submodules:
///     `cos`,
///     `k_cos`,
///     `k_sin`,
///     `pow`,
///     `rem_pio2` and `sin`,
///     brought into this file's namespace so the trait implementation below can name them without full paths.
/// Why:
///     The `Det` methods simply forward to these functions;
///     short names keep the forwarding lines readable and let the module control which helpers are exported by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cos } from './cos.ts';
/// import { k_cos } from './k_cos.ts';
/// // ... and the other four
/// ```
use self::{
    cos::cos,
    k_cos::k_cos,
    k_sin::k_sin,
    pow::pow,
    rem_pio2::rem_pio2,
    sin::sin,
};

/// What:
///     `Det` is the trait that gives the same maths functions to both float widths as methods:
///     `dpowf(x, y)` computes `x^y`,
///     `dcos()` and `dsin()` compute the cosine and sine,
///     and the test-only `dexp()` computes `e^x`.
///     A trait here is a set of method signatures a type can implement (like a TypeScript interface with methods);
///     it is used because `f64` and `f32` are built-in types that cannot gain inherent methods from this crate,
///     but both can implement our trait.
/// Why:
///     One `Det` implementation line per type (`det!(f64, ...)` and the test-only `f32`)
///     means callers write `x.dpowf(y)` without choosing the module function name,
///     and the names line up with the reference library's `pow`/`sin`/`cos`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Det {
///   dpowf(y: number): number;
///   dcos(): number;
///   dsin(): number;
/// }
/// ```
pub(crate) trait Det {
    /// What:
    ///     `dpowf` computes `self` raised to the power `y` with the deterministic algorithm.
    /// Why:
    ///     `powers.rs` builds its tables with it and `decode/requantize.rs` uses it as a reference,
    ///     so the last bit must not depend on the platform's maths library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dpowf(y: number): number;
    /// ```
    fn dpowf(
        self,
        y: Self,
    ) -> Self;
    /// What:
    ///     `dexp` computes `e^self`,
    ///     compiled only for the pinned-bits test.
    /// Why:
    ///     The upstream hash covers `exp` as well as the production functions,
    ///     so the test needs the same method shape on the `f32` type too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dexp(): number;
    /// ```
    #[cfg(test)]
    fn dexp(self) -> Self;
    /// What:
    ///     `dcos` computes the cosine of `self` in radians.
    /// Why:
    ///     `decode/imdct.rs`,
    ///     `decode/synthesis.rs` and `decode/stereo.rs` call it to build
    ///     table constants that must round the same on every platform.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dcos(): number;
    /// ```
    fn dcos(self) -> Self;
    /// What:
    ///     `dsin` computes the sine of `self` in radians.
    /// Why:
    ///     Together with `dcos` it gives the deterministic trig pair used for twiddle tables.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dsin(): number;
    /// ```
    fn dsin(self) -> Self;
}

/// What:
///     `det!` generates the `impl Det for $t` block for one float type:
///     `$t` is `f64` or `f32`,
///     and `$pow`,
///     `$exp`,
///     `$cos`,
///     `$sin` are the module functions of that width to forward each method to.
///     `macro_rules!` is a compile-time template (its siblings are code repeated by hand or a generic function;
///     macros are used because the module function names differ per type).
/// Why:
///     The `f64` and `f32` implementations are identical except for the type and the function names,
///     so one template keeps them from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function det(type: ..., pow: ..., exp: ..., cos: ..., sin: ...): void { /* define methods */ }
/// ```
macro_rules! det {
    ($t:ty, $pow:ident, $exp:ident, $cos:ident, $sin:ident) => {
        impl Det for $t {
            fn dpowf(
                self,
                y: $t,
            ) -> $t {
                return $pow(self, y);
            }
            #[cfg(test)]
            fn dexp(self) -> $t {
                return $exp(self);
            }
            fn dcos(self) -> $t {
                return $cos(self);
            }
            fn dsin(self) -> $t {
                return $sin(self);
            }
        }
    };
}

// What:
//     `det!(f64, pow, exp, cos, sin)` implements `Det` for the production 64-bit float
//     with the double-precision functions.
// Why:
//     `powers.rs`, `decode/requantize.rs`, `decode/imdct.rs`, `decode/synthesis.rs` and
//     `decode/stereo.rs` do their calculations in `f64`;
//     this single line attaches `pow`, `sin` and `cos` as methods to every `f64` value.
//
// In TS you'd write (pseudocode):
// ```ts
// Object.assign(Number.prototype, { dpowf, dcos, dsin }); // not how TS extends built-ins, but the idea
// ```
det!(f64, pow, exp, cos, sin);
// What:
//     `det!(f32, powf, expf, cosf, sinf)` implements `Det` for the 32-bit float,
//     compiled only for the pinned-bits test.
// Why:
//     The upstream test hashes the single-precision functions with the same method calls;
//     the decoder never uses `f32` `Det` in release builds.
//
// In TS you'd write (pseudocode):
// ```ts
// // test-only: Object.assign for f32 methods
// ```
#[cfg(test)]
det!(f32, powf, expf, cosf, sinf);

/// What:
///     `out_of_range` reports that `sin`,
///     `cos` or their single-precision helpers were given an angle too large to reduce:
///     it asserts in debug builds and returns a quadrant of 0 with two NaN parts in release builds.
///     The tuple `(i32, f64, f64)` holds the quadrant (a 32-bit signed integer,
///     siblings `u32`,
///     `i64`) and the two-part remainder (two 64-bit floats,
///     siblings `f32`).
/// Why:
///     Argument reduction is only built for angles below about 1.6 million radians (`f64`);
///     the decoder only passes table angles of a few thousand,
///     so this path is unreachable
///     for real streams.
///     Returning NaN rather than pretending to reduce keeps a caller's
///     output visibly invalid instead of silently wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outOfRange(): [number, number, number] {
///   console.assert(false, 'sin/cos argument out of range');
///   return [0, NaN, NaN];
/// }
/// ```
fn out_of_range() -> (i32, f64, f64) {
    // What:     `debug_assert!(false, ...)` panics in debug builds to flag the caller's bug;
    //           in release builds it compiles away.
    // Why:      A test hitting this path should fail loudly, while a malformed frame in a
    //           release player should not crash the process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (DEBUG) throw new Error('sin/cos argument out of range');
    // ```
    debug_assert!(false, "sin/cos argument out of range");
    // What:     `f64::NAN` is the IEEE 754 not-a-number value, made with raw bits;
    //           returning `(0, NAN, NAN)` makes the caller's `k_sin`/`k_cos` return NaN.
    // Why:      NaN propagates through the polynomial and marks the result as invalid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [0, NaN, NaN];
    // ```
    return (0, f64::NAN, f64::NAN);
}

/// What:
///     `sqrt` computes the non-negative square root of a 64-bit float by calling the processor's `f64::sqrt`.
/// Why:
///     IEEE 754 requires square root to be correctly rounded on every target,
///     so the hardware instruction is already bit-identical everywhere and no polynomial is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sqrt(x: number): number { return Math.sqrt(x); }
/// ```
fn sqrt(x: f64) -> f64 {
    // What:     `x.sqrt()` is Rust's built-in 64-bit square root, which lowers to the
    //           correctly rounded IEEE 754 square-root instruction.
    // Why:      Exact rounding is guaranteed, so a table built with it matches any other CPU.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.sqrt(x);
    // ```
    return x.sqrt();
}
/// What:
///     `sqrtf` is the 32-bit square root used by the test-only single-precision functions.
/// Why:
///     `powf` and the hyperbolic helpers call it;
///     keeping the `f32` version separate from
///     `sqrt` preserves the original C code's single-precision path used by the pinned-bit hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sqrtf(x: number): number { return Math.fround(Math.sqrt(x)); }
/// ```
#[cfg(test)]
fn sqrtf(x: f32) -> f32 {
    // What:     `f32::sqrt` is the correctly rounded single-precision square root.
    // Why:      The single-precision algorithms call it and expect an `f32` result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.fround(Math.sqrt(x));
    // ```
    return x.sqrt();
}
/// What:
///     `fabs` returns the absolute value of a 64-bit float by calling `f64::abs`.
/// Why:
///     Clearing the sign bit is exact on every IEEE 754 target,
///     so the built-in is both correct everywhere and free of branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fabs(x: number): number { return Math.abs(x); }
/// ```
fn fabs(x: f64) -> f64 {
    // What:     `x.abs()` clears the sign bit (or returns NaN with the sign unchanged).
    // Why:      The power and hyperbolic algorithms need `|x|` for their magnitude argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.abs(x);
    // ```
    return x.abs();
}
/// What:
///     `fabsf` is the 32-bit absolute value used by test-only single-precision functions.
/// Why:
///     It mirrors the original `fabsf` for the pinned-bits test;
///     no release code calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fabsf(x: number): number { return Math.abs(x); }
/// ```
#[cfg(test)]
fn fabsf(x: f32) -> f32 {
    // What:     `f32::abs` clears the sign bit of a single-precision float.
    // Why:      The test-only single-precision power needs the magnitude it computes on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.abs(x);
    // ```
    return x.abs();
}

/// What:
///     `scalbn(x, n)` computes `x * 2^n` for a 64-bit float `x` and a 32-bit signed integer `n`,
///     scaling in two safe steps so intermediate powers never overflow
///     for exponents near the limit.
/// Why:
///     `exp` and `pow` reduce their argument to a small interval and scale the result back by a power of two;
///     doing it by exponent bits (rather than `x * 2.0f64.powi(n)`)
///     keeps the result correctly rounded through subnormal and near-overflow cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scalbn(x: number, n: number): number {
///   // multiply by 2^n without forming 2**n yourself for extreme n
/// }
/// ```
fn scalbn(
    mut x: f64,
    mut n: i32,
) -> f64 {
    // What:     `top` is the float `2^1023` (bit pattern 0x7FE0000000000000) and `low`
    //           is `2^-1022 * 2^53` (bit pattern 0x0360000000000000), read from raw bits
    //           because neither is a convenient decimal literal.
    // Why:      Multiplying by these two constants moves `n` toward 0 without creating an
    //           intermediate infinity (and the second keeps subnormal targets representable).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = 2 ** 1023;
    // const low = 2 ** -1022 * 2 ** 53;
    // ```
    let top = f64::from_bits(0x7fe0_0000_0000_0000); // 2^1023
    let low = f64::from_bits(0x0360_0000_0000_0000); // 2^-1022 * 2^53
    // What:     `for _ in 0..2` runs the adjust loop at most twice, because one adjustment
    //           brings any `i32` exponent into a range the final multiply can encode.
    // Why:      `n` can be as low as about -1074 after a reduction, and two steps cover both
    //           the `> 1023` and `< -1022` ends without a while loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let step = 0; step < 2; step++) { ... }
    // ```
    for _ in 0..2 {
        // What:     When `n` exceeds 1023, multiply by `2^1023` and subtract 1023 from `n`;
        //           when below -1022, multiply by the small constant and add `1022 - 53` back.
        // Why:      This splits one huge scaling into a representable multiplication plus a
        //           smaller remaining exponent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (n > 1023) { x *= top; n -= 1023; }
        // else if (n < -1022) { x *= low; n += 1022 - 53; }
        // ```
        if n > 1023 {
            x *= top;
            n -= 1023;
        } else if n < -1022 {
            x *= low;
            n += 1022 - 53;
        }
    }
    // What:     The final expression builds the float `2^remaining_n` from exponent bits
    //           (bias 0x3ff and the clamped exponent shifted left 52) and multiplies `x`
    //           by it; `clamp` keeps the exponent field valid.
    // Why:      One last exact power-of-two multiplication applies the remaining exponent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return x * fromBits(((0x3ff + clamp(n, -1022, 1023)) << 52));
    // ```
    return x * f64::from_bits(((0x3ff + n.clamp(-1022, 1023)) as u64) << 52);
}

/// What:
///     `scalbnf` is the 32-bit version of `scalbn`:
///     `x * 2^n` for an `f32` and an `i32`,
///     compiled only for tests.
/// Why:
///     The single-precision `expf` and `powf` need the same exponent scaling with `f32` constants,
///     and the pinned-bit hash covers that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scalbnf(x: number, n: number): number { /* same idea in float32 */ }
/// ```
#[cfg(test)]
fn scalbnf(
    mut x: f32,
    mut n: i32,
) -> f32 {
    // What:     `top` is `2^127` and `low` is `2^-126 * 2^24` as single-precision bit patterns.
    // Why:      The single-precision exponent field has 8 bits, so the overflow and subnormal
    //           thresholds are much smaller than the `f64` ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = Math.fround(2 ** 127);
    // const low = Math.fround(2 ** -126 * 2 ** 24);
    // ```
    let top = f32::from_bits(0x7f00_0000); // 2^127
    let low = f32::from_bits(0x0c80_0000); // 2^-126 * 2^24
    // What:     At most two adjustments move `n` into the range the final bit-built power can hold.
    // Why:      Same two-step scaling as `scalbn`, with single-precision limits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let step = 0; step < 2; step++) { ... }
    // ```
    for _ in 0..2 {
        // What:     `n > 127` multiplies by `2^127`; `n < -126` multiplies by the small
        //           constant and adds `126 - 24` back.
        // Why:      Each arm removes as much exponent as the type's own range allows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (n > 127) { x *= top; n -= 127; }
        // else if (n < -126) { x *= low; n += 126 - 24; }
        // ```
        if n > 127 {
            x *= top;
            n -= 127;
        } else if n < -126 {
            x *= low;
            n += 126 - 24;
        }
    }
    // What:     The final multiply applies the remaining `2^n` built from single-precision
    //           exponent bits (bias 0x7f, shifted 23), clamping to a valid exponent.
    // Why:      One exact power-of-two multiply finishes the scaling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.fround(x * fromBits32(((0x7f + clamp(n, -126, 127)) << 23)));
    // ```
    return x * f32::from_bits(((0x7f + n.clamp(-126, 127)) as u32) << 23);
}

/// What:
///     `expo2(x)` computes `exp(x) / 2` for `x` at or above `log(f64::MAX)`,
///     splitting the power into two `2^(K/2)` factors so none overflows,
///     compiled only for tests.
/// Why:
///     `sinh` calls it for arguments large enough that `exp(x)` itself would be infinite;
///     halving before and after allows the intermediate `exp(x - k ln 2)` to stay finite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expo2(x: number): number { return exp(x - K * Math.LN2) * scale * scale; }
/// ```
#[cfg(test)]
fn expo2(x: f64) -> f64 {
    /// What:
    ///               `K` is 2043,
    ///           the shift in units of ln 2 chosen so `x - K*ln2` is in the
    ///           range where `exp` returns a normal number even for x near log(MAX).
    ///           It is `i32` (a 32-bit signed integer,
    ///           siblings `u32`,
    ///           `i64`) because it is used in a shift formula as a small integer.
    /// Why:
    ///                The exact constant comes from the original FreeBSD `s_sinh.c`;
    ///           changing it would change the last bits of `sinh` at large arguments.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const K = 2043;
    /// ```
    const K: i32 = 2043;
    // What:     `kln2` is `K * ln(2)` as raw bits (0x40962066151add8b), the amount to subtract
    //           from `x` before exponentiating.
    // Why:      Having the constant pre-rounded keeps the reduction identical to the original.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kln2 = 1416.0996898839683; // 2043 * Math.LN2
    // ```
    let kln2 = f64::from_bits(0x4096_2066_151a_dd8b);
    // What:     `scale` is `2^(K/2)` (bias plus K/2 exponent bits), one half of the `2^K` factor.
    // Why:      Multiplying `scale` twice applies the full `2^K` without an intermediate overflow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scale = 2 ** (K / 2);
    // ```
    let scale = f64::from_bits(((0x3ff + K / 2) as u64) << 52);
    // What:     `exp(x - kln2) * scale * scale` evaluates the shifted exponential and applies
    //           the two scale factors in order.
    // Why:      The result is `exp(x)/2`; the two multiplications avoid forming `2^K` directly,
    //           which would overflow the float exponent for this K.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.exp(x - kln2) * scale * scale;
    // ```
    return exp(x - kln2) * scale * scale;
}

/// What:
///     `get_high_word(x)` returns the upper 32 bits of the 64-bit IEEE 754 bit pattern of `x`
///     as a `u32` (unsigned 32-bit integer;
///     siblings `i32`,
///     `u64`,
///     chosen to move raw bits).
/// Why:
///     The copied C algorithms inspect the sign,
///     exponent and top mantissa bits by splitting a double into two 32-bit words;
///     this is how they classify NaN,
///     infinity and exponents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getHighWord(x: number): number {
///   const view = new DataView(new ArrayBuffer(8)); view.setFloat64(0, x);
///   return view.getUint32(0);
/// }
/// ```
fn get_high_word(x: f64) -> u32 {
    // What:     `x.to_bits()` reinterprets the float as a `u64`; `>> 32` keeps the high half
    //           (sign, exponent, top 20 mantissa bits) and `as u32` narrows it.
    // Why:      The bit-level algorithms compare against constants like `0x7ff00000` that name
    //           this high word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(BigInt.asUintN(32, BigInt(float64Bits(x)) >> 32n));
    // ```
    return (x.to_bits() >> 32) as u32;
}

/// What:
///     `with_set_high_word(f, hi)` returns a float whose high 32 bits are `hi` and whose
///     low 32 bits are `f`'s low bits unchanged.
/// Why:
///     The algorithms replace only the high word to normalize an exponent or clear a mantissa tail;
///     rebuilding via bits avoids any floating-point arithmetic that could round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withSetHighWord(f: number, hi: number): number {
///   return fromBits((BigInt(hi) << 64n) | (float64Bits(f) & 0xffffffffn)); // high word OR low word
/// }
/// ```
fn with_set_high_word(
    f: f64,
    hi: u32,
) -> f64 {
    // What:     `(f.to_bits() & 0xffff_ffff)` keeps the low word, `u64::from(hi) << 32` puts
    //           `hi` back in the high word, and `|` combines them; `f64::from_bits` turns
    //           the result into a float.
    // Why:      This is a pure bit substitution with no rounding, exactly like the C macros
    //           `SET_HIGH_WORD`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fromBits((BigInt(hi) << 32n) | (float64Bits(f) & 0xffffffffn));
    // ```
    return f64::from_bits((f.to_bits() & 0xffff_ffff) | (u64::from(hi) << 32));
}

/// What:
///     `with_set_low_word(f, lo)` returns a float whose low 32 bits are `lo` and whose
///     high 32 bits are `f`'s high bits unchanged.
/// Why:
///     Several steps split a number into a high part with the low bits cleared and a low correction;
///     rebuilding through bits keeps the high part exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withSetLowWord(f: number, lo: number): number {
///   return fromBits((float64Bits(f) & ~0xffffffffn) | BigInt(lo));
/// }
/// ```
fn with_set_low_word(
    f: f64,
    lo: u32,
) -> f64 {
    // What:     `f.to_bits() & !0xffff_ffff` keeps only the high word, `u64::from(lo)` fills
    //           the low word, and `|` combines them into the new bit pattern.
    // Why:      This is the direct counterpart of the C `SET_LOW_WORD` macro.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fromBits((float64Bits(f) & ~0xffffffffn) | BigInt(lo));
    // ```
    return f64::from_bits((f.to_bits() & !0xffff_ffff) | u64::from(lo));
}

/// What:
///     `tests` is the sidecar module holding the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
/// Why:
///     The repository rule `rust/tests-in-sidecars` keeps test code out of the shipped file,
///     while the sidecar remains a child module and can reach every private function in `dmath`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './mod_tests.ts';
/// ```
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
