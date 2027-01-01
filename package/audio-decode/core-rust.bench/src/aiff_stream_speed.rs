//! Compare first sound with a partially available file and the complete streaming peak scan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function check(name: string, bytes: Uint8Array, failures: string[]): void;
//! ```

/// What:
///     `super` is the parent `aiff_speed_tests` module.
///     From it this file imports the generated fixture's channel count `CHANNELS`,
///     frame count `FRAMES` and packet length `PACKET`.
///     `CHANNELS` is the stereo count,
///     `FRAMES` is the number of frames the fixture generator produced,
///     and `PACKET` is the packet length the previous player and shared reader compare.
/// Why:
///     The timing batch sizes its passes from the same fixture dimensions the generator used,
///     so held first-sound and peak-scan turns do equal-sized work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHANNELS, FRAMES, PACKET } from "./aiff_speed_tests.ts";
/// ```
use super::{
    CHANNELS,
    FRAMES,
    PACKET,
};
/// What:
///     `crate::compare_playback_cost::compare_turns` is the shared timing judge.
///     It rotates the candidate and two control copies,
///     extends the sample when their ranges overlap,
///     and records a failure when the candidate median is slower than either control.
/// Why:
///     This test must use the same turn rotation and median rule as every other D203 comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTurns } from "./compare_playback_cost.ts";
/// ```
use crate::compare_playback_cost::compare_turns;
/// What:
///     `monochromatic_audio_decode::playback` is the shared player's format dispatch.
///     `Access` chooses `Held` for a partial source and `Complete` for a whole file,
///     and `Opened::open` probes the source into a playable `Track`.
///     Their siblings are the lower-level format readers,
///     which this test does not call directly.
/// Why:
///     The candidate arm must use the production playback path with the correct access policy for each phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, Opened } from "../../../audio-decode/core-rust/src/playback.ts";
/// ```
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
};
/// What:
///     `monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn` is the trait the shared
///     comparison helper calls to run one timed turn of one arm.
///     Its `take_a_turn` method takes the arm number and returns the durations recorded in that turn.
///     Its sibling is the comparison helper that rotates arms,
///     not this trait.
/// Why:
///     Implementing `TakeATurn` lets `compare_turns` time this test's `Batch` in rotating arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TakeATurn } from "../../../speed-comparison-in-turns/core-rust/src/taking_turns.ts";
/// ```
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
/// What:
///     `std` is Rust's standard library.
///     `hint::black_box` prevents the compiler from optimizing away the timed result.
///     `io` holds the `Read` and `Seek` traits,
///     the `io::Result` type and the `ErrorKind` enum.
///     `io::Cursor` wraps an in-memory byte slice as a seekable reader.
///     `ErrorKind::WouldBlock` is the cancellation category a held source returns when a read would wait for the drive.
///     `SeekFrom` names an absolute or relative seek position.
///     `Duration` and `Instant` are the monotonic timing types used per turn.
/// Why:
///     The test source reads from memory,
///     signals a held prefix boundary with `WouldBlock`,
///     and measures each batch with `Instant::now` and `elapsed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { performance } from "node:perf_hooks";
/// import { Readable } from "node:stream";
/// // Built in: `blackBox` is a benchmark fence, and `Error` kinds name WouldBlock.
/// ```
use std::{
    hint::black_box,
    io::{
        self,
        Cursor,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
    time::{
        Duration,
        Instant,
    },
};
/// What:
///     `symphonia` is the project's pinned previous-player reader and decoder library.
///     `codecs::audio::AudioDecoderOptions` configures the audio decoder without extra options.
///     `formats::TrackType` names the kind of track to select,
///     here `Audio`.
///     `formats::probe::Hint` supplies probe hints,
///     here an empty hint because the bytes are self-describing.
///     `io::MediaSource` is Symphonia's source trait that says whether a source is seekable and how long it is,
///     and `MediaSourceStream` wraps that source for the previous player's probe.
///     Their siblings are the shared player's `MediaSource` and `Opened`,
///     used by the candidate arm.
/// Why:
///     The control arm must run the exact previous-player types and decode path,
///     kept separate from the shared library under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no Node equivalent; this control runs the Rust crate the previous player used.
/// ```
use symphonia::core::{
    codecs::audio::AudioDecoderOptions,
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
///     `truepeak_core::TruePeakMeter` is the shared true-peak meter that scans decoded interleaved samples.
///     Its sibling is the desktop player's `Pipe`,
///     which reads reference samples rather than measuring peaks.
/// Why:
///     The peak phase must compare the same meter output on the same samples for both players.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TruePeakMeter } from "../../../music-player/truepeak-core/src/lib.ts";
/// ```
use truepeak_core::TruePeakMeter;

/// What:
///     `File<'a>` is the in-memory test source used for both the held-prefix and complete phases.
///     `cursor` reads the visible byte prefix,
///     and `length` is the full fixture length used to decide whether the source is seekable and what its declared size is.
///     Its sibling `Cursor<&[u8]>` alone would always present only the prefix length,
///     while this wrapper keeps the declared full size so a held read can report `WouldBlock` at the prefix boundary.
/// Why:
///     The device exposes only the first half of a file while its head is held,
///     and the source must still tell the reader the full file length without allowing it to seek past the visible prefix.
///     When the whole file is visible,
///     the same wrapper reports itself seekable for the complete peak scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type File = { cursor: Cursor; length: number };
/// ```
struct File<'a> {
    /// What:
    ///     `cursor: Cursor<&'a [u8]>` reads and seeks over the visible byte slice,
    ///     borrowing the fixture bytes for the lifetime `'a`.
    ///     Its sibling `Vec<u8>` would own a copy;
    ///     the fixture bytes live for the whole test.
    /// Why:
    ///     Both phases read the same in-memory fixture without copying it,
    ///     and `cursor` gives the current position and end of the visible prefix.
    cursor: Cursor<&'a [u8]>,
    /// What:
    ///     `length: usize` is the full fixture's byte length,
    ///     which equals the visible slice's length in the complete phase and is twice it in the held phase.
    ///     Its sibling `u64` is what the source trait reports,
    ///     while `usize` indexes the slice.
    /// Why:
    ///     The held source must report the full size to the decoder yet return `WouldBlock` when the visible prefix ends.
    length: usize,
}

/// What:
///     The `impl Read for File<'_>` block supplies the test source's byte read,
///     returning `WouldBlock` when the visible prefix ends before the declared full length.
/// Why:
///     A held source's missing tail is a temporary wait rather than end-of-stream,
///     and the shared decoder treats `WouldBlock` as cancellation instead of EOF.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // File.read(target): bytes, or throws WouldBlock past the held prefix.
/// ```
impl Read for File<'_> {
    /// What:
    ///     `read` copies bytes from the cursor into `target`.
    ///     `self.cursor.read(target)?` returns the count or its own error;
    ///     if the target is non-empty,
    ///     the count is zero,
    ///     and `self.length` differs from the visible prefix length,
    ///     it returns an `ErrorKind::WouldBlock` `io::Error` instead of zero.
    /// Why:
    ///     Zero would tell the shared decoder the file ended,
    ///     while a held-prefix miss must signal that more bytes could still come from the drive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(target: Uint8Array): number {
    ///   const count = this.cursor.read(target);
    ///   if (target.length > 0 && count === 0 && this.length !== this.cursor.ref.length) throw WouldBlock;
    ///   return count;
    /// }
    /// ```
    fn read(
        &mut self,
        target: &mut [u8],
    ) -> io::Result<usize> {
        // What:
        //     `self.cursor.read(target)?` reads from the borrowed in-memory slice and propagates a cursor error.
        // Why:
        //     The visible prefix comes from the cursor; only the boundary case below changes the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = this.cursor.read(target);
        // ```
        let count = self.cursor.read(target)?;
        // What:
        //     The condition is true when the caller asked for bytes but the cursor returned none,
        //     and the declared full length is larger than the visible prefix's length.
        //     `ErrorKind::WouldBlock.into()` converts the error category into an `io::Error` and returns it.
        // Why:
        //     In the held phase the fixture exposes only half its declared bytes,
        //     so asking for more must look like a cancelled read rather than EOF.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (target.length > 0 && count === 0 && this.length !== this.cursor.ref.length) throw WouldBlock;
        // ```
        if !target.is_empty() && count == 0 && self.length != self.cursor.get_ref().len() {
            return Err(ErrorKind::WouldBlock.into());
        }
        // What:
        //     `Ok(count)` wraps the byte count as the success result.
        // Why:
        //     A normal read answers how many bytes it copied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return count;
        // ```
        return Ok(count);
    }
}

