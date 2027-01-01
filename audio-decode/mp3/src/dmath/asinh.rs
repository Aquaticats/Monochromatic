//! What:
//!     The double-precision inverse hyperbolic sine `asinh(x) = ln(x + sqrt(x^2 + 1))`:
//!     it chooses one of three algebraically equivalent formulas depending on `|x|`
//!     so large and tiny magnitudes both keep their bits,
//!     then restores the sign.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//!     A worked example in numbers:
//!     `asinh(0.0)` is `0.0`,
//!     `asinh(1.0)` is about `0.881373587019543` (`ln(1 + sqrt(2))`),
//!     and `asinh(1e-30)` returns `1e-30` without squaring it to zero.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function asinh(x: number): number;
//! ```

/// Import the natural logarithm used for large arguments.
/// What:
///     `log` is the function in `log.rs` computing `ln(x)` with the deterministic polynomial reduction.
/// Its sibling `sqrt` is the exact hardware square root.
/// Why:
///     For `|x| >= 2`,
/// `asinh(x) = ln(2x + 1/(sqrt(x^2+1) + x))` needs the accurate logarithm;
/// calling our own keeps the result platform-independent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { log } from './log.ts';
/// ```
use super::log;
/// Import the near-zero logarithm for medium arguments.
/// What:
///     `log1p` is the function in `log1p.rs` computing `ln(1 + u)` without cancellation
///     when `u` is small;
/// its sibling `log` handles large arguments directly.
/// Why:
///     For `2^-26 <= |x| < 2`,
/// `asinh(x) = ln(1 + (x + x^2/(sqrt(x^2+1) + 1)))` has a small argument to `ln(1 + ...)`,
/// so `log1p` preserves its low bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { log1p } from './log1p.ts';
/// ```
use super::log1p;
/// Import the correctly rounded square root.
/// What:
///     `sqrt` is the parent module's wrapper around `f64::sqrt`,
/// exact on every IEEE 754 target;
/// its sibling `sqrtf` is the 32-bit test-only version.
/// Why:
///     Every branch of `asinh` needs `sqrt(x^2 + 1)`,
/// and using the built-in guarantees the same result on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sqrt } from './mod.ts';
/// ```
use super::sqrt;

/// What:
///     `LN2: f64` is the natural logarithm of two,
///     `0.6931471805599453`,
///     written as a long decimal (the compiler rounds it to the nearest double,
///     matching the recorded libm constant).
///     Its type `f64` (64-bit float;
///     siblings `f32`,
///     `f128`) matches the input and output.
/// Why:
///     For `|x| >= 2^26`,
///     `ln(x) + ln(2)` avoids overflow in `x^2 + 1` and equals `asinh(x)` to double precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2 = 0.693147180559945309417232121458176568;
/// ```
const LN2: f64 = 0.693147180559945309417232121458176568; /* 0x3fe62e42,  0xfefa39ef*/

