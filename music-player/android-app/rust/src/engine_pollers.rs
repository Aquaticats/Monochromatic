//! What Kotlin polls from the playing engine:
//! position,
//! duration,
//! whether sound is playing or ended,
//! and the counters of failures and handled loads.
//! These read-only methods live in their own file so `engine.rs` stays within the code-line budget.

/// What:
///      `use super::{Engine, MILLIS_PER_SEC};`.
///      This imports the handle type whose shared state these methods read,
///      and the milliseconds-in-a-second constant `duration_sec` divides by.
/// Why:
///      Each method is a read-only borrow of `Engine`,
///      and `duration_sec` converts stored milliseconds into seconds with that constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Engine, MILLIS_PER_SEC } from "./engine";
/// ```
use super::{
    Engine,
    MILLIS_PER_SEC,
};

/// What:
///      `use std::sync::atomic::Ordering;`
///      imports the memory-ordering enum for the atomic loads of the shared control state.
/// Why:
///      Every poller reads shared atomics with `Ordering::Acquire` so it sees the worker's latest `Release` writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JS Atomics operations also take an ordering argument.
/// ```
use std::sync::atomic::Ordering;

/// What:
///      `impl Engine { ... }` holds the read-only state pollers Kotlin calls while a track plays.
/// Why:
///      Keep the engine's read-only queries in one place,
///      away from the methods that change play intent or queue commands,
///      so both files stay under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Engine { positionSec, durationSec, isPlaying, isEnded, readStopped, ... }
/// ```
impl Engine {
    /// What:
    ///      `pub fn position_sec(&self) -> f64`.
    ///  A read-only-borrow poller returning the current playback position in seconds as an `f64` (the wide double;
    ///           sibling `f32` would lose precision for long-running positions).
    /// Why:
    ///       Kotlin polls this for the progress bar;
    ///  0 when nothing is loaded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// positionSec(): number { ... }
    /// ```
    pub fn position_sec(&self) -> f64 {
        // A seek the worker has not taken up yet is the position now: the track it belongs to may not have
        // published its frames, or the worker may not have applied the seek, so the plain frames read as 0.
        let requested = self.control.seeks_requested.load(Ordering::Acquire);
        let handled = self.control.seeks_handled.load(Ordering::Acquire);
        if requested > handled {
            return f64::from_bits(self.control.owed_seek_bits.load(Ordering::Acquire));
        }
        // What:     `let rate = self.control.rate.load(Ordering::Acquire);`. `.load(
        //           Ordering::Acquire)` atomically READS the sample rate. `Ordering::Acquire`
        //           means "and make visible all writes the writer published with a matching
        //           `Release`" (sibling `Relaxed` would not establish that ordering).
        // Why:      We need the rate to convert frames into seconds, and `Acquire` ensures
        //           we see a coherent set of `rate`/`start_frame`/`frames_played`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = Atomics.load(this.control.rate, 0);
        // ```
        let rate = self.control.rate.load(Ordering::Acquire);
        // What:     `if rate == 0 { return 0.0; }`. A plain guard: if no track is loaded
        //           (rate is the 0 sentinel), early-`return` the float `0.0`. `0.0` is an
        //           `f64` literal (a float, matching the return type, not the integer `0`).
        // Why:      Avoid dividing by zero and report "no position" cleanly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rate === 0) return 0;
        // ```
        if rate == 0 {
            return 0.0;
        }
        // What:     `let frames = self.control.start_frame.load(Ordering::Acquire) +
        //           self.control.frames_played.load(Ordering::Acquire);`. Two atomic
        //           `.load(Ordering::Acquire)` reads (the seek base and frames played),
        //           added with plain `+`. Both use `Acquire` so the pair is coherent with
        //           the worker/callback's `Release` writes.
        // Why:      Absolute position = where the stream started (the seek target) plus how
        //           many frames have played since.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames =
        //   Atomics.load(this.control.startFrame, 0) + Atomics.load(this.control.framesPlayed, 0);
        // ```
        let frames = self.control.start_frame.load(Ordering::Acquire)
            + self.control.frames_played.load(Ordering::Acquire);
        // What:     `frames as f64 / rate as f64`. `frames as f64` and `rate as f64` are
        //           explicit numeric CASTS from the unsigned 64-bit integers to `f64`
        //           floats (the `as` keyword); `/` is then floating-point division. No
        //           trailing `;`, so this is the tail expression and the return value.
        // Why:      Cast to float so the division yields fractional seconds, not truncated
        //           integer division.
        // Gotcha:   `as f64` on a `u64` can lose precision for astronomically huge frame
        //           counts, but real audio never reaches that range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return frames / rate; // both already floats in TS
        // ```
        return frames as f64 / rate as f64;
    }

