//! What:
//!     The double-precision hyperbolic sine `sinh(x) = (e^x - e^-x) / 2`:
//!     it evaluates `expm1(|x|)` and combines the result with `1/(t+1)` so small and
//!     large magnitudes both keep their bits,
//!     restoring the sign at the end.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//!     A worked example in numbers:
//!     `sinh(0.0)` is `0.0`,
//!     `sinh(1.0)` is about `1.1752011936438014`,
//!     and `sinh(-2.0)` is `-3.626860407847019`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sinh(x: number): number;
//! ```

/// Import the accurate `e^u - 1` used for normal-range arguments.
/// What:
///     `expm1` is the function in `expm1.rs` computing `e^u - 1` without cancellation
///     for small `u`;
/// its sibling `exp` computes `e^u` for large arguments.
/// Why:
///     For `|x| < log(MAX)` the formula uses `t = expm1(|x|)` so `t + t/(t+1)` keeps the
///     small-x terms that a plain `exp(x) - 1` would lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { expm1 } from './expm1.ts';
/// ```
use super::expm1;
/// Import the overflow-safe half-exponential for huge arguments.
/// What:
///     `expo2` is the test-only function in `mod.rs` computing `exp(x)/2` for
///     `x` near `log(f64::MAX)` by subtracting `K*ln2` and scaling twice;
/// its sibling `exp` would overflow for this range.
/// Why:
///     For `|x| > log(MAX)` even `exp(|x|)/2` needs the split to stay finite;
/// `sinh` calls it and multiplies by the sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { expo2 } from './mod.ts';
/// ```
use super::expo2;

// sinh(x) = (exp(x) - 1/exp(x))/2
//         = (exp(x)-1 + (exp(x)-1)/exp(x))/2
//         = x + x^3/6 + o(x^5)
//