/// What:
///     The `impl Seek for File<'_>` block forwards seeking to the visible prefix cursor.
/// Why:
///     The previous player may seek within the bytes it can see,
///     and the complete phase needs random access for its whole-file scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // File.seek(position) delegates to the cursor.
/// ```
impl Seek for File<'_> {
    /// What:
    ///     `seek` moves the visible prefix cursor to `target` and returns the new position.
    ///     `self.cursor.seek(target)` performs the move and returns its `io::Result<u64>`.
    /// Why:
    ///     `MediaSource` requires `Seek`,
    ///     and both Symphonia and the shared reader use it when the file is complete.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(target: SeekFrom): number { return this.cursor.seek(target); }
    /// ```
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> io::Result<u64> {
        // Delegate the position move to the in-memory cursor.
        return self.cursor.seek(target);
    }
}

/// What:
///     The `impl MediaSource for File<'_>` block tells Symphonia whether this test source is seekable and its length.
/// Why:
///     The previous player's `MediaSourceStream` asks these questions before selecting its reader,
///     and the result must match what the shared reader is told through `Access`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // File is seekable only when the whole prefix is visible, and reports the full length.
/// ```
impl MediaSource for File<'_> {
    /// What:
    ///     `is_seekable` answers true only when the visible prefix's length equals the declared full length.
    ///     The comment below explains why a held AIFF file must stay in streaming mode:
    ///     if only the first query returned false,
    ///     the AIFF reader would seek past the visible prefix to look for tags
    ///     and could not produce first sound.
    /// Why:
    ///     The held phase exposes half the file and must behave like a forward-only source throughout the probe.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isSeekable(): boolean { return this.length === this.cursor.ref.length; }
    /// ```
    fn is_seekable(&self) -> bool {
        // The held prefix is not the whole declared file, so it is not seekable yet.
        return self.length == self.cursor.get_ref().len();
    }

    /// What:
    ///     `byte_len` reports the declared full length of the fixture as `Some(u64)`.
    ///     `self.length as u64` widens the `usize` byte count to the trait's `u64`.
    /// Why:
    ///     The decoder is told the real file size even while only the prefix bytes are visible.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// byteLen(): number { return this.length; }
    /// ```
    fn byte_len(&self) -> Option<u64> {
        // Report the full fixture size as a present length.
        return Some(self.length as u64);
    }
}