    /// What:
    ///      `pub fn duration_sec(&self) -> f64`.
    ///  A read-only-borrow poller returning the loaded track's duration in seconds as an `f64`.
    /// Why:
    ///       Kotlin polls this for the progress bar's total length;
    ///  0 when unknown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSec(): number { ... }
    /// ```
    pub fn duration_sec(&self) -> f64 {
        // What:     `self.control.duration_ms.load(Ordering::Acquire) as f64 /
        //           MILLIS_PER_SEC`. `.load(Ordering::Acquire)` atomically reads the
        //           duration in milliseconds; `as f64` CASTS that `u64` to a float; `/
        //           MILLIS_PER_SEC` divides by 1000.0 to get seconds. Tail expression, so
        //           it is the return value.
        // Why:      Convert the stored milliseconds into the seconds Kotlin's UI expects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Atomics.load(this.control.durationMs, 0) / MILLIS_PER_SEC;
        // ```
        return self.control.duration_ms.load(Ordering::Acquire) as f64 / MILLIS_PER_SEC;
    }

    /// What:
    ///      `pub fn is_playing(&self) -> bool`.
    ///  A read-only-borrow poller returning a plain `bool`:
    ///  whether the engine is ACTUALLY sounding (playing and not yet ended),
    ///  which differs from `play_when_ready` (mere intent).
    /// Why:
    ///       Kotlin polls this to know if sound is really coming out right now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isPlaying(): boolean { ... }
    /// ```
    pub fn is_playing(&self) -> bool {
        // What:     `self.control.playing.load(Ordering::Acquire) &&
        //           !self.control.ended.load(Ordering::Acquire)`. Two atomic
        //           `.load(Ordering::Acquire)` reads combined with `&&` (boolean AND). The
        //           `!` before the second is boolean NOT: "playing AND not ended". The third asks
        //           that a track is loaded (rate 0 means none), the fourth that the output has not been
        //           refused. Tail expression, so it is the return value.
        // Why:      A track that played to its end is "not playing" even though the play
        //           gate may still be set, so we AND in `!ended`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (
        //   Atomics.load(this.control.playing, 0) && !Atomics.load(this.control.ended, 0)
        // );
        // ```
        return self.control.playing.load(Ordering::Acquire)
            && !self.control.ended.load(Ordering::Acquire)
            && self.control.rate.load(Ordering::Acquire) != 0
            && !self.control.output_refused.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn is_ended(&self) -> bool`.
    ///  A read-only-borrow poller returning a plain `bool`:
    ///  whether the loaded track has played through to its end.
    /// Why:
    ///       Kotlin's poller de-duplicates this into a single `onTrackEnded` callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isEnded(): boolean { ... }
    /// ```
    pub fn is_ended(&self) -> bool {
        // What:     `self.control.ended.load(Ordering::Acquire)`. A single atomic
        //           `.load(Ordering::Acquire)` of the `ended` flag. Tail expression, so it
        //           is the return value.
        // Why:      Report whether the callback has marked the track finished.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Atomics.load(this.control.ended, 0);
        // ```
        return self.control.ended.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn read_stopped(&self) -> bool` borrows the engine read-only (`&self`) and answers yes or no.
    /// Why:
    ///      Kotlin has to know that the sound stopped because the file could not be read:
    ///      decoding failed,
    ///      and the callback has played out what it had and taken its one pause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readStopped(): boolean { return this.control.readFailed && !this.control.pauseForFailedRead; }
    /// ```
    pub fn read_stopped(&self) -> bool {
        return self.control.read_failed.load(Ordering::Acquire)
            && !self.control.pause_for_failed_read.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn handled_load(&self) -> u64`,
    ///      the number of the last load the worker finished with.
    pub fn handled_load(&self) -> u64 {
        return self.control.handled_load.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn failed_load(&self) -> u64`.
    ///  A read-only-borrow poller returning the sequence number of the most
    ///           recent queued load that the worker could not open for playback,
    ///  or 0 when none has failed.
    /// Why:
    ///       Kotlin compares it with the number of loads it has queued,
    ///  and reports the load failure
    ///           when the failed one is the load it is still waiting for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failedLoad(): number { ... }
    /// ```
    pub fn failed_load(&self) -> u64 {
        // What:     `self.control.failed_load.load(Ordering::Acquire)`. One atomic load; tail expression.
        // Why:      Report the worker's last load failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Atomics.load(this.control.failedLoad, 0);
        // ```
        return self.control.failed_load.load(Ordering::Acquire);
    }

    /// How many times so far the output stayed away long enough for the app to be told.
    /// Kotlin compares it with the count it saw last.
    pub fn output_failures(&self) -> u64 {
        return self.control.output_failures.load(Ordering::Acquire);
    }

    /// Whether the latest attempt to open the output was refused.
    pub fn output_missing(&self) -> bool {
        return self.control.output_refused.load(Ordering::Acquire);
    }

    /// Whether the failure last counted followed a play,
    /// a seek or a load,
    /// so that someone waits for the answer.
    pub fn output_failure_was_asked(&self) -> bool {
        return self.control.output_failure_asked.load(Ordering::Acquire);
    }
}