/* asinh(x) = sign(x)*log(|x|+sqrt(x*x+1)) ~= x - x^3/6 + o(x^5) */
/// What:
///     `asinh(x)` returns the inverse hyperbolic sine of `x` as an `f64`
///     (64-bit float;
///     siblings `f32`,
///     `f128`):
///     `sgn(x) * ln(|x| + sqrt(x^2 + 1))`.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes it against libm 0.2.16.
///     A worked example:
///     `asinh(1.0)` uses the middle branch `log1p(1 + 1/(sqrt(2) + 1))` and returns about `0.881373587019543`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asinh(x: number): number {
///   const sign = x < 0;
///   const ax = Math.abs(x);
///   let y;
///   if (ax >= 2**26) y = log(ax) + LN2;
///   else if (ax >= 2) y = log(2*ax + 1/(sqrt(ax*ax+1) + ax));
///   else if (ax >= 2**-26) y = log1p(ax + ax*ax/(sqrt(ax*ax+1) + 1));
///   else y = ax; // tiny
///   return sign ? -y : y;
/// }
/// ```
pub(crate) fn asinh(mut x: f64) -> f64 {
    // What:     `u` is the raw 64-bit bit pattern of `x` (`u64`, unsigned 64-bit integer;
    //           siblings `u32`, `i64`), `e` its 11-bit exponent field as `usize`, and
    //           `sign` whether the sign bit is set.
    // Why:      The branch thresholds are exponent-field comparisons (26, 1, -26) and the
    //           sign is restored at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let u = float64Bits(x);
    // const e = Number((u >> 52n) & 0x7ffn);
    // const sign = (u >> 63n) !== 0n;
    // ```
    let mut u = x.to_bits();
    let e = ((u >> 52) as usize) & 0x7ff;
    let sign = (u >> 63) != 0;

    // What:     Clearing the sign bit turns `u` and `x` into `|x|`: the mask
    //           `0x7fff_ffff_ffff_ffff` has only the top bit clear.
    // Why:      Every branch below works on the magnitude and applies the sign in the last
    //           line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // u &= (1n << 63n) - 1n;
    // x = fromBits(u);
    // ```
    /* |x| */
    u &= 0x7fff_ffff_ffff_ffff;
    x = f64::from_bits(u);

    // What:     `e >= 0x3ff + 26` means `|x| >= 2^26`: `x = log(x) + LN2` (adding `ln 2`
    //           because `ln(x + sqrt(x^2+1)) ≈ ln(2x)` for large x, avoiding `x*x` overflow).
    //           `e >= 0x3ff + 1` means `|x| >= 2`: `log(2x + 1/(sqrt(x^2+1) + x))`.
    //           `e >= 0x3ff - 26` means `|x| >= 2^-26`: `log1p(x + x^2/(sqrt(x^2+1) + 1))`.
    //           Otherwise `|x| < 2^-26`: force an inexact evaluation and leave `x` as is.
    // Why:      Each formula avoids cancellation or overflow in its magnitude range while
    //           remaining algebraically equal to `asinh`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (e >= 0x3ff + 26) x = log(x) + LN2;
    // else if (e >= 0x3ff + 1) x = log(2*x + 1/(sqrt(x*x+1) + x));
    // else if (e >= 0x3ff - 26) x = log1p(x + x*x/(sqrt(x*x+1) + 1));
    // else { blackBox(x + 2**120); }
    // ```
    if e >= 0x3ff + 26 {
        /* |x| >= 0x1p26 or inf or nan */
        // What:     For `|x| >= 2^26`, `log(x) + LN2` is the asymptotic `asinh` form.
        // Why:      It uses only `x` (no `x*x` that would overflow) and `log` handles
        //           infinity and NaN by returning them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // x = log(x) + LN2;
        // ```
        x = log(x) + LN2;
    } else if e >= 0x3ff + 1 {
        /* |x| >= 2 */
        // What:     For `2 <= |x| < 2^26`, `log(2*x + 1/(sqrt(x^2+1) + x))` avoids the
        //           cancellation of `x^2 + 1 - x^2` in the large middle range.
        // Why:      Direct `log(x + sqrt(x^2+1))` would lose bits when `x` is large.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // x = log(2.0 * x + 1.0 / (sqrt(x * x + 1.0) + x));
        // ```
        x = log(2.0 * x + 1.0 / (sqrt(x * x + 1.0) + x));
    } else if e >= 0x3ff - 26 {
        /* |x| >= 0x1p-26, up to 1.6ulp error in [0.125,0.5] */
        // What:     For `2^-26 <= |x| < 2`, `log1p(x + x^2/(sqrt(x^2+1) + 1))` keeps the
        //           small argument accurate through `log1p`.
        // Why:      `x + x^2/(...)` is the `x + sqrt(1+x^2) - 1` rearrangement that avoids
        //           cancellation near zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // x = log1p(x + x * x / (sqrt(x * x + 1.0) + 1.0));
        // ```
        x = log1p(x + x * x / (sqrt(x * x + 1.0) + 1.0));
    } else {
        /* |x| < 0x1p-26, raise inexact if x != 0 */
        // What:     `x1p120` is `2^120`; `force_eval!(x + x1p120)` forces an evaluation
        //           that raises the inexact flag for tiny `x` without changing the value.
        // Why:      For `|x| < 2^-26`, `asinh(x) = x` to double precision; the forced add
        //           keeps the reference's flag behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const x1p120 = 2 ** 120;
        // blackBox(x + x1p120);
        // ```
        let x1p120 = f64::from_bits(0x4770000000000000);
        force_eval!(x + x1p120);
    }

    // What:     The tail `if` returns `-x` when the original `x` was negative and `x`
    //           otherwise.
    // Why:      `asinh` is odd, and the branches above worked on `|x|`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sign) return -x; else return x;
    // ```
    if sign { return -x } else { return x }
}
