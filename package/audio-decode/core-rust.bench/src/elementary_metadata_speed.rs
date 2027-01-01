//! Compare complete AAC metadata reads against the pinned demuxer,
//! including cursor restoration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Compare complete AAC metadata reads and source work against the previous demuxer.
//! ```

/// What:
///     `crate::compare_playback_cost::compare_turns` is the shared timing judge that rotates
///     the candidate and control arms,
///     extends overlapping samples and records slowdowns.
/// Why:
///     The metadata duration read must be judged with the same turn rotation and median rule as every D203 case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTurns } from "./compare_playback_cost.ts";
/// ```
use crate::compare_playback_cost::compare_turns;
/// What:
///     `monochromatic_audio_decode::elementary` is the shared library's raw elementary-stream module,
///     including `details`,
///     which reads an ADTS AAC header and returns duration and metadata without a decoder.
///     Its sibling is the playback elementary reader,
///     which decodes audio samples rather than only reading metadata.
/// Why:
///     The candidate arm must measure the complete metadata probe used for File details,
///     not just a duration estimate from playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementary } from "../../../audio-decode/core-rust/src/lib.ts";
/// ```
use monochromatic_audio_decode::elementary;
/// What:
///     `TakeATurn` is the trait the shared comparison helper calls to run one timed turn of one arm.
///     Its `take_a_turn` method receives the arm number and returns this turn's durations.
/// Why:
///     Implementing it lets `compare_turns` time this metadata batch in rotating candidate and control arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TakeATurn } from "../../../speed-comparison-in-turns/core-rust/src/taking_turns.ts";
/// ```
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
/// What:
///     `std` is Rust's standard library.
///     `hint::black_box` hides the timed result from the optimizer.
///     `io::Cursor` wraps an in-memory byte slice as a seekable reader;
///     `Read` and `Seek` are its traits;
///     `SeekFrom` names a seek target;
///     `io::Result` is the return type `Read` and `Seek` use.
///     `Arc` is a shared owning pointer,
///     `AtomicUsize` is a thread-safe unsigned counter,
///     and `Ordering` selects atomic memory ordering.
///     `Duration` and `Instant` are the monotonic timing types.
///     Their siblings are a borrowed slice instead of `Cursor`,
///     a plain `usize` instead of an atomic,
///     and `SystemTime` instead of the monotonic `Instant`,
///     which can jump when the wall clock changes.
/// Why:
///     The test times an in-memory source,
///     shares its read counters across the instrumented handle,
///     and uses relaxed atomics because the counts carry no other shared state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { performance } from "node:perf_hooks";
/// import { Readable } from "node:stream";
/// // Built in: `blackBox` is a benchmark fence, and `BigInt` counters stand in for atomics.
/// ```
use std::{
    hint::black_box,
    io::{
        Cursor,
        Read,
        Seek,
        SeekFrom,
    },
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
    },
};
/// What:
///     `symphonia` is the pinned previous-player reader library.
///     `formats::TrackType` selects the audio track kind,
///     `formats::probe::Hint` carries probe hints (empty here),
///     `io::MediaSource` is its source trait with seekability and length questions,
///     and `io::MediaSourceStream` wraps a source for its probe.
/// Why:
///     The control arm must run the previous demuxer's own ADTS metadata probe on the same bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no Node equivalent; this control runs the Rust crate the previous player used.
/// ```
use symphonia::core::{
    formats::{
        TrackType,
        probe::Hint,
    },
    io::{
        MediaSource,
        MediaSourceStream,
    },
};

