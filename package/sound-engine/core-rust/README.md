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

Only the output's underrun meter.
Its text is moved unchanged from `package/music-player/desktop-app/src/audio_meter.rs`,
and its tests from `package/music-player/desktop-app/src/audio_meter_tests.rs`.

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

It names no player,
no file and no track,
and it imports only the standard library.

The rest of the sound engine is still in the desktop player's `Controller`
(`package/music-player/desktop-app/src/controller.rs` and its sibling files):
the sound loop,
the ring producer,
the clock,
the gain movement,
the gapless boundary
and the state for reopening an output.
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

## Android

The Android player does not use this crate yet.
Nothing in `package/music-player/android-app/rust` was changed.
Its worker has code of the same kind
(`src/engine_worker.rs`,
`src/engine_worker_new_ring.rs`,
`src/engine_worker_lost_output.rs`,
`src/engine_worker_late_gain.rs`),
and can take this crate over later,
after the cuts named in the design.

## License

LGPL-3.0-or-later.
The license texts are in `LICENSES/`.
