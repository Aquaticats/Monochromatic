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

#[test]
fn matroska_milliseconds_convert_to_frames_and_back() {
    let time_base = TimeBase::try_new(1, 1000);
    assert_eq!(frames_from_ticks(time_base, 48_000, -21), -1_008);
    assert_eq!(frames_from_ticks(time_base, 48_000, 7979), 382_992);
    assert_eq!(ticks_from_frames(time_base, 48_000, 383_184), 7_983);
    assert_eq!(frames_from_ticks(None, 48_000, 383_184), 383_184);
    assert_eq!(ticks_from_frames(None, 48_000, 383_184), 383_184);
    assert_eq!(frames_from_ticks(time_base, 0, 123), 123);
    assert_eq!(ticks_from_frames(time_base, 0, 123), 123);
}

/// Header-only controls using the previous container clock.
#[path = "previous_picture.rs"]
mod picture;
