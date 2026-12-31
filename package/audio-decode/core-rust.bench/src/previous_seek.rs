//! Seek control from the pre-port player's `decode_seek.rs` and `decode.rs`.
//! Use the pinned Symphonia reader,
//! packet timestamp conversion,
//! decoder reset
//! and shared pre-roll and output trimming rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Previous<D> implements SeeksByFrame { /* old-player seek path */ }
//! ```

/// What:
///     `crate::previous_clock` is the module of the previous player's time-base conversions.
///     `frames_from_ticks` converts a Symphonia tick count and optional `TimeBase` to frames at a sample rate,
///     and `ticks_from_frames` converts frames back to ticks for a seek request.
///     Their sibling is the shared player's rescaling functions,
///     which use the container clock directly.
/// Why:
///     The old player seeks by timestamp and receives a landed timestamp back,
///     so its control must reproduce the same tick-to-frame conversions on both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { framesFromTicks, ticksFromFrames } from "./previous_clock";
/// ```
use crate::previous_clock::{
    frames_from_ticks,
    ticks_from_frames,
};
/// What:
///     `std::io::Cursor` wraps a borrowed byte slice as an in-memory reader.
///     Its sibling `Vec<u8>` would own the bytes;
///     the fixture is already a static slice.
/// Why:
///     The previous player opens each fixture from memory so disk latency is outside the seek timing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readable } from "node:stream";
/// // Built in: a Cursor is a readable over a Uint8Array.
/// ```
use std::io::Cursor;
/// What:
///     `symphonia` is the pinned previous-player library.
///     `AudioDecoder` is its decoder trait and `AudioDecoderOptions` holds decoder options;
///     `Error` is its error type;
///     `FormatReader` is its container reader trait;
///     `SeekMode::Accurate` asks for a precise seek and `SeekTo::Timestamp` seeks to a track timestamp;
///     `TrackType::Audio` selects an audio track;
///     `Hint` carries probe hints (empty here);
///     `MediaSourceStream` wraps the in-memory source for probing;
///     `Packet` is one compressed packet with timestamps and trim fields;
///     `TimeBase` is the rational tick length and `Timestamp` is a tick value.
///     Their siblings are the shared player's `Track`,
///     `Access` and `Opened`,
///     used by the candidate arm elsewhere.
/// Why:
///     The control must use the exact old reader,
///     decoder and timestamp types the previous player shipped with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioDecoder, AudioDecoderOptions, Error, FormatReader, SeekMode, SeekTo, TrackType, Hint, MediaSourceStream, Packet, TimeBase, Timestamp } from "symphonia";
/// ```
use symphonia::core::{
    codecs::audio::{
        AudioDecoder,
        AudioDecoderOptions,
    },
    errors::Error,
    formats::{
        FormatReader,
        SeekMode,
        SeekTo,
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
    packet::Packet,
    units::{
        TimeBase,
        Timestamp,
    },
};
/// What:
///     `truepeak_core::seek_to_the_place` is the shared seek planning module.
///     `SeeksByFrame` is the trait a reader implements to move to a frame and report where it landed,
///     `drop_before_the_place` trims decoded samples before the requested place,
///     and `seek_to_before_the_place` asks the reader for a position up to 80 ms before the place.
///     Their sibling is the shared player's own `seek_seconds` method,
///     which this control compares against.
/// Why:
///     Both the old and new players must drop the same pre-roll samples and land on the same frame,
///     so the control reuses the same shared seek-planning functions instead of duplicating them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SeeksByFrame, dropBeforeThePlace, seekToBeforeThePlace } from "truepeak_core/seek_to_the_place";
/// ```
use truepeak_core::seek_to_the_place::{
    SeeksByFrame,
    drop_before_the_place,
    seek_to_before_the_place,
};

/// What:
///     `#[path = "previous_seek_he_aac.rs"] mod he_aac;` declares the sibling module that holds
///     the HE-AAC seek control and its speed test.
///     `#[path]` points Rust at the sidecar file beside this module.
/// Why:
///     The HE-AAC control reuses `Previous`,
///     `frames_from_ticks` and `seek_to_before_the_place` from here,
///     and keeping it in its own file keeps this generic seek path easy to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as heAac from "./previous_seek_he_aac";
/// ```
#[path = "previous_seek_he_aac.rs"]
mod he_aac;

/// What:
///     `Previous<D = Box<dyn AudioDecoder>>` keeps one opened previous-player track for repeated jumps.
///     `reader` is the old format reader positioned in the track,
///     `decoder` is the old decoder (`Box<dyn AudioDecoder>` by default for the registry path,
///     or the HE-AAC decoder type in the sibling control),
///     `id` is the selected track's id,
///     `clock` is the optional time base for converting timestamps,
///     `rate` is the output sample rate,
///     and `width` is the channel count used to index interleaved samples.
///     `lowest` and `highest` are the first and optional last frame positions the old track knows.
///     The default type parameter lets the generic HE-AAC sibling give `Previous` its own decoder type.
/// Why:
///     Reopening a track for every seek would include probe cost in each jump,
///     while the old player kept one reader and reset only its decoder between seeks.
///     The fields are the exact state that decision and trimming need across repeated jumps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Previous<D = AudioDecoder> {
///   reader: FormatReader; decoder: D; id: number; clock?: TimeBase;
///   rate: number; width: number; lowest: number; highest?: number;
/// }
/// ```
pub(super) struct Previous<D = Box<dyn AudioDecoder>> {
    /// What:
    ///     `reader: Box<dyn FormatReader>` is the old container reader behind a trait-object pointer.
    ///     Its sibling `symphonia` concrete format reader would name one container,
    ///     while this control serves several fixture containers through the same seek path.
    /// Why:
    ///     Every jump asks this reader to seek and then reads packets from it.
    reader: Box<dyn FormatReader>,
    /// What:
    ///     `decoder: D` is the old decoder of the generic type `D`.
    ///     The default `Box<dyn AudioDecoder>` is the registry-chosen decoder trait object;
    ///     the HE-AAC sibling supplies a concrete old decoder instead.
    /// Why:
    ///     Each jump resets or recreates this decoder,
    ///     and the generic type lets the shared seek path serve both decoder kinds.
    decoder: D,
    /// What:
    ///     `id: u32` is the selected audio track's identifier.
    ///     Its sibling `usize` would be a sample index rather than the format's track id;
    ///     Symphonia's `track_id` fields use `u32`.
    /// Why:
    ///     Every packet and seek must name this one track,
    ///     because the fixture may contain other track kinds the control must ignore.
    id: u32,
    /// What:
    ///     `clock: Option<TimeBase>` is the track's optional rational time base.
    ///     `TimeBase` is two non-zero integers giving the length of one tick;
    ///     `Some(base)` uses it,
    ///     while `None` means one tick is one frame.
    ///     Its sibling `Duration` is an absolute time span rather than a tick length.
    /// Why:
    ///     Converting between packet timestamps and output frames needs this ratio,
    ///     and a track may report no time base at all.
    clock: Option<TimeBase>,
    /// What:
    ///     `rate: u32` is the track's output sample rate in frames per second.
    ///     Its sibling `usize` indexes sample arrays but is not the format's rate field;
    ///     `u32` matches Symphonia's sample rate type.
    /// Why:
    ///     Frame-to-tick conversion and interleaved sample trimming both need the sample rate.
    rate: u32,
    /// What:
    ///     `width: usize` is the number of interleaved channels in one sample frame.
    ///     Its sibling `u16` is the decoder's channel count field,
    ///     while `usize` is what slicing sample vectors uses.
    /// Why:
    ///     `drop_before_the_place` needs the channel count to convert a frame offset into a sample index.
    width: usize,
    /// What:
    ///     `lowest: i64` is the first frame position the track's old reader accepts,
    ///     converted from the track's start timestamp.
    ///     Its sibling `u64` cannot hold a negative start timestamp that some streams use.
    /// Why:
    ///     Seek planning clamps its pre-roll request at this lowest reachable frame.
    lowest: i64,
    /// What:
    ///     `highest: Option<i64>` is the last optional frame position the track declares,
    ///     or `None` when its duration is unknown.
    ///     Its sibling `i64` alone would need a sentinel value for an unknown end.
    /// Why:
    ///     A reader refuses seeks past the declared end,
    ///     so seek planning needs the upper bound only when present.
    highest: Option<i64>,
}

/// What:
///     The `impl<D> SeeksByFrame for Previous<D>` block makes `Previous` usable with the shared
///     seek-before-the-place planner.
/// Why:
///     The old player asked its format reader for an accurate timestamp,
///     and the shared planner needs a reader trait to retry earlier positions when a seek overshoots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Previous<D> implements SeeksByFrame with Failure = Error.
/// ```
impl<D> SeeksByFrame for Previous<D> {
    /// What:
    ///     `type Failure = Error;` fixes the associated failure type to Symphonia's `Error`.
    /// Why:
    ///     The trait's methods return `Result<_, Self::Failure>` and this reader's failures are Symphonia errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Failure = Error;
    /// ```
    type Failure = Error;

    /// What:
    ///     `seek_to_frame` converts `frame` to ticks,
    ///     asks `self.reader.seek(SeekMode::Accurate, SeekTo::Timestamp { ts, track_id })` to land on that timestamp,
    ///     and returns the landed frame converted back from `landed.actual_ts.get()`.
    ///     `ticks_from_frames` uses the optional time base,
    ///     `self.rate` and the requested frame;
    ///     `?` propagates a Symphonia seek error;
    ///     `Timestamp::new(ticks)` wraps the tick value,
    ///     and `.actual_ts.get()` reads the landed tick integer.
    /// Why:
    ///     The old player asked for an accurate timestamp and used the actual landed timestamp,
    ///     which may differ from the request because a reader lands on a packet boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekToFrame(frame: number): number {
    ///   const ticks = ticksFromFrames(this.clock, this.rate, frame);
    ///   const landed = this.reader.seek(SeekMode.Accurate, { ts: new Timestamp(ticks), trackId: this.id });
    ///   return framesFromTicks(this.clock, this.rate, landed.actualTs.get());
    /// }
    /// ```
    fn seek_to_frame(
        &mut self,
        frame: i64,
    ) -> Result<i64, Error> {
        // Convert the requested output frame into the track's timestamp ticks.
        let ticks = ticks_from_frames(self.clock, self.rate, frame);
        // What:
        //     `self.reader.seek(...)` returns a `Result` whose success carries a landed seek result;
        //     `SeekMode::Accurate` asks for the packet at or before the timestamp,
        //     `SeekTo::Timestamp { ts: Timestamp::new(ticks), track_id: self.id }` names the requested tick and track;
        //     the `?` returns a Symphonia `Error` immediately on failure.
        // Why:
        //     The old player sought by timestamp on one track and needs the landed timestamp to trim output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const landed = this.reader.seek(SeekMode.Accurate, { ts: new Timestamp(ticks), trackId: this.id });
        // ```
        let landed = self.reader.seek(
            SeekMode::Accurate,
            SeekTo::Timestamp {
                ts: Timestamp::new(ticks),
                track_id: self.id,
            },
        )?;
        // What:
        //     `landed.actual_ts.get()` reads the signed tick count the reader actually landed on,
        //     `frames_from_ticks(self.clock, self.rate, ...)` converts it to frames,
        //     and `Ok(...)` wraps the result.
        // Why:
        //     The caller needs the landed frame rather than the requested one
        //     so it knows how many samples precede the target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return framesFromTicks(this.clock, this.rate, landed.actualTs.get());
        // ```
        return Ok(frames_from_ticks(
            self.clock,
            self.rate,
            landed.actual_ts.get(),
        ));
    }
}

/// What:
///     The `impl Previous` block holds opening one previous-player track
///     and the generic Symphonia-decoder seek entry.
/// Why:
///     Opening is outside the timed seek work,
///     and `at` runs the shared seek and trim sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Previous.open(bytes), Previous.at(frame)
/// ```
impl Previous {
    /// What:
    ///     `open` probes `bytes` with the pinned Symphonia reader,
    ///     selects the first audio track,
    ///     builds the registry decoder,
    ///     reads the track's id,
    ///     start timestamp,
    ///     duration and time base,
    ///     determines the rate and channel width (decoding the first packet when the container leaves them unset),
    ///     converts start and duration to frame bounds,
    ///     and returns the ready `Previous`.
    ///     Opening belongs to the cold-start measurements and is outside the seek timer.
    ///     `bytes: &'static [u8]` borrows a fixture for the whole program.
    /// Why:
    ///     Repeated seeks must start from the same opened state the old player had,
    ///     and the MOV MP3 layout case needs the first decoded block to settle channels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(bytes: Uint8Array): Previous {
    ///   const reader = probe(new Hint(), new MediaSourceStream(new Cursor(bytes)));
    ///   const track = reader.firstTrackKnownCodec(TrackType.Audio);
    ///   const decoder = makeAudioDecoder(track.codecParams);
    ///   ...
    ///   return new Previous(...);
    /// }
    /// ```
    pub(super) fn open(bytes: &'static [u8]) -> Self {
        // What:
        //     `MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default())`
        //     wraps the static fixture slice in an in-memory source and then in Symphonia's buffered stream.
        // Why:
        //     The old reader's probe and seek methods require a `MediaSourceStream` over a `MediaSource`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const media = new MediaSourceStream(new Cursor(bytes));
        // ```
        let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        // What:
        //     `symphonia::default::get_probe().probe(&Hint::new(), media, ...)`
        //     asks the previous format registry to detect the container and returns the reader;
        //     `.expect("reference container")` fails the test if probing fails.
        // Why:
        //     The control must use the old player's probe registry and container readers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = probe(new Hint(), media);
        // ```
        let mut reader = symphonia::default::get_probe()
            .probe(&Hint::new(), media, Default::default(), Default::default())
            .expect("reference container");
        // What:
        //     `reader.first_track_known_codec(TrackType::Audio)` selects the first recognised audio track;
        //     `.expect("audio")` fails if the fixture has none.
        // Why:
        //     The control serves audio-only fixtures and seeks one track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const track = reader.firstTrackKnownCodec(TrackType.Audio);
        // ```
        let track = reader
            .first_track_known_codec(TrackType::Audio)
            .expect("audio");
        // What:
        //     `track.codec_params.as_ref().and_then(|p| return p.audio())` borrows parameters and extracts audio ones;
        //     `.expect("audio parameters")` fails when missing.
        // Why:
        //     The old decoder is built from the audio codec parameters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const params = track.codecParams?.audio();
        // ```
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| return p.audio())
            .expect("audio parameters");
        // What:
        //     `symphonia::default::get_codecs().make_audio_decoder(params, &AudioDecoderOptions::default())`
        //     builds the old decoder for those parameters; `.expect("reference decoder")` fails if unsupported.
        // Why:
        //     The control must decode with the old player's own codec implementation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoder = makeAudioDecoder(params);
        // ```
        let mut decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("reference decoder");
        // What:
        //     `id`, `start`, `duration` and `clock` copy the track's id, start timestamp integer,
        //     optional duration ticks and optional time base before borrowing ends.
        // Why:
        //     The opened state needs these values after the track reference is gone,
        //     and the seek path converts positions from them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = track.id, start = track.startTs.get(), duration = track.duration, clock = track.timeBase;
        // ```
        let id = track.id;
        let start = track.start_ts.get();
        let duration = track.duration;
        let clock = track.time_base;
        // What:
        //     `let (rate, width) = ...` reads the rate and channel count from the codec parameters when both are present;
        //     otherwise the `loop` reads packets until the audio track's first packet decodes,
        //     takes `block.spec()` and breaks with `(spec.rate(), spec.channels().count())`.
        //     The comment records why: the old reader leaves MOV MP3 channels unset,
        //     and the previous player took its final layout from the first successfully decoded block.
        //     `break (...)`, `?` not used here, and `.expect(...)` fail the test on probe/decode errors.
        // Why:
        //     The old player had this first-block fallback for containers that omit channel layout,
        //     and the control must reproduce that real behavior rather than panic on missing metadata.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let rate, width;
        // if (params.sampleRate !== undefined && params.channels !== undefined) {
        //   rate = params.sampleRate; width = params.channels.count();
        // } else {
        //   for (;;) {
        //     const packet = reader.nextPacket();
        //     if (packet.trackId !== id) continue;
        //     const spec = decoder.decode(packet).spec();
        //     rate = spec.rate(); width = spec.channels().count(); break;
        //   }
        // }
        // ```
        let (rate, width) =
            if let (Some(rate), Some(layout)) = (params.sample_rate, params.channels.as_ref()) {
                (rate, layout.count())
            } else {
                loop {
                    // Read the next packet, failing the test if the reader errors or reaches the end.
                    let packet = reader
                        .next_packet()
                        .expect("reference packet")
                        .expect("first sound");
                    // Ignore packets from tracks other than the selected audio track.
                    if packet.track_id == id {
                        // Decode the packet only to learn the old decoder's output spec.
                        let block = decoder.decode(&packet).expect("reference layout");
                        let spec = block.spec();
                        // Leave the loop with the decoded rate and channel count.
                        break (spec.rate(), spec.channels().count());
                    }
                }
            };
        // What:
        //     `let lowest = frames_from_ticks(clock, rate, start)` converts the start tick to the first frame;
        //     `let highest = duration.map(|ticks| return lowest + frames_from_ticks(...))`
        //     adds the optional duration ticks in frames to `lowest`, producing `Option<i64>`.
        //     `ticks.get() as i64` narrows the unsigned tick count to the signed frame conversion type.
        // Why:
        //     The seek planner clamps requests to these frame bounds,
        //     and an unknown duration leaves the upper bound absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lowest = framesFromTicks(clock, rate, start);
        // const highest = duration === undefined ? undefined : lowest + framesFromTicks(clock, rate, duration.get());
        // ```
        let lowest = frames_from_ticks(clock, rate, start);
        let highest = duration.map(|ticks| {
            return lowest + frames_from_ticks(clock, rate, ticks.get() as i64);
        });
        // What:
        //     `Self { ... }` constructs the opened track with the copied track id,
        //     clock, frame bounds, rate, width, reader and decoder.
        // Why:
        //     The caller receives one ready control state for repeated timed seeks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Previous(reader, decoder, id, clock, rate, width, lowest, highest);
        // ```
        return Self {
            clock,
            lowest,
            highest,
            rate,
            width,
            id,
            reader,
            decoder,
        };
    }

    /// What:
    ///     `at` seeks through the old reader to the first packet covering relative frame `frame`,
    ///     trims decoded packets before that frame,
    ///     and returns the samples from the requested frame onward.
    ///     `frame: usize` is the requested frame index cast to signed `i64` for the old timestamps;
    ///     `seek_to_before_the_place` asks the reader to land up to 80 ms early and retries earlier on overshoot;
    ///     `self.decoder.reset()` clears the old decoder's history;
    ///     `read_to_place` decodes packets into interleaved `Vec<f32>` until the target is reached.
    /// Why:
    ///     The old player's audible result after a seek depends on pre-roll and decoder reset,
    ///     and the candidate shares the same planning and trim helpers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// at(frame: number): number[] {
    ///   const target = frame;
    ///   seekToBeforeThePlace(target, this.rate, this.lowest, this.highest, this);
    ///   this.decoder.reset();
    ///   return this.readToPlace(target, (decoder, packet) => decodeInterleaved(decoder, packet));
    /// }
    /// ```
    pub(super) fn at(
        &mut self,
        frame: usize,
    ) -> Vec<f32> {
        // What:
        //     `let target = frame as i64` casts the unsigned requested frame index to the signed timestamp unit;
        //     `seek_to_before_the_place(target, self.rate, self.lowest, self.highest, self).expect("reference seek")`
        //     moves the old reader to a position before the target, using the shared retry plan.
        // Why:
        //     A reader lands on a packet boundary, so seeking must allow pre-roll and then trim to the exact frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = frame;
        // seekToBeforeThePlace(target, this.rate, this.lowest, this.highest, this);
        // ```
        let target = frame as i64;
        seek_to_before_the_place(target, self.rate, self.lowest, self.highest, self)
            .expect("reference seek");
        // What:
        //     `self.decoder.reset()` clears the old decoder's packet history after repositioning.
        // Why:
        //     The previous player reset its decoder on every seek so the new position does not decode from old state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.decoder.reset();
        // ```
        self.decoder.reset();
        // What:
        //     `self.read_to_place(target, |decoder, packet| { ... })` passes a closure that
        //     creates an empty `Vec::<f32>`, decodes the packet, copies interleaved samples into the vector,
        //     and returns that vector. The turbofish `Vec::<f32>` names the element type explicitly.
        // Why:
        //     The generic helper can use different decoders (registry or HE-AAC) while sharing packet selection and trimming.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.readToPlace(target, (decoder, packet) => {
        //   const output = [];
        //   decodeInterleaved(decoder, packet, output);
        //   return output;
        // });
        // ```
        return self.read_to_place(target, |decoder, packet| {
            let mut output = Vec::<f32>::new();
            decoder
                .decode(packet)
                .expect("reference audio")
                .copy_to_vec_interleaved(&mut output);
            return output;
        });
    }
}

