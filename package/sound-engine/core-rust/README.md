# monochromatic-sound-engine

Status:
unapproved and non-final.
Written by Claude on 2026-12-25T18:18:58-05:00.
The owner has not accepted this crate or this text.

The sound engine of the music players,
in the pieces that name nothing of a player.

The owner's decision D154
(`package/music-player/design/decisions.md`) says that a part that can stand on its own becomes a package of its own,
and that every user moves onto it instead of copying it.
The design
(`doc/planning/music-player-desktop-the-sound-on-a-thread-of-its-own.md`,
section "Whether the sound engine could be a package of its own") names this crate's home here.

## What this crate holds today

The output's underrun meter,
the per-sample gain and clamp,
frame-to-seconds conversion,
the audible playback clock,
the ring's producer,
the format of a decoded stream,
and the keeper of a lost sound output.
The meter,
the gain and the conversion moved from
`package/music-player/desktop-app/src/audio_meter.rs` and `playback.rs`;
the clock moved from `playback_clock.rs`,
and its tests moved with it.

- `AudioMeter`:
  the atomic counters a realtime callback writes with no lock and no allocation.
- `MeterSnapshot`:
  one plain copy of those counters,
  and `since` gives the change between two copies.
- `MeterReporter`:
  decides when the counters are read at most once per `REPORT_INTERVAL`,
  and returns a change only when something moved.
- `REPORT_INTERVAL`:
  the shortest gap between two reports.
- `process_sample`:
  applies a track's normalization gain and clamps one sample to the legal PCM range.
- `frames_to_secs`:
  converts a frame count to seconds and returns zero for an unknown rate.
- `PlaybackClock`:
  holds the audible position,
  the gapless boundary
  and the drain hold of one ring,
  from the pushed and still-queued frames.
- `frames_of_samples`:
  converts a sample count to whole frames.
- `POSITION_EMIT_INTERVAL_SECS`:
  the minimum audible progress between two position updates.
- `Flow`:
  whether an open stream takes samples,
  waits for a device
  or has not begun.
- `SoundOutput`:
  what the engine asks of a sound output.
- `OpenSoundOutput`:
  the function type that opens one.
- `OutputError`:
  the failure an open or stream build returns.
- `OutputKeeper`:
  owns the open output,
  the opener,
  the ring's home and the recovery state,
  and opens a lost output again on a helper thread.
- `OutputNotice`:
  one thing the player must do or tell after a keeper call.
- `PausedOutput`:
  whether a paused player keeps trying or tries once.
- `AudioSpec`:
  the stream's rate,
  channel count and length,
  re-exported from `truepeak-core`.
- `RingProducer`:
  the ring's write end with its format,
  the carryover samples not yet written,
  whether the track plays,
  the staged next song as an opaque ticket,
  and the slow level change of `truepeak-core`'s `LateGainChange`.
  `level_chunk` applies that level and the clamp to a chunk,
  and `push_chunk` writes a chunk as it is;
  `new_ring` takes the ring's capacity in samples from its caller.
- `RingPush`:
  how many samples a push wrote and whether the ring is full.
- `AudibleNext`:
  the staged song's ticket and format once it became audible.
- `StagedSong`:
  the staged next song's ticket,
  formats and the audible track's saved level.

These name no player,
no file and no track;
the meter imports only the standard library,
the clock uses the gain and conversion helpers of this crate,
the output module takes the ring's read end from `sound-output-recovery`,
and the keeper uses `tracing` and the shared waits.

The rest of the sound engine is still in the desktop player's `Controller`
(`package/music-player/desktop-app/src/controller.rs` and its sibling files):
the sound loop,
the decoder,
and the gapless boundary's orchestration.
Each of those needs a cut or a trait before it can move here.

## Use

```rust
//! Report one second of an audio output's underrun counters.
// example/underrun-report.rs

/// Import the meter and its reporter.
use monochromatic_sound_engine::{
    AudioMeter,
    MeterReporter,
};
/// Import a point in time.
use std::time::Instant;

/// Read the meter once when a report is due.
fn report(
    meter: &AudioMeter,
    reporter: &mut MeterReporter,
    now: Instant,
) {
    let change = reporter.take_change(now, || return meter.snapshot());
    if let Some(change) = change {
        assert_eq!(change.short_callbacks, 0);
    }
}
```

`AudioMeter::new` starts every counter at zero.
The realtime callback calls `record_short` and `record_buffer`.
`AudioMeter::snapshot` reads every counter once,
off the realtime path.
`MeterReporter::take_change` asks the meter only when the report interval has passed,
and returns a change only when the underrun count moved or the buffer sizes were not announced yet.

## Speed tests

`src/audio_meter_speed_tests.rs` times reading one report over a series of meter changes
at one length and at four times that length,
using `package/time-growth-with-input-size/core-rust`.
The test fails when the time grows much faster than the number of changes.
`src/ring_producer_speed_tests.rs` times one sound-loop turn through `RingProducer`
in alternating before and after blocks against the old direct push,
and reports the median ratio and its range.

## Android

The Android player's sound worker uses this crate's `RingProducer`
for its ring's write end,
carryover samples and pushes
(`src/engine_worker_state.rs`,
`src/engine_worker.rs`,
`src/engine_worker_new_ring.rs`,
`src/engine_worker_load_output.rs`).
Its audio callback applies the late gain through `CallbackGain`,
so the worker pushes chunks as they are with `push_chunk`,
and Android keeps its own `8192`-sample ring floor,
stream closing and lost-output ask counting.
The rest of Android's worker is still its own until the cuts named in the design.

## License

LGPL-3.0-or-later.
The license texts are in `LICENSES/`.