/// What:
///     `ResultOfRead` is the test's comparison value:
///     either the first decoded `Vec<f32>` samples
///     or the meter's peak `f32`.
///     `#[derive(Debug, PartialEq)]` lets `assert_eq!` print and compare the two arms' results.
///     Its sibling is comparing the full sample stream directly,
///     which would allocate the entire track for each arm.
/// Why:
///     The held phase compares first sound and the peak phase compares only the measured peak,
///     each with the smallest value that proves the two players agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResultOfRead = { kind: "First"; samples: number[] } | { kind: "Peak"; peak: number };
/// ```
#[derive(Debug, PartialEq)]
enum ResultOfRead {
    /// What:
    ///     `First(Vec<f32>)` holds the first non-empty decoded sample block from the held-prefix phase.
    /// Why:
    ///     First sound is what a person hears when a partially available file starts playing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "First"; samples: number[] }
    /// ```
    First(
        /// What:
        ///     `Vec<f32>` owns the first decoded interleaved sample block.
        ///     Its sibling `&[f32]` would borrow a decoder buffer that no longer exists after the call.
        /// Why:
        ///     The value is compared after both arms return,
        ///     so it must own its samples.
        Vec<f32>,
    ),
    /// What:
    ///     `Peak(f32)` holds the true-peak meter's result from the complete streaming scan.
    /// Why:
    ///     The complete phase feeds the whole track through the meter and compares only its peak.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Peak"; peak: number }
    /// ```
    Peak(
        /// What:
        ///     `f32` is the single true-peak value the meter reported.
        ///     Its sibling `f64` would widen the meter's own precision without adding information.
        /// Why:
        ///     The test compares one measured peak between the two players.
        f32,
    ),
}