/// What:
///     `sinh(x)` returns the hyperbolic sine of `x` as an `f64`
///     (64-bit float;
///     siblings `f32`,
///     `f128`):
///     `(e^x - e^-x)/2` computed through `t = expm1(|x|)` and `t + t/(t+1)` (or `2t - t^2/(t+1)` near zero),
///     or through `expo2(|x|)` for large arguments.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes it against libm 0.2.16.
///     A worked example:
///     `sinh(1.0)` computes `t = e - 1 = 1.718281828459045`,
///     then `0.5*(t + t/(t+1)) = 0.5*(1.71828 + 0.63212) = 1.1752011936438014`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sinh(x: number): number {
///   const h = x < 0 ? -0.5 : 0.5;
///   const ax = Math.abs(x);
///   if (ax < log(MAX)) {
///     const t = expm1(ax);
///     if (ax < 1) {
///       if (ax < 2**-26) return x;
///       return h * (2*t - t*t/(t+1));
///     }
///     return h * (t + t/(t+1));
///   }
///   return 2*h * expo2(ax);
/// }
/// ```
pub(crate) fn sinh(x: f64) -> f64 {
    // What:     `uf` and `ui` hold `x` as a float and its raw 64-bit pattern; `w` will be
    //           the high 32-bit word of `|x|`, `t` the temporary `expm1`/`expo2` result,
    //           `h` the signed half (`0.5` or `-0.5`), and `absx` the magnitude.
    // Why:      The branch compares the high word to thresholds for `log(MAX)`, `1` and
    //           `2^-26`, and the sign factor `h` restores odd symmetry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let uf = x, ui = float64Bits(uf), w, t, h, absx;
    // ```
    let mut uf: f64 = x;
    let mut ui: u64 = f64::to_bits(uf);
    let w: u32;
    let t: f64;
    let mut h: f64;
    let absx: f64;

    // What:     `h` starts at `+0.5`; if the sign bit of `x` is set (`ui >> 63 != 0`), it
    //           becomes `-0.5`.
    // Why:      The magnitude branches return an unsigned hyperbolic sine and `h` supplies
    //           the sign at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // h = 0.5; if ((ui >> 63n) !== 0n) h = -h;
    // ```
    h = 0.5;
    if ui >> 63 != 0 {
        h = -h;
    }
    // What:     `ui &= !1 / 2` clears the top (sign) bit: `!1` is a 64-bit all-ones value
    //           with its lowest bit zero, and dividing it by 2 shifts it right one place,
    //           leaving a mask with only the sign bit clear. `uf` is then rebuilt as `|x|`,
    //           stored in `absx`, and `w` is its high 32-bit word.
    // Why:      The magnitude is needed for the `expm1` and `expo2` calls, while `w` gives
    //           the exponent comparisons without a float function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui &= 0x7fffffffffffffffn;
    // uf = fromBits(ui); absx = uf; w = Number(ui >> 32n);
    // ```
    /* |x| */
    ui &= !1 / 2;
    uf = f64::from_bits(ui);
    absx = uf;
    w = (ui >> 32) as u32;

    // What:     `0x40862e42` is the high word of `log(f64::MAX)` (about 709.78); below it
    //           the function computes `t = expm1(absx)` and then either the near-zero form
    //           (`w < 0x3ff00000`, i.e. `|x| < 1`) or the general form for `1 <= |x| < 1`.
    // Why:      `expm1` avoids cancellation for small `x`, and the two rearrangements of
    //           `(e^x - e^-x)/2` keep the right terms for `|x| < 1` and `1 <= |x| < log(MAX)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (w < 0x40862e42) {
    //   t = expm1(absx);
    //   if (w < 0x3ff00000) { ... return h * (2*t - t*t/(t+1)); }
    //   return h * (t + t/(t+1));
    // }
    // ```
    /* |x| < log(DBL_MAX) */
    if w < 0x40862e42 {
        // What:     `t` is `expm1(absx) = e^|x| - 1`.
        // Why:      Both normal-range formulas are built from `t`, and for small `x` it
        //           keeps the `x + x^2/2` terms that `exp` would lose.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // t = expm1(absx);
        // ```
        t = expm1(absx);
        // What:     `w < 0x3ff00000` means `|x| < 1`; inside it the code checks
        //           `w < 0x3ff00000 - (26 << 20)` (i.e. `|x| < 2^-26`) and returns `x`
        //           unchanged for such tiny values.
        // Why:      For `|x| < 2^-26`, `sinh(x) = x` to double precision; returning the
        //           signed original `x` avoids a rounding step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (w < 0x3ff00000) {
        //   if (w < 0x3ff00000 - (26 << 20)) return x;
        //   return h * (2.0 * t - t * t / (t + 1.0));
        // }
        // ```
        if w < 0x3ff00000 {
            // What:     `w < 0x3ff00000 - (26 << 20)` is the threshold `|x| < 2^-26`; the
            //           function returns `x` directly (keeping its sign).
            // Why:      `sinh(x) = x` at this scale to double precision.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (w < 0x3ff00000 - (26 << 20)) return x;
            // ```
            if w < 0x3ff00000 - (26 << 20) {
                /* note: inexact and underflow are raised by expm1 */
                /* note: this branch avoids spurious underflow */
                return x;
            }
            // What:     The tail returns `h * (2*t - t*t/(t+1))`, a rearrangement of
            //           `(t - t/(t+1))/2` that keeps the `t^2` term for `|x|` near one.
            // Why:      It is the accurate `sinh(x)` for `2^-26 <= |x| < 1`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return h * (2.0 * t - t * t / (t + 1.0));
            // ```
            return h * (2.0 * t - t * t / (t + 1.0));
        }
        // What:     For `1 <= |x| < log(MAX)`, the tail returns `h * (t + t/(t+1))`,
        //           which equals `±(e^|x| - e^-|x|)/2` without a separate exponential.
        // Why:      `t/(t+1) = 1 - e^-|x|` gives the second term of the difference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return h * (t + t / (t + 1.0));
        // ```
        /* note: |x|>log(0x1p26)+eps could be just h*exp(x) */
        return h * (t + t / (t + 1.0));
    }

    // What:     For `|x| >= log(MAX)`, `t = 2.0 * h * expo2(absx)` evaluates the
    //           hyperbolic sine through the overflow-safe half-exponential and the sign
    //           factor `h`.
    // Why:      `expo2(absx)` computes `e^absx / 2` without overflowing; multiplying by
    //           `2*h` yields `±(e^absx / 2)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // t = 2.0 * h * expo2(absx);
    // return t;
    // ```
    /* |x| > log(DBL_MAX) or nan */
    /* note: the result is stored to handle overflow */
    t = 2.0 * h * expo2(absx);
    // What:     The tail expression returns the large-argument result `t`.
    // Why:      This is the `sinh` value for `|x|` beyond the normal exponential range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return t;
    // ```
    return t;
}
