//! The sound engine of the music players,
//! as far as its pieces name nothing of a player.
//!
//! Today this crate holds the output's underrun meter,
//! the per-sample gain and clamp,
//! frame-to-seconds conversion,
//! the audible playback clock,
//! and what the sound engine asks of a sound output.
//! The meter,
//! the gain and the conversion moved from the desktop player
//! (`package/music-player/desktop-app`),
//! and the clock moved with them;
//! they name no player,
//! no file and no track.
//! The output trait takes the ring's read end from `sound-output-recovery`
//! and the underrun snapshot from this crate.
//! The keeper of a lost output takes the output trait and tells its caller plain notices.
//!
//! The rest of the sound engine is still in the desktop player's `Controller`
//! (`package/music-player/desktop-app/src/controller.rs` and its sibling files):
//! the sound loop,
//! the ring producer,
//! the gain movement
//! and the gapless boundary.
//! Each moves here once a caller hands in what it needs through a trait or a small cut
//! (see `doc/planning/music-player-desktop-the-sound-on-a-thread-of-its-own.md`,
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

/// The per-sample output stage and frame-to-seconds conversion.
/// What:
///     `mod playback_math;` compiles `src/playback_math.rs` as a private part of this crate.
///     Its public names are handed on with the `pub use` below.
/// Why:
///     The gain and clamp stage and the seconds conversion name nothing of the player,
///     and callers use them without naming this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./playback_math";
/// ```
mod playback_math;

/// What:
///     `pub use self::playback_math::{ ... };` hands the pure playback helpers out of this crate.
///     `process_sample` applies a track's gain and clamps one sample to the legal PCM range.
///     `frames_to_secs` converts a frame count to seconds and returns zero for an unknown rate.
/// Why:
///     A caller imports them from `monochromatic_sound_engine` without naming this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { frames_to_secs, process_sample } from "./playback_math";
/// ```
pub use self::playback_math::{
    frames_to_secs,
    process_sample,
};

/// The audible playback clock:
/// which second of the track the listener hears now.
/// What:
///     `mod playback_clock;` compiles `src/playback_clock.rs` as a private part of this crate.
///     Its public names are handed on with the `pub use` below.
/// Why:
///     The clock is pure arithmetic over pushed and queued frames,
///     and callers use it without naming this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./playback_clock";
/// ```
mod playback_clock;

/// What:
///     `pub use self::playback_clock::{ ... };` hands the clock's names out of this crate.
///     `PlaybackClock` holds the audible position and boundary state of one ring.
///     `frames_of_samples` turns a sample count into frames.
///     `POSITION_EMIT_INTERVAL_SECS` is the minimum progress between two position updates.
/// Why:
///     A caller imports the clock from `monochromatic_sound_engine` without naming this module,
///     as it imported it from the desktop player's own module before the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PlaybackClock, POSITION_EMIT_INTERVAL_SECS, frames_of_samples } from "./playback_clock";
/// ```
pub use self::playback_clock::{
    POSITION_EMIT_INTERVAL_SECS,
    PlaybackClock,
    frames_of_samples,
};

/// What the sound engine asks of a sound output.
/// What:
///     `mod output;` compiles `src/output.rs` as a private part of this crate.
///     Its public names are handed on with the `pub use` below.
/// Why:
///     The output trait,
///     opener type and error name nothing of a player,
///     and a player's adapter implements the trait behind them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./output";
/// ```
mod output;

/// What:
///     `pub use self::output::{ ... };` hands the output names out of this crate.
///     `Flow` says whether an open stream takes samples,
///     waits or has not begun.
///     `SoundOutput` is what the engine asks of a sound output.
///     `OpenSoundOutput` is the function type that opens one.
///     `OutputError` is the failure an open or stream build returns.
/// Why:
///     A caller imports them from `monochromatic_sound_engine` without naming this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Flow, OpenSoundOutput, OutputError, SoundOutput } from "./output";
/// ```
pub use self::output::{
    Flow,
    OpenSoundOutput,
    OutputError,
    SoundOutput,
};

/// Keeping a lost sound output and opening it again on a helper thread.
/// What:
///     `mod output_keeper;` compiles `src/output_keeper.rs` as a private part of this crate.
///     Its output name is handed on with the `pub use` below.
/// Why:
///     The keeper owns the output,
/// the opener,
/// the ring's home and the recovery state,
///     and names nothing of the player's controller or window messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./output_keeper";
/// ```
mod output_keeper;

