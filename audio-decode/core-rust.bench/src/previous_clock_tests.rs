//! Sidecar test for the previous player's tick-to-frame timestamp conversion.
//! It covers milliseconds,
//! the no-time-base fallback and the zero-rate fallback.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test("matroska milliseconds convert to frames and back", () => { ... });
//! ```

/// What:
///     `super` is the parent `previous_clock` module.
///     It supplies `frames_from_ticks` and `ticks_from_frames`,
///     the two private conversions this test checks.
/// Why:
///     The sidecar keeps the test out of the production module while still reaching its helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { framesFromTicks, ticksFromFrames } from "./previous_clock.ts";
/// ```
use super::{
    frames_from_ticks,
    ticks_from_frames,
};
/// What:
///     `TimeBase` is Symphonia's rational tick length,
///     with nonzero numerator and denominator.
/// Why:
///     The test needs a real 1/1000-second time base to exercise the tick conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimeBase = { numer: number; denom: number };
/// ```
use symphonia::core::units::TimeBase;

/// What:
///     `matroska_milliseconds_convert_to_frames_and_back` checks the previous player's conversions
///     for a Matroska millisecond time base at 48 kHz and for both fallback paths.
/// Why:
///     The Matroska speed control asks for seconds rounded to milliseconds and compares the landed packet,
///     so negative and positive millisecond trims must round exactly like the old player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("matroska milliseconds convert to frames and back", () => {
///   expect(framesFromTicks(1 / 1000, 48000, -21)).toBe(-1008);
///   // ...
/// });
/// ```
#[test]
fn matroska_milliseconds_convert_to_frames_and_back() {
    // What:
    //     `TimeBase::try_new(1, 1000)` builds a tick length of one millisecond,
    //     returning an `Option` because a zero term is invalid.
    // Why:
    //     Matroska stores packet times in milliseconds through this time base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const timeBase = { numer: 1, denom: 1000 };
    // ```
    let time_base = TimeBase::try_new(1, 1000);
    // What:
    //     The first two assertions convert negative and positive ticks to 48 kHz frames;
    //     `assert_eq!` compares both sides and stops with both values on a mismatch.
    // Why:
    //     A negative priming tick and a positive packet time must round the same way the old player did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(framesFromTicks(timeBase, 48000, -21)).toBe(-1008);
    // expect(framesFromTicks(timeBase, 48000, 7979)).toBe(382992);
    // ```
    assert_eq!(frames_from_ticks(time_base, 48_000, -21), -1_008);
    assert_eq!(frames_from_ticks(time_base, 48_000, 7979), 382_992);
    // Convert frames back to millisecond ticks and check both no-time-base fallbacks.
    assert_eq!(ticks_from_frames(time_base, 48_000, 383_184), 7_983);
    // What:
    //     With no time base, one tick is one frame, so both directions return the input unchanged.
    // Why:
    //     Some tracks leave the time base unset, and the old player treated those ticks as frames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(framesFromTicks(undefined, 48000, 383184)).toBe(383184);
    // expect(ticksFromFrames(undefined, 48000, 383184)).toBe(383184);
    // ```
    assert_eq!(frames_from_ticks(None, 48_000, 383_184), 383_184);
    assert_eq!(ticks_from_frames(None, 48_000, 383_184), 383_184);
    // A zero sample rate also falls back to one tick per frame instead of dividing by zero.
    assert_eq!(frames_from_ticks(time_base, 0, 123), 123);
    assert_eq!(ticks_from_frames(time_base, 0, 123), 123);
}