/// What:
///     `Counts` is the test's instrument record of how much source work the backing cursor was asked to do.
///     `reads` counts read calls,
///     `bytes` counts bytes returned,
///     and `seeks` counts seek calls.
///     Each field is an `AtomicUsize` so a handle and its test can share the counts without a lock;
///     `#[derive(Default)]` gives all three zero,
///     matching `AtomicUsize::new(0)`.
/// Why:
///     The test proves the complete metadata probe does no more reads,
///     bytes or seeks than the previous demuxer,
///     not only that its elapsed time is not slower.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Counts = { reads: number; bytes: number; seeks: number };
/// ```
#[derive(Default)]
struct Counts {
    /// What:
    ///     `reads: AtomicUsize` is the number of read calls made on the test source.
    ///     Its sibling `usize` is the plain value it counts;
    ///     the atomic is needed because the source shares it.
    /// Why:
    ///     Counting calls separately from bytes shows a reader that makes one large read instead of many small ones.
    reads: AtomicUsize,
    /// What:
    ///     `bytes: AtomicUsize` is the total number of bytes returned by those read calls.
    /// Why:
    ///     A probe could make the same number of reads yet copy more data;
    ///     this count catches that.
    bytes: AtomicUsize,
    /// What:
    ///     `seeks: AtomicUsize` is the number of seek calls made on the test source.
    /// Why:
    ///     The complete probe is expected to restore its cursor without doing extra seeks,
    ///     and the test compares that work against the width of the previous reader.
    seeks: AtomicUsize,
}
/// What:
///     `Counted<'a>` is a seekable in-memory source that increments `Counts` on every read and seek.
///     `data: Cursor<&'a [u8]>` is the borrowed byte slice being read,
///     and `counts: Arc<Counts>` is the shared instrument record cloned from the test.
///     Its sibling is a plain `Cursor<&[u8]>`,
///     which behaves identically but records nothing.
/// Why:
///     The test must measure the same source work a held-file snapshot presents while observing every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Counted = { data: Cursor; counts: Counts };
/// ```
struct Counted<'a> {
    /// What:
    ///     `data: Cursor<&'a [u8]>` reads and seeks over the borrowed fixture slice.
    ///     Its sibling `Vec<u8>` would own the bytes;
    ///     the fixture lives for the whole test.
    /// Why:
    ///     Both players receive identical in-memory bytes through the same seekable cursor interface.
    data: Cursor<&'a [u8]>,
    /// What:
    ///     `counts: Arc<Counts>` shares the read,
    ///     byte and seek counters with the test's local handle.
    ///     Its sibling `Rc<Counts>` cannot cross threads,
    ///     while `Arc` is safe to share and clone.
    /// Why:
    ///     The test keeps a clone after handing the source to the player so it can read the counts after the call.
    counts: Arc<Counts>,
}
/// What:
///     The `impl Read for Counted<'_>` block counts each source read and the bytes it returned.
/// Why:
///     The test compares complete-probe source work against the previous demuxer's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Counted.read(bytes): data.read(bytes), then reads += 1 and bytes += n.
/// ```
impl Read for Counted<'_> {
    /// What:
    ///     `read` calls the inner cursor with `bytes`,
    ///     then adds one to `reads` and `n` to `bytes` using `Ordering::Relaxed`,
    ///     and returns `Ok(n)`.
    ///     The `?` on the cursor read returns an error before counting an unsuccessful read.
    /// Why:
    ///     A read that failed did not deliver bytes,
    ///     and the counters must reflect actual source work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(bytes: Uint8Array): number {
    ///   const n = this.data.read(bytes);
    ///   this.counts.reads += 1;
    ///   this.counts.bytes += n;
    ///   return n;
    /// }
    /// ```
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> std::io::Result<usize> {
        // Read from the borrowed in-memory fixture cursor.
        let n = self.data.read(bytes)?;
        // Count this successful read call and the bytes it returned.
        self.counts.reads.fetch_add(1, Ordering::Relaxed);
        self.counts.bytes.fetch_add(n, Ordering::Relaxed);
        // Return the byte count to the player.
        return Ok(n);
    }
}
/// What:
///     The `impl Seek for Counted<'_>` block counts each seek call before forwarding it to the cursor.
/// Why:
///     The probe must not add seeks beyond the previous demuxer's source work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Counted.seek(target): seeks += 1, then return data.seek(target).
/// ```
impl Seek for Counted<'_> {
    /// What:
    ///     `seek` adds one to `seeks` with `Ordering::Relaxed`,
    ///     then calls `self.data.seek(target)`
    ///     and returns its new position or error.
    /// Why:
    ///     Counting before the move records every attempted seek,
    ///     even one that fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(target: SeekFrom): number {
    ///   this.counts.seeks += 1;
    ///   return this.data.seek(target);
    /// }
    /// ```
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> std::io::Result<u64> {
        // Count the seek before forwarding the position move.
        self.counts.seeks.fetch_add(1, Ordering::Relaxed);
        return self.data.seek(target);
    }
}
/// What:
///     The `impl MediaSource for Counted<'_>` block tells the previous demuxer the source is seekable
///     and reports the fixture's full length.
/// Why:
///     The control demuxer must see the same source capabilities as a held-file snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Counted is seekable and reports data.length.
/// ```
impl MediaSource for Counted<'_> {
    /// What:
    ///     `is_seekable` answers true because the in-memory cursor supports random access.
    /// Why:
    ///     A held-file snapshot is seekable,
    ///     and the previous demuxer chooses its ADTS scan strategy from this answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isSeekable(): boolean { return true; }
    /// ```
    fn is_seekable(&self) -> bool {
        // An in-memory cursor can always seek.
        return true;
    }
    /// What:
    ///     `byte_len` reports `Some(self.data.get_ref().len() as u64)`,
    ///     the full fixture length widened to `u64`.
    /// Why:
    ///     The previous demuxer uses the length to estimate duration without reading the whole stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// byteLen(): number { return this.data.bytes.length; }
    /// ```
    fn byte_len(&self) -> Option<u64> {
        // Report the full cursor slice length as a present byte count.
        return Some(self.data.get_ref().len() as u64);
    }
}
/// What:
///     `original` runs the previous demuxer's ADTS AAC metadata probe on one source and returns duration in seconds.
///     `input: impl MediaSource` accepts any source implementing that trait by value.
///     It wraps the input in `MediaSourceStream`,
///     probes with an empty `Hint`,
///     selects the first audio track,
///     reads the audio sample rate,
///     and divides `track.num_frames.unwrap_or(0)` by that rate.
/// Why:
///     This is the control for File details' complete AAC metadata read,
///     estimating duration without allocating a decoder as the previous player did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function original(input: MediaSource): number {
///   const reader = probe(new Hint(), new MediaSourceStream(input));
///   const track = reader.firstTrackKnownCodec(TrackType.Audio);
///   const rate = track.codecParams?.audio()?.sampleRate;
///   return (track.numFrames ?? 0) / rate;
/// }
/// ```
fn original(input: impl MediaSource) -> f64 {
    // What:
    //     `MediaSourceStream::new(Box::new(input), Default::default())` boxes the source and wraps it
    //     in the previous player's buffered source stream with default options.
    // Why:
    //     The previous demuxer's probe expects this stream wrapper around any `MediaSource`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const media = new MediaSourceStream(input);
    // ```
    let media = MediaSourceStream::new(Box::new(input), Default::default());
    // What:
    //     `symphonia::default::get_probe().probe(&Hint::new(), media, ...)`
    //     detects the elementary stream; `.expect("AAC probe")` fails the test if the probe refuses it.
    // Why:
    //     The control must run the previous player's actual probe and track selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = probe(new Hint(), media);
    // ```
    let reader = symphonia::default::get_probe()
        .probe(&Hint::new(), media, Default::default(), Default::default())
        .expect("AAC probe");
    // What:
    //     `reader.first_track_known_codec(TrackType::Audio).expect("audio track")` selects the audio track.
    // Why:
    //     The fixture is raw AAC with one audio stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const track = reader.firstTrackKnownCodec(TrackType.Audio);
    // ```
    let track = reader
        .first_track_known_codec(TrackType::Audio)
        .expect("audio track");
    // What:
    //     `track.codec_params.as_ref().and_then(|p| return p.audio()).and_then(|p| return p.sample_rate)`
    //     extracts the optional sample rate from the audio codec parameters;
    //     `.expect("clock")` fails the test when no rate is known.
    // Why:
    //     Duration conversion divides the frame count by the sample rate, and a zero or missing rate is unusable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rate = track.codecParams?.audio()?.sampleRate;
    // ```
    let rate = track
        .codec_params
        .as_ref()
        .and_then(|p| return p.audio())
        .and_then(|p| return p.sample_rate)
        .expect("clock");
    // What:
    //     `track.num_frames.unwrap_or(0) as f64 / f64::from(rate)` converts the optional frame count to a float
    //     and divides by the widened sample rate, returning seconds.
    // Why:
    //     The previous demuxer reports duration as frames divided by rate, the value the test compares with `current`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (track.numFrames ?? 0) / rate;
    // ```
    return track.num_frames.unwrap_or(0) as f64 / f64::from(rate);
}
/// What:
///     `current` runs the shared complete metadata probe on one seekable source and returns duration in seconds.
///     `mut input: impl Read + Seek` takes any seekable reader by value and allows the probe to move it;
///     `elementary::details(&mut input)` returns `io::Result<Option<Details>>`.
///     `.expect("metadata")` unwraps the result,
///     `.expect("AAC")` unwraps the format match,
///     and `.duration_secs` reads the duration.
/// Why:
///     This is the candidate arm for the complete AAC metadata read,
///     and its own unit test proves it restores the cursor even after unsupported input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function current(input: Readable & Seekable): number {
///   return elementary.details(input).unwrap().aac.durationSecs;
/// }
/// ```
fn current(mut input: impl Read + Seek) -> f64 {
    // What:
    //     `elementary::details(&mut input)` reads the metadata through a mutable borrow,
    //     `.expect("metadata")` unwraps the `io::Result`, `.expect("AAC")` unwraps the `Option`,
    //     and `.duration_secs` reads the resulting duration field.
    // Why:
    //     The candidate probe must be the same `details` call File details uses,
    //     and the fixture is known to be AAC.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return elementary.details(input)!.aac!.durationSecs;
    // ```
    return elementary::details(&mut input)
        .expect("metadata")
        .expect("AAC")
        .duration_secs;
}
/// What:
///     `Batch<'a>` holds one metadata workload's fixture bytes for the shared timing helper.
///     `&'a [u8]` is a borrowed byte slice,
///     and the unnamed tuple field is the only piece of batch state.
///     Its sibling is a struct with named fields,
///     which is unnecessary for one field.
/// Why:
///     `TakeATurn` needs a value that can reconstruct a fresh cursor on every pass and time the metadata probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Batch = { bytes: Uint8Array };
/// ```
struct Batch<'a>(
    /// What:
    ///     `&'a [u8]` borrows the fixture bytes for this batch's lifetime.
    ///     Its sibling `Vec<u8>` would own a copy;
    ///     the fixture is already owned by the test.
    /// Why:
    ///     Each turn builds fresh cursors over the same immutable bytes without copying them.
    &'a [u8],
);
/// What:
///     The `impl TakeATurn for Batch<'_>` block runs one timed turn of metadata probes on fresh cursors.
/// Why:
///     The shared comparison helper rotates this batch through the candidate and control arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Batch implements TakeATurn.
/// ```
impl TakeATurn for Batch<'_> {
    /// What:
    ///     `take_a_turn` runs 512 passes of the metadata probe for the given arm.
    ///     `Instant::now()` starts the timer;
    ///     each pass creates `Cursor::new(black_box(self.0))`,
    ///     calls `current` when `arm == 1` (the candidate) and `original` otherwise,
    ///     and wraps the result in `black_box`.
    ///     `vec![start.elapsed()]` returns the turn's duration.
    /// Why:
    ///     512 in-memory probes amortize timer overhead across one measured turn,
    ///     and a fresh cursor per pass prevents cross-arm cursor position from affecting the next pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeATurn(arm: number): Duration[] {
    ///   const start = performance.now();
    ///   for (let i = 0; i < 512; i++) {
    ///     const reader = new Cursor(blackBox(this.bytes));
    ///     blackBox(arm === 1 ? current(reader) : original(reader));
    ///   }
    ///   return [performance.now() - start];
    /// }
    /// ```
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        // What:
        //     `let start = Instant::now()` records the turn's monotonic start time.
        // Why:
        //     The shared helper compares elapsed durations between rotated arms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = performance.now();
        // ```
        let start = Instant::now();
        // What:
        //     `for _ in 0..512` repeats the probe 512 times in this turn;
        //     `Cursor::new(black_box(self.0))` creates a fresh cursor over opaque fixture bytes,
        //     and `black_box(if arm == 1 { current(reader) } else { original(reader) })`
        //     runs the candidate on arm 1 and the control on other arms, keeping the result opaque.
        // Why:
        //     Each pass starts at byte zero, and the arm number selects exactly one player's probe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 512; i++) {
        //   const reader = new Cursor(blackBox(this.bytes));
        //   blackBox(arm === 1 ? current(reader) : original(reader));
        // }
        // ```
        for _ in 0..512 {
            let reader = Cursor::new(black_box(self.0));
            black_box(if arm == 1 {
                current(reader)
            } else {
                original(reader)
            });
        }
        // What:
        //     `vec![start.elapsed()]` returns a one-element vector with the elapsed turn time.
        // Why:
        //     `TakeATurn` reports one duration per phase in a turn; this batch has one phase.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [performance.now() - start];
        // ```
        return vec![start.elapsed()];
    }
}

/// What:
///     `#[cfg(test)] #[path = "elementary_metadata_speed_tests.rs"] mod tests;`
///     declares this file's sidecar test module,
///     compiled only for tests and found beside this file.
/// Why:
///     The package rule keeps unit tests in sidecars while the test can reach the private `Batch`,
///     `Counted` and counters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./elementary_metadata_speed_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "elementary_metadata_speed_tests.rs"]
mod tests;