/// What:
///     `pub use self::output_keeper::OutputKeeper;` hands the keeper out of this crate.
/// Why:
///     A player holds one and lets it reopen its output;
///     the keeper hands back notices for the player to act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OutputKeeper } from "./output_keeper";
/// ```
pub use self::output_keeper::OutputKeeper;

/// What one keeper call tells the player,
/// and how a paused player retries.
/// What:
///     `mod output_notice;` compiles `src/output_notice.rs` as a private part of this crate.
///     Its two names are handed on with the `pub use` below.
/// Why:
///     The player maps the notices to its own reports and chooses its paused retry rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./output_notice";
/// ```
mod output_notice;

/// What:
///     `pub use self::output_notice::{ ... };` hands the two names out of this crate.
///     `OutputNotice` is one thing the player must do or tell after a keeper call.
///     `PausedOutput` says whether a paused player keeps trying or tries once.
/// Why:
///     A caller imports them from `monochromatic_sound_engine` without naming this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OutputNotice, PausedOutput } from "./output_notice";
/// ```
pub use self::output_notice::{
    OutputNotice,
    PausedOutput,
};

/// Tests of the output keeper that need no player.
#[cfg(test)]
#[path = "output_keeper_tests.rs"]
mod output_keeper_tests;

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

/// The format of a decoded stream:
/// sample rate,
/// channel count and length.
/// What:
///     `mod audio_spec;` compiles `src/audio_spec.rs` as a private part of this crate.
///     Its public name is handed on with the `pub use` below.
/// Why:
///     The ring producer,
/// the clock and the desktop player all read one descriptor
///     that names no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./audio_spec";
/// ```
mod audio_spec;

/// What:
///     `pub use self::audio_spec::AudioSpec;` hands the stream descriptor out of this crate.
/// Why:
///     The player imports the same type its decoders report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AudioSpec } from "./audio_spec";
/// ```
pub use self::audio_spec::AudioSpec;

/// What:
///     `mod app_volume_stage;` compiles `src/app_volume_stage.rs`,
///     the stage that applies the app's own volume after the song's level and clamp.
/// Why:
///     The stage is one part of the sound path and its own file keeps `ring_producer.rs` within its budget.
mod app_volume_stage;

/// What:
///     `mod ring_producer_app_volume;` adds `set_app_volume_percent` to the ring producer.
/// Why:
///     Keeping that method in its own file keeps `ring_producer.rs` within its budget.
mod ring_producer_app_volume;

/// What:
///     `mod ring_producer_default;` holds the ring producer's `Default` implementation.
/// Why:
///     Keeping that block in its own file keeps `ring_producer.rs` within its budget.
mod ring_producer_default;

/// The write end of the sample ring with its format,
/// carryover,
/// play gate,
/// staged next song and level movement.
/// What:
///     `mod ring_producer;` compiles `src/ring_producer.rs` as a private part of this crate.
///     Its public names are handed on with the `pub use` below.
/// Why:
///     One part writes samples into the ring and names nothing of a player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./ring_producer";
/// ```
mod ring_producer;

/// What:
///     `mod ring_producer_records;` compiles `src/ring_producer_records.rs`,
///     the plain records of the ring producer.
/// Why:
///     The records stay in a sibling file so each stays under the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./ring_producer_records";
/// ```
mod ring_producer_records;

/// What:
///     `pub use self::ring_producer::RingProducer;` hands the ring producer out of this crate.
///     `RingProducer` writes gained and clamped samples into the ring and keeps the carryover.
/// Why:
///     A player holds one and reads plain values back on its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RingProducer } from "./ring_producer";
/// ```
pub use self::ring_producer::RingProducer;

/// What:
///     `pub use self::ring_producer_records::{ ... };` hands the producer's plain records out of this crate.
///     `RingPush` says how many samples went in and whether the ring is full.
///     `AudibleNext` names the staged song that just became audible.
///     `StagedSong` is the staged song the producer keeps.
/// Why:
///     A player reads the pushed count and the newly audible song by value,
///     on its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AudibleNext, RingPush, StagedSong } from "./ring_producer_records";
/// ```
pub use self::ring_producer_records::{
    AudibleNext,
    RingPush,
    StagedSong,
};

/// What:
///     The speed test of one sound-loop turn through the ring producer.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is,
///     and this one covers the write path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ring-producer-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "ring_producer_speed_tests.rs"]
mod ring_producer_speed_tests;
