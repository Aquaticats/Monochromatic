//! What:
//!     Previous-player timestamp conversion for the playback and seek controls.
//!     The previous decoder is kept only as the control the shared player must match or beat.
//!     Both players must turn container ticks into sample frames the same way before their costs are compared.
//! Why:
//!     A comparison that asked the old player to seek or trim at a different frame would measure a different workload,
//!     so this module preserves the exact tick arithmetic the retired player used.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function framesFromTicks(timeBase: TimeBase | undefined, sampleRate: number, ticks: number): number;
//! export function ticksFromFrames(timeBase: TimeBase | undefined, sampleRate: number, frames: number): number;
//! ```

/// What:
///     `symphonia` is the pinned previous-player library.
///     `TimeBase` is its rational tick length:
///     `numer / denom` seconds per tick,
///     with both terms nonzero.
///     Its sibling `Duration` is an absolute span of ticks rather than the length of one tick.
/// Why:
///     The previous player stored container timestamps as ticks and converted them through this ratio,
///     so the control must use the same type and arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimeBase = { numer: bigint; denom: bigint };
/// ```
use symphonia::core::units::TimeBase;

/// What:
///     `frames_from_ticks` converts `ticks` of a track's optional `time_base` into output frames
///     at `sample_rate` frames per second.
///     Its sibling `ticks_from_frames` performs the reverse conversion.
/// Why:
///     A basic stream without a time base treats one tick as one frame,
///     and both the previous player's buffers and its seek bounds are expressed in output frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function framesFromTicks(timeBase: TimeBase | undefined, sampleRate: number, ticks: bigint): bigint {
///   if (timeBase === undefined || sampleRate === 0) return ticks;
///   const value = (ticks * timeBase.numer * BigInt(sampleRate)) / timeBase.denom;
///   return clampToInt64(value);
/// }
/// ```
pub(super) fn frames_from_ticks(
    time_base: Option<TimeBase>,
    sample_rate: u32,
    ticks: i64,
) -> i64 {
    // What:
    //     `let Some(base) = time_base else { return ticks; };` extracts the value from the present variant of
    //     `Option<TimeBase>`; `Option` is Rust's nullable value.
    //     The `else` block returns `ticks` unchanged when the track has no time base,
    //     because the old player treated one tick as one frame in that case.
    // Why:
    //     Symphonia reports an optional time base, and the fallback keeps every track usable without a ratio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (timeBase === undefined) return ticks;
    // const base = timeBase;
    // ```
    let Some(base) = time_base else {
        return ticks;
    };
    // What:
    //     `if sample_rate == 0` guards the multiply-and-divide below against a zero conversion rate.
    // Why:
    //     Malformed metadata can report a zero rate, and the old player kept one tick per frame instead of failing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sampleRate === 0) return ticks;
    // ```
    if sample_rate == 0 {
        return ticks;
    }
    // What:
    //     `let numer = i128::from(base.numer.get());` reads the nonzero numerator out of the wrapper
    //     with `.get()` and widens it to a signed 128-bit integer with `i128::from`.
    //     Its siblings are `i64`, `u64`, `i32` and `u32`; `i128` is chosen because the product below
    //     can exceed every narrower signed type while still staying exact.
    // Why:
    //     Multiplying ticks by numerator and sample rate before dividing avoids losing whole frames to rounding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numer = BigInt(base.numer);
    // ```
    let numer = i128::from(base.numer.get());
    // Read and widen the denominator the same way so both terms of the ratio have one type.
    let denom = i128::from(base.denom.get());
    // What:
    //     `i128::from(ticks) * numer * i128::from(sample_rate) / denom` converts ticks to frames:
    //     ticks times seconds-per-tick times frames-per-second, then integer division by the denominator.
    //     Division truncates toward zero, matching the old player's arithmetic.
    // Why:
    //     Keeping the multiplication before the division preserves exactness until the final frame count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = BigInt(ticks) * numer * BigInt(sampleRate) / denom;
    // ```
    let value = i128::from(ticks) * numer * i128::from(sample_rate) / denom;
    // What:
    //     `i64::try_from(value)` converts the wide value back to a signed 64-bit integer,
    //     returning `Result<i64, _>` because it can fail when the value is out of range.
    //     `.unwrap_or(fallback)` keeps the successful number or substitutes the fallback,
    //     and the ternary chooses `i64::MIN` for a negative overflow or `i64::MAX` for a positive one.
    // Why:
    //     Callers need an `i64` frame or tick count; saturating at the representable ends keeps a huge
    //     container timestamp from wrapping into a wrong negative position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value < -9223372036854775808n ? -9223372036854775808n
    //   : value > 9223372036854775807n ? 9223372036854775807n
    //   : Number(value);
    // ```
    return i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX });
}

/// What:
///     `ticks_from_frames` converts `frames` at `sample_rate` frames per second into ticks of a track's
///     optional `time_base`.
///     Its sibling `frames_from_ticks` performs the reverse conversion.
/// Why:
///     The previous player asks its container reader to seek by a timestamp in ticks,
///     so a requested output frame must go back through the same ratio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ticksFromFrames(timeBase: TimeBase | undefined, sampleRate: number, frames: bigint): bigint {
///   if (timeBase === undefined || sampleRate === 0) return frames;
///   const value = (frames * timeBase.denom) / (timeBase.numer * BigInt(sampleRate));
///   return clampToInt64(value);
/// }
/// ```
pub(super) fn ticks_from_frames(
    time_base: Option<TimeBase>,
    sample_rate: u32,
    frames: i64,
) -> i64 {
    // With no time base one tick is one frame, so the frame value is already the tick value.
    let Some(base) = time_base else {
        return frames;
    };
    // A zero rate uses the same one-tick-per-frame fallback rather than dividing by zero.
    if sample_rate == 0 {
        return frames;
    }
    // Widen the numerator and denominator to i128 so the reverse ratio keeps the old player's exact arithmetic.
    let numer = i128::from(base.numer.get());
    let denom = i128::from(base.denom.get());
    // What:
    //     `frames * denom / (numer * sample_rate)` multiplies by the tick denominator and divides by
    //     the tick numerator times the sample rate, reversing `frames_from_ticks`.
    // Why:
    //     The old reader expects a timestamp in its own tick units before it seeks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = BigInt(frames) * denom / (numer * BigInt(sampleRate));
    // ```
    let value = i128::from(frames) * denom / (numer * i128::from(sample_rate));
    // Convert back to i64 with the same saturation for out-of-range results.
    return i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX });
}

/// What:
///     `#[cfg(test)] #[path = "previous_clock_tests.rs"] mod tests;`
///     declares the sidecar module holding the millisecond conversion test.
/// Why:
///     Unit tests stay beside production code in sidecars,
///     and this sidecar can still call both private conversion helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./previous_clock_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "previous_clock_tests.rs"]
mod tests;

/// What:
///     `mod picture;` loads the sibling file `previous_picture.rs`,
///     which holds the previous player's header-only moving-picture probe control.
/// Why:
///     The picture probe is another previous-player comparison that shares this module's clock helpers,
///     and keeping it in its own file keeps the timestamp arithmetic easy to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as picture from "./previous_picture.ts";
/// ```
#[path = "previous_picture.rs"]
mod picture;