/// What:
///     `previous` runs the previous player's Symphonia probe,
///     decoder and peak meter on one source.
///     `source` is the in-memory fixture source,
///     and `held` says whether this is the held-prefix phase (true) or the complete peak scan (false).
///     It builds a `MediaSourceStream`,
///     probes with an empty hint,
///     selects the first audio track,
///     creates the audio decoder,
///     and either returns the first decoded block or feeds every block into `TruePeakMeter` and returns its peak.
/// Why:
///     This is the control arm for the AIFF held-start and peak tests,
///     kept as the pre-port player's own probe,
///     track selection and decode sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function previous(source: File, held: boolean): ResultOfRead {
///   const reader = symphoniaProbe(source, new Hint());
///   const track = reader.firstTrackKnownCodec(TrackType.Audio);
///   const decoder = makeAudioDecoder(track.codecParams);
///   const meter = held ? undefined : new TruePeakMeter(CHANNELS);
///   for (const packet of reader.packets()) {
///     const output = decodeInterleaved(decoder, packet);
///     if (meter) meter.feed(output); else return first(output);
///   }
///   return peak(meter);
/// }
/// ```
fn previous(
    source: File<'_>,
    held: bool,
) -> ResultOfRead {
    // What:
    //     `MediaSourceStream::new(Box::new(source), Default::default())` wraps the source in Symphonia's
    //     buffered stream; `Box::new(source)` moves it behind a trait object and `Default::default()` takes default options.
    // Why:
    //     Symphonia's probe and reader expect a `MediaSourceStream` over a `MediaSource`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = new MediaSourceStream(source);
    // ```
    let stream = MediaSourceStream::new(Box::new(source), Default::default());
    // What:
    //     `symphonia::default::get_probe().probe(&Hint::new(), stream, Default::default(), Default::default())`
    //     asks the previous player's default format registry to detect the container;
    //     `.expect("reference probe")` panics with that message if probing fails.
    // Why:
    //     The control must use the same default probe registry the previous player shipped with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = probe(new Hint(), stream);
    // ```
    let mut reader = symphonia::default::get_probe()
        .probe(&Hint::new(), stream, Default::default(), Default::default())
        .expect("reference probe");
    // What:
    //     `reader.first_track_known_codec(TrackType::Audio)` finds the first audio track the probe recognised;
    //     `.expect("audio")` fails the test when none is present.
    // Why:
    //     The fixture is audio-only, so the control must select the one audio track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const track = reader.firstTrackKnownCodec(TrackType.Audio);
    // ```
    let track = reader
        .first_track_known_codec(TrackType::Audio)
        .expect("audio");
    // What:
    //     `track.codec_params.as_ref().and_then(|params| return params.audio())` borrows the codec parameters
    //     and extracts the audio-specific parameters; `.expect("audio params")` fails if they are missing.
    //     The closure returns the optional audio parameters, and `and_then` flattens the nested option.
    // Why:
    //     The decoder constructor needs the audio parameters rather than generic codec parameters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const params = track.codecParams?.audio();
    // ```
    let params = track
        .codec_params
        .as_ref()
        .and_then(|params| return params.audio())
        .expect("audio params");
    // What:
    //     `symphonia::default::get_codecs().make_audio_decoder(params, &AudioDecoderOptions::default())`
    //     builds the previous player's decoder for those parameters;
    //     `.expect("reference decoder")` fails the test if no decoder supports them.
    // Why:
    //     Audio bytes must be decoded by the previous player's own codec implementation for a valid control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoder = makeAudioDecoder(params);
    // ```
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .expect("reference decoder");
    // What:
    //     `let mut meter = (!held).then(|| return TruePeakMeter::new(usize::from(CHANNELS)));`
    //     creates a meter only for the complete phase: `!held` is true there,
    //     `then` evaluates the closure and builds a `TruePeakMeter` with the fixture's channel count widened to `usize`.
    //     `ResultOfRead::First` is returned by the held phase before the loop finishes.
    // Why:
    //     The held phase compares first sound and needs no peak meter,
    //     while the complete phase feeds every decoded block to the meter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meter = held ? undefined : new TruePeakMeter(CHANNELS);
    // ```
    let mut meter = (!held).then(|| return TruePeakMeter::new(usize::from(CHANNELS)));
    // What:
    //     `while let Some(packet) = reader.next_packet().expect("reference packet")` loops over every packet
    //     from the previous player's reader; `.expect` fails the test on a read error.
    // Why:
    //     Both phases consume the whole track or stop at its first decoded block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (const packet = reader.nextPacket()) { ... }
    // ```
    while let Some(packet) = reader.next_packet().expect("reference packet") {
        // What:
        //     `let mut output = Vec::new()` allocates an empty owned vector for interleaved samples;
        //     `decoder.decode(&packet).expect("reference audio").copy_to_vec_interleaved(&mut output)`
        //     decodes one packet and appends its interleaved samples into `output`.
        //     `&packet` borrows the packet for decoding and `&mut output` lends the sample vector to fill.
        // Why:
        //     The peak meter and the first-sound result both consume interleaved `f32` samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output: number[] = [];
        // decode(decoder, packet).copyToVecInterleaved(output);
        // ```
        let mut output = Vec::new();
        decoder
            .decode(&packet)
            .expect("reference audio")
            .copy_to_vec_interleaved(&mut output);
        // What:
        //     `if let Some(scan) = &mut meter` borrows the optional meter mutably;
        //     when present (complete phase), `scan.feed(&output)` updates the peak measurement;
        //     otherwise the held phase returns `ResultOfRead::First(output)` immediately.
        // Why:
        //     The held phase only needs the first decoded block, and the complete phase accumulates the peak over all blocks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (meter) meter.feed(output); else return first(output);
        // ```
        if let Some(scan) = &mut meter {
            scan.feed(&output);
        } else {
            return ResultOfRead::First(output);
        }
    }
    // What:
    //     `ResultOfRead::Peak(meter.expect("meter").peak())` unwraps the complete phase's meter and returns its peak.
    //     The held phase returns earlier, so reaching here means `meter` is `Some`.
    // Why:
    //     The complete streaming scan compares only the meter's final true peak.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return peak(meter.peak());
    // ```
    return ResultOfRead::Peak(meter.expect("meter").peak());
}

