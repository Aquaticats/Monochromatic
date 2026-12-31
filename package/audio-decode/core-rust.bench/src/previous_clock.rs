//! Previous player timestamp conversion retained solely for the playback and seek controls.

use symphonia::core::units::TimeBase;

/// Frames at `sample_rate` covered by `ticks` of a track with `time_base`.
/// Without a time base a tick is one frame.
pub(super) fn frames_from_ticks(
    time_base: Option<TimeBase>,
    sample_rate: u32,
    ticks: i64,
) -> i64 {
    let Some(base) = time_base else {
        return ticks;
    };
    if sample_rate == 0 {
        return ticks;
    }
    let numer = i128::from(base.numer.get());
    let denom = i128::from(base.denom.get());
    let value = i128::from(ticks) * numer * i128::from(sample_rate) / denom;
    return i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX });
}

/// Ticks of a track with `time_base` at `frames` frames per `sample_rate`.
/// Without a time base a tick is one frame.
pub(super) fn ticks_from_frames(
    time_base: Option<TimeBase>,
    sample_rate: u32,
    frames: i64,
) -> i64 {
    let Some(base) = time_base else {
        return frames;
    };
    if sample_rate == 0 {
        return frames;
    }
    let numer = i128::from(base.numer.get());
    let denom = i128::from(base.denom.get());
    let value = i128::from(frames) * denom / (numer * i128::from(sample_rate));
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

/// Header-only controls using the previous container clock.
#[path = "previous_picture.rs"]
mod picture;
