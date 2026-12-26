//! The per-sample output stage and frame-to-seconds conversion:
//! the track gain with a hard clamp,
//! and a frame count in seconds with an unknown-rate guard.
//! Both name nothing of the player,
//! and moved here from
//! `package/music-player/desktop-app/src/playback.rs`.

/// What:
///      `pub fn process_sample(sample: f32, gain: f32) -> f32`.
///  The per-sample output stage:
///  apply the track's normalization gain,
///  then hard-clamp into the valid PCM range.
///  A plain free function (not a method) so it is unit-testable.
/// Why:
///       One spot defines exactly what reaches the ring buffer,
///  so the clamp guard cannot be skipped and its behaviour can be tested directly.
///  Headroom now comes from per-track true-peak normalization folded into `gain` (see the
///           `truepeak` and `measure` modules),
///  not a fixed factor here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processSample(sample: number, gain: number): number {
///   return Math.max(-1, Math.min(1, sample * gain));
/// }
/// ```
pub fn process_sample(
    sample: f32,
    gain: f32,
) -> f32 {
    // What:     `(sample * gain).clamp(-1.0, 1.0)`. Multiply the raw sample by the
    //           combined gain, then `f32::clamp` pins the result into `-1.0..=1.0`
    //           (returns the bound when outside, else the value unchanged). No
    //           trailing `;`, so this tail expression is the return value. `-1.0`/`1.0`
    //           are the valid f32 PCM range PipeWire expects.
    // Why:      Final guard against any sample leaving the legal range; with true-peak
    //           normalization the clamp rarely fires, but it backstops measurement
    //           error and any residual decoder overshoot.
    // Gotcha:   `clamp` PANICS only if a BOUND is NaN; ours are constants, so it never
    //           panics. A NaN product passes through as NaN; decoders do not emit NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(-1, Math.min(1, sample * gain));
    // ```
    return (sample * gain).clamp(-1.0, 1.0);
}

/// What:
///      `pub fn frames_to_secs(frames: u64, rate: u32) -> f64`.
///  Convert a frame count to seconds at a given sample rate,
///  returning `0.0` when the rate is unknown (`0`).
///  `f64` (sibling:
///  `f32`) is the seconds-as-f64 time contract shared across threads;
///  `u64`/`u32` are unsigned counts.
/// Why:
///       Both the session snapshot and the position throttle need frames -> secs;
///           one helper keeps the divide-by-zero guard in a single place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function framesToSecs(frames: number, rate: number): number {
///   if (rate === 0) return 0;
///   return frames / rate;
/// }
/// ```
pub fn frames_to_secs(
    frames: u64,
    rate: u32,
) -> f64 {
    // What:     `if rate == 0 { return 0.0; }`. Early return guarding the divide.
    // Why:      An unknown rate has no meaningful position; avoid dividing by zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rate === 0) return 0;
    // ```
    if rate == 0 {
        return 0.0;
    }
    // What:     `frames as f64 / rate as f64`. `as f64` widens both integers to float,
    //           then divide. Tail expression -> return.
    // Why:      seconds = frames / rate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return frames / rate;
    // ```
    return frames as f64 / rate as f64;
}

/// What:
///      `#[cfg(test)] #[path = "playback_math_tests.rs"] mod tests;` declares a
///           test-only submodule whose code lives in the sibling file `playback_math_tests.rs`.
///  `#[cfg(test)]` gates it to test builds only;
///           `#[path = "..."]` aims the module at a flat sibling file instead of the
///           default `playback_math/tests.rs` subdirectory lookup.
///  The file stays the `tests` CHILD of playback_math,
///  so its `use super::*` reaches the module items
///           (including private ones) unchanged.
/// Why:
///       Keep `playback_math.rs` to production code;
///  the tests live beside it without inflating this file or its max-lines budget (sibling `*_tests.rs` files
///           are exempt from the linter).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // playback-math.unit.test.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "playback_math_tests.rs"]
mod tests;