/// What:
///     `current` runs the shared reader and meter on the same source and phase as `previous`.
///     `source` is the in-memory fixture source and `held` chooses `Access::Held` or `Access::Complete`.
///     It opens the shared playback track,
///     returns its first chunk for the held phase,
///     or feeds every chunk through `TruePeakMeter` until the empty end chunk and returns its peak.
/// Why:
///     This is the candidate arm:
///     it must open,
///     decode and meter the same bytes through the shared production reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function current(source: File, held: boolean): ResultOfRead {
///   const track = Opened.open(source, held ? Access.Held : Access.Complete).track;
///   if (held) return first(track.nextChunk());
///   const meter = new TruePeakMeter(CHANNELS);
///   for (;;) { const chunk = track.nextChunk(); if (chunk.length === 0) return peak(meter.peak()); meter.feed(chunk); }
/// }
/// ```
fn current(
    source: File<'_>,
    held: bool,
) -> ResultOfRead {
    // What:
    //     `let access = if held { Access::Held } else { Access::Complete };`
    //     chooses the shared reader's access policy from the phase.
    // Why:
    //     A held prefix must avoid end-relative seeks, while the complete peak scan may seek anywhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const access = held ? Access.Held : Access.Complete;
    // ```
    let access = if held { Access::Held } else { Access::Complete };
    // What:
    //     `Opened::open(source, access).expect("native probe")` probes the source with the shared reader;
    //     `let Opened::Ready(mut track) = ... else { panic!(...) }` unwraps the ready track or panics with a message
    //     saying the native reader did not claim the input; `mut track` allows the following reads to advance it.
    // Why:
    //     The candidate arm must use the shared player's real opening path, not a fallback,
    //     and a refusal must fail the measurement loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = Opened.open(source, access);
    // if (opened.kind !== "Ready") panic("native reader did not claim the input");
    // let track = opened.track;
    // ```
    let Opened::Ready(mut track) = Opened::open(source, access).expect("native probe") else {
        panic!("native reader did not claim the input");
    };
    // What:
    //     `if held` returns `ResultOfRead::First(track.next_chunk().expect("held sound"))` immediately,
    //     taking the track's first decoded chunk as the held phase's first sound.
    // Why:
    //     The held phase stops at first sound and compares it with the previous player's first output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held) return first(track.nextChunk());
    // ```
    if held {
        return ResultOfRead::First(track.next_chunk().expect("held sound"));
    }
    // What:
    //     `let mut meter = TruePeakMeter::new(usize::from(CHANNELS))` creates the peak meter for the complete scan.
    // Why:
    //     The complete phase measures the true peak of every decoded chunk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meter = new TruePeakMeter(CHANNELS);
    // ```
    let mut meter = TruePeakMeter::new(usize::from(CHANNELS));
    loop {
        // What:
        //     `let chunk = track.next_chunk().expect("peak scan")` pulls the next decoded block
        //     or propagates a decode error as a test failure.
        // Why:
        //     The shared reader reports end-of-stream with an empty block, not an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chunk = track.nextChunk();
        // ```
        let chunk = track.next_chunk().expect("peak scan");
        // What:
        //     `if chunk.is_empty()` checks for the end-of-stream marker;
        //     when true, the function returns `ResultOfRead::Peak(meter.peak())`.
        // Why:
        //     The trailing peak is the result the complete phase compares.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (chunk.length === 0) return peak(meter.peak());
        // ```
        if chunk.is_empty() {
            return ResultOfRead::Peak(meter.peak());
        }
        // What:
        //     `meter.feed(&chunk)` scans the borrowed sample block and updates the running peak.
        // Why:
        //     Every decoded sample contributes to the true-peak result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // meter.feed(chunk);
        // ```
        meter.feed(&chunk);
    }
}