/// What:
///     The `impl<D> Previous<D>` block holds the packet loop shared by the registry and HE-AAC controls.
/// Why:
///     Packet selection and presentation trimming must be identical for every decoder type the control uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Previous<D>.readToPlace(target, decode)
/// ```
impl<D> Previous<D> {
    /// What:
    ///     `read_to_place` reads packets from `self.reader` until it reaches the requested frame `target`,
    ///     decodes each packet through the supplied `decode` callback,
    ///     and trims decoded samples before the target with `drop_before_the_place`.
    ///     `goal` starts as `Some(target)` and becomes `None` once the target is reached;
    ///     `from` is the packet's presentation timestamp plus its `trim_start`,
    ///     `start` is that position converted to output frames,
    ///     and `width` is the channel count passed to the trim helper.
    ///     It returns the first non-empty kept sample block,
    ///     or an empty vector at end of packets.
    /// Why:
    ///     Both the Symphonia registry decoder and the separate HE-AAC control
    ///     need the same packet-track filter,
    ///     timestamp conversion and presentation trimming.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readToPlace(target: number, decode: (d: D, p: Packet) => number[]): number[] {
    ///   let goal = { value: target };
    ///   while (const packet = this.reader.nextPacket()) {
    ///     if (packet.trackId !== this.id) continue;
    ///     const output = decode(this.decoder, packet);
    ///     const from = packet.pts.get() + packet.trimStart.get();
    ///     const start = framesFromTicks(this.clock, this.rate, from);
    ///     const kept = dropBeforeThePlace(goal, start, output, this.width);
    ///     if (kept.length > 0) return kept;
    ///   }
    ///   return [];
    /// }
    /// ```
    fn read_to_place(
        &mut self,
        target: i64,
        decode: impl Fn(&mut D, &Packet) -> Vec<f32>,
    ) -> Vec<f32> {
        // What:
        //     `let mut goal = Some(target)` wraps the requested frame in a mutable optional state;
        //     `drop_before_the_place` sets it to `None` once the place has been reached.
        //     `Option` keeps "still seeking" separate from a frame number, including frame zero.
        // Why:
        //     The shared trim helper tracks whether the target is still ahead across packets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let goal: number | undefined = target;
        // ```
        let mut goal = Some(target);
        // What:
        //     `while let Some(packet) = self.reader.next_packet().expect("reference packet")`
        //     loops over every packet the old reader returns, failing the test on a reader error;
        //     `packet.track_id != self.id` skips packets from other tracks.
        // Why:
        //     Only the selected audio track contributes audible samples,
        //     and the fixture container may interleave other tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (const packet = this.reader.nextPacket()) {
        //   if (packet.trackId !== this.id) continue;
        // ```
        while let Some(packet) = self.reader.next_packet().expect("reference packet") {
            if packet.track_id != self.id {
                continue;
            }
            // What:
            //     `let output = decode(&mut self.decoder, &packet)` borrows the decoder mutably and the packet
            //     and runs the supplied decode callback, returning the packet's interleaved samples.
            // Why:
            //     The callback hides whether this control uses the registry decoder or the HE-AAC decoder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const output = decode(this.decoder, packet);
            // ```
            let output = decode(&mut self.decoder, &packet);
            // What:
            //     `let from = packet.pts.get() + packet.trim_start.get() as i64` adds the packet's presentation timestamp
            //     to its `trim_start` in ticks; `as i64` widens the unsigned trim field to the signed timestamp type.
            //     `let start = frames_from_ticks(self.clock, self.rate, from)` converts that tick start to output frames.
            // Why:
            //     The presentation timestamp points at the packet before its start trim,
            //     and the shared trim helper needs the frame where this packet's audible samples begin.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const from = packet.pts.get() + packet.trimStart.get();
            // const start = framesFromTicks(this.clock, this.rate, from);
            // ```
            let from = packet.pts.get() + packet.trim_start.get() as i64;
            let start = frames_from_ticks(self.clock, self.rate, from);
            // What:
            //     `let kept = drop_before_the_place(&mut goal, start, output, self.width)` borrows the mutable goal,
            //     drops whole frames before the target from `output`, and returns the remaining samples;
            //     `&mut goal` lets the helper mark the target reached by setting it to `None`.
            // Why:
            //     The target may lie inside a packet, so the packet's leading frames must be removed before returning sound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kept = dropBeforeThePlace(goal, start, output, this.width);
            // ```
            let kept = drop_before_the_place(&mut goal, start, output, self.width);
            // What:
            //     `if !kept.is_empty()` returns `kept` when the trim helper left audible samples from the target onward.
            // Why:
            //     Packets fully before the target leave nothing and the loop continues to the next packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (kept.length > 0) return kept;
            // ```
            if !kept.is_empty() {
                return kept;
            }
        }
        // What:
        //     `return Vec::new()` returns an empty owned sample vector when no packets remained.
        // Why:
        //     The caller needs the same empty-samples answer as the player's end-of-stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Vec::new();
    }
}
