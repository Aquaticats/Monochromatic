//! What:
//!  The hundredth-second rounding used by the gate timeline and stage summary.
//! Why:
//!  Both readers print stage lengths from millisecond spans,
//!  and the recorded lines follow JavaScript `Math.round` and division.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { secondsRounded } from './native-rented-gate-step.ts';
//! ```

/// What:
///  `seconds_rounded` converts milliseconds to seconds rounded to two decimal places.
/// Why:
///  The timeline's stage lengths and the summary's wall time print these exact numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function secondsRounded({ milliseconds }) {
///   const seconds = milliseconds / 1000;
///   const hundredths = seconds * 100;
///   const rounded = Math.round(hundredths);
///   return rounded / 100;
/// }
/// ```
pub fn seconds_rounded(milliseconds: f64) -> f64 {
    // What: `milliseconds / 1_000.0` divides the span into seconds.
    // Why:  this is the first operation of the TypeScript function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = milliseconds / 1000;
    // ```
    let seconds: f64 = milliseconds / 1_000.0;
    // What: `seconds * 100.0` counts the length in hundredths.
    // Why:  rounding happens in whole hundredths before dividing back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hundredths = seconds * 100;
    // ```
    let hundredths: f64 = seconds * 100.0;
    // What: the negative-half special case and `(hundredths + 0.5).floor()` match JavaScript Math.round, which rounds ties toward positive infinity and returns negative zero just below zero.
    // Why:  Rust `f64::round` rounds ties away from zero, so `-5 ms` would become -0.01 instead of the recorded 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rounded = Math.round(hundredths);
    // ```
    let rounded: f64 = if (-0.5..0.0).contains(&hundredths) {
        -0.0
    } else {
        (hundredths + 0.5).floor()
    };
    // What: `rounded / 100.0` returns the length in seconds at two decimal places.
    // Why:  the recorded `61.23` and `0.99` values are this division's result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rounded / 100;
    // ```
    return rounded / 100.0;
}