/// What:
///     `Batch<'a>` is one measured workload of `Batch::play`,
///     holding the fixture bytes and whether this batch is the held-prefix or complete phase.
///     `bytes: &'a [u8]` borrows the fixture for the batch's lifetime,
///     and `held: bool` selects which phase runs.
///     Its sibling is the larger comparison harness in `compare_playback_cost`,
///     which rotates several batches.
/// Why:
///     The shared timing helper takes a `TakeATurn` value,
///     and this batch recomputes one player result repeatedly inside each timed turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Batch = { bytes: Uint8Array; held: boolean };
/// ```
struct Batch<'a> {
    /// What:
    ///     `bytes: &'a [u8]` borrows the complete fixture byte slice for the batch's lifetime.
    ///     Its sibling `Vec<u8>` would own a copy,
    ///     which the fixture does not need during timing.
    /// Why:
    ///     Both players receive identical bytes without copying them in the timed loop.
    bytes: &'a [u8],
    /// What:
    ///     `held: bool` is true for the held-prefix first-sound phase and false for the complete peak scan.
    /// Why:
    ///     The same fixture bytes are split differently and judged by a different result type in the two phases.
    held: bool,
}

/// What:
///     The `impl Batch<'_>` block holds the timed operation that prepares the visible prefix and calls one player.
/// Why:
///     Each turn must include the source construction and prefix slicing so both arms do the same setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Batch.play(candidate: boolean): ResultOfRead
/// ```
impl Batch<'_> {
    /// What:
    ///     `play` creates a `File` source over the fixture (only the first half visible in the held phase),
    ///     calls `current` when `candidate` is true and `previous` otherwise,
    ///     and returns the phase's `ResultOfRead`.
    ///     `black_box(self.bytes)` keeps the byte input opaque to the optimizer,
    ///     `&bytes[..bytes.len() / 2]` is the half-length prefix for the held phase,
    ///     and `Cursor::new(prefix)` wraps that visible slice for the source.
    /// Why:
    ///     Both arms see the same bytes and the same held-prefix boundary,
    ///     and the candidate flag chooses which player's code runs in the turn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// play(candidate: boolean): ResultOfRead {
    ///   const bytes = blackBox(this.bytes);
    ///   const prefix = this.held ? bytes.subarray(0, bytes.length / 2) : bytes;
    ///   const source = new File(new Cursor(prefix), bytes.length);
    ///   return candidate ? current(source, this.held) : previous(source, this.held);
    /// }
    /// ```
    fn play(
        &self,
        candidate: bool,
    ) -> ResultOfRead {
        // What:
        //     `let bytes = black_box(self.bytes)` hides the fixture slice from optimization
        //     so the compiler cannot hoist or fold the timed work.
        // Why:
        //     Timing must measure the player, not a constant-folded result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = blackBox(this.bytes);
        // ```
        let bytes = black_box(self.bytes);
        // What:
        //     `let prefix = if self.held { &bytes[..bytes.len() / 2] } else { bytes };`
        //     lends the first half slice in the held phase and the whole slice in the complete phase;
        //     `..bytes.len() / 2` is a half-open range ending at half the byte length.
        // Why:
        //     The held phase models a device that exposes only the first half of the file before the rest arrives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const prefix = this.held ? bytes.subarray(0, Math.floor(bytes.length / 2)) : bytes;
        // ```
        let prefix = if self.held {
            &bytes[..bytes.len() / 2]
        } else {
            bytes
        };
        // What:
        //     `let source = File { cursor: Cursor::new(prefix), length: bytes.len() };`
        //     builds the test source with the visible prefix cursor and the full declared length.
        // Why:
        //     Both players receive a source whose seekability and length match the phase.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = { cursor: new Cursor(prefix), length: bytes.length };
        // ```
        let source = File {
            cursor: Cursor::new(prefix),
            length: bytes.len(),
        };
        // What:
        //     `if candidate` calls `current(source, self.held)`, otherwise `previous(source, self.held)`,
        //     and returns the chosen `ResultOfRead`.
        // Why:
        //     The turn's arm number selects which player runs on the identical prepared source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return candidate ? current(source, this.held) : previous(source, this.held);
        // ```
        return if candidate {
            current(source, self.held)
        } else {
            previous(source, self.held)
        };
    }
}

