//! The sound engine of the music players,
//! as far as its pieces name nothing of a player.
//!
//! Today this crate holds the output's underrun meter only:
//! the counters a realtime callback raises
//! and the reporter that turns them into one log line per second.
//! The meter is moved unchanged from the desktop player's `src/audio_meter.rs`
//! (`package/music-player/desktop-app`),
//! and it names no player,
//! no file and no track.
//!
//! The rest of the sound engine is still in the desktop player's `Controller`
//! (`package/music-player/desktop-app/src/controller.rs` and its sibling files):
//! the sound loop,
//! the ring producer,
//! the clock,
//! the gain movement,
//! the gapless boundary
//! and the state for reopening an output.
//! Each moves here once a caller hands in what it needs through a trait or a small cut
//! (see `doc/planning/music-player-desktop-the-sound-on-thread-of-its-own.md`,
//! section "Whether the sound engine could be a package of its own").

/// The output's underrun meter and its once-a-second reporter.
/// What:
///     `mod audio_meter;` compiles `src/audio_meter.rs` as a private part of this crate.
///     Its public names are handed on with the `pub use` below.
/// Why:
///     The meter is the first piece the crate holds,
///     and no caller reaches it except through the names the crate publishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./audio_meter";
/// ```
mod audio_meter;

/// What:
///     `pub use self::audio_meter::{ ... };` hands the meter's names out of this crate.
///     `AudioMeter` is the shared atomic counter block a realtime callback writes.
///     `MeterSnapshot` is one plain copy of those counters.
///     `MeterReporter` decides when the counters are read and what one log line says.
///     `REPORT_INTERVAL` is the shortest gap between two reports.
/// Why:
///     A caller imports the meter from `monochromatic_sound_engine` without naming this module,
///     as it imported those names from the desktop player's own module before the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AudioMeter, MeterReporter, MeterSnapshot, REPORT_INTERVAL } from "./audio_meter";
/// ```
pub use self::audio_meter::{
    AudioMeter,
    MeterReporter,
    MeterSnapshot,
    REPORT_INTERVAL,
};

/// What:
///     The speed test of the meter's reporting path,
///     compiled only for tests on Unix systems,
///     where the processor clock it reads exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is,
///     and this one is the meter's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // audio-meter-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "audio_meter_speed_tests.rs"]
mod audio_meter_speed_tests;