/// What:
///     The `impl TakeATurn for Batch<'_>` block turns one arm number into a timed batch.
/// Why:
///     The shared comparison helper calls this method in rotating arms and compares the durations by median.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Batch implements TakeATurn.
/// ```
impl TakeATurn for Batch<'_> {
    /// What:
    ///     `take_a_turn` runs `Batch::play` repeatedly for the given arm and returns one elapsed `Duration`.
    ///     `self.held` selects the sample count `PACKET` or `FRAMES` times the channel count;
    ///     `passes = (2_000_000 / samples).clamp(1, 128)` chooses enough passes to reach the shared two-million-sample budget
    ///     between one and 128 passes;
    ///     `Instant::now()` starts the timer,
    ///     the loop runs `black_box(self.play(arm == 1))`,
    ///     and `start.elapsed()` is the measured duration.
    ///     `arm == 1` means the candidate arm;
    ///     the other arms run the previous player.
    /// Why:
    ///     One turn's timing must cover comparable work in both phases and both arms,
    ///     while clipping the pass count keeps a short fixture from making enormous timed batches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeATurn(arm: number): Duration[] {
    ///   const samples = (this.held ? PACKET : FRAMES) * CHANNELS;
    ///   const passes = clamp(Math.trunc(2_000_000 / samples), 1, 128);
    ///   const start = performance.now();
    ///   for (let i = 0; i < passes; i++) blackBox(this.play(arm === 1));
    ///   return [Duration.seconds((performance.now() - start) / 1000)];
    /// }
    /// ```
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        // What:
        //     `let samples = if self.held { PACKET } else { FRAMES } * u32::from(CHANNELS);`
        //     counts samples in one full operation: one packet for held first sound or all frames for the peak scan,
        //     widened by `u32::from(CHANNELS)` for the multiplication.
        // Why:
        //     The per-turn budget is expressed in samples, and the two phases have very different operation sizes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const samples = (this.held ? PACKET : FRAMES) * CHANNELS;
        // ```
        let samples = if self.held { PACKET } else { FRAMES } * u32::from(CHANNELS);
        // What:
        //     `let passes = (2_000_000 / samples).clamp(1, 128);`
        //     divides the shared two-million-sample budget by one operation's sample count,
        //     then clamps the result to between one and 128 passes.
        // Why:
        //     This matches the shared playback controls' per-turn work and avoids a zero or huge pass count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const passes = clamp(Math.trunc(2_000_000 / samples), 1, 128);
        // ```
        let passes = (2_000_000 / samples).clamp(1, 128);
        // What:
        //     `let start = Instant::now()` records a monotonic start time for this turn.
        // Why:
        //     The shared helper compares elapsed durations between arms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = performance.now();
        // ```
        let start = Instant::now();
        // What:
        //     `for _ in 0..passes` repeats the operation `passes` times;
        //     `black_box(self.play(arm == 1))` prevents the optimizer from removing the result,
        //     and `arm == 1` maps the candidate arm to `true` and every control arm to `false`.
        // Why:
        //     Repeating a small operation amortizes timer overhead, and the black box keeps the measured work real.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < passes; i++) blackBox(this.play(arm === 1));
        // ```
        for _ in 0..passes {
            black_box(self.play(arm == 1));
        }
        // What:
        //     `vec![start.elapsed()]` returns a one-element vector holding this turn's elapsed duration.
        // Why:
        //     `TakeATurn` returns a vector so one turn can report several phase durations; this test has one phase per batch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [performance.now() - start];
        // ```
        return vec![start.elapsed()];
    }
}

/// What:
///     `verify` checks that `current` and `previous` return the same first sound or peak for both phases.
///     `name` labels the fixture in the failure message and `bytes` is the fixture data.
/// Why:
///     A faster wrong decoder must not pass;
///     samples or peaks are checked before any timing is trusted.
///     The two phases are held first sound and complete streaming peak,
///     each with its own requirement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verify(name: string, bytes: Uint8Array): void {
///   for (const [phase, held] of [["held", true], ["peak", false]]) {
///     const batch = { bytes, held };
///     expect(batch.play(false)).toEqual(batch.play(true));
///   }
/// }
/// ```
pub(super) fn verify(
    name: &str,
    bytes: &[u8],
) {
    // What:
    //     `for (phase, held) in [("held", true), ("peak", false)]` loops over the two named phases,
    //     binding `phase` to the report label and `held` to the boolean selecting the source split and result type.
    // Why:
    //     The held-prefix first sound and the complete peak scan have different access policies and requirements,
    //     and both must be checked for the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [phase, held] of [["held", true], ["peak", false]] as const) { ... }
    // ```
    for (phase, held) in [("held", true), ("peak", false)] {
        // What:
        //     `let mut batch = Batch { bytes, held }` constructs one reusable batch for this phase.
        // Why:
        //     Both the equality check and the timing comparison must run the same batch configuration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const batch = { bytes, held };
        // ```
        let mut batch = Batch {
            bytes,
            held,
        };
        // What:
        //     `assert_eq!(batch.play(false), batch.play(true), "{name} {phase}")`
        //     runs the previous player and the shared reader once each and fails the test if their results differ,
        //     printing the fixture and phase names on mismatch.
        // Why:
        //     A timing comparison is meaningful only when both arms produced the same sound or peak.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(batch.play(false)).toEqual(batch.play(true));
        // ```
        assert_eq!(batch.play(false), batch.play(true), "{name} {phase}");
    }
}

/// What:
///     `time` hands both phases' batches to `compare_turns` to record a timing failure when the shared reader is slower.
///     `name` labels the fixture in the comparison report,
///     `bytes` is the fixture data,
///     and `failures` collects human-readable failure lines for the caller's final assertion.
/// Why:
///     The held-prefix first sound and the complete peak scan have different access policies and requirements,
///     and each is timed against the previous player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function time(name: string, bytes: Uint8Array, failures: string[]): void {
///   for (const [phase, held] of [["held", true], ["peak", false]]) {
///     const batch = { bytes, held };
///     compareTurns(`${name} ${phase}`, batch, failures);
///   }
/// }
/// ```
pub(super) fn time(
    name: &str,
    bytes: &[u8],
    failures: &mut Vec<String>,
) {
    for (phase, held) in [("held", true), ("peak", false)] {
        let mut batch = Batch {
            bytes,
            held,
        };
        // What:
        //     `compare_turns(&format!("{name} {phase}"), &mut batch, failures)` times both arms in turns,
        //     recording any median slowdown into `failures` under the fixture-and-phase label.
        // Why:
        //     The shared helper enforces D203's take-turns and median rule for this phase.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compareTurns(`${name} ${phase}`, batch, failures);
        // ```
        compare_turns(&format!("{name} {phase}"), &mut batch, failures);
    }
}
