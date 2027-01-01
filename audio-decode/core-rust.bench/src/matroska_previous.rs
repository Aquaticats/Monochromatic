//! What:
//!     Runs the pinned Symphonia fork as the previous player's Matroska implementation.
//!     The fork exposed the AAC priming packet as normal decoded data,
//!     and its timestamp is negative on each AAC fixture.
//!     The tests request the same audible frames from each arm.
//! Why:
//!     The previous decoder is kept only as the control that the shared Matroska reader must match or beat.
//!     Its container wording,
//!     priming frame and seek history must stay observable so the comparison measures the old behavior.
//!     Each timed arm alternates with the shared player and two copies of this control,
//!     so a slow moment of the computer hits both programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Previous { open(case: Case): void; first(): number[]; whole(): number[]; peak(): number; seek(target: number, starts: [number, number][]): number[]; }
//! ```

/// What:
///     `super` is the parent `matroska_tests` module.
///     From it this module imports `Case`,
///     the record holding one fixture's bytes,
///     rate,
///     channels,
///     frame bounds and flags.
/// Why:
///     Every previous-player Matroska method reads the same fixture description the shared player uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Case } from "./matroska_tests.ts";
/// ```
use super::Case;
/// What:
///     `crate::previous_clock::ticks_from_frames` converts a requested output frame position
///     through the track's optional time base into container ticks.
/// Why:
///     The old Matroska reader seeks by a timestamp in ticks,
///     so each jump must request the same tick place as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ticksFromFrames } from "./previous_clock.ts";
/// ```
use crate::previous_clock::ticks_from_frames;
/// What:
///     `std::io::Cursor` wraps a borrowed fixture slice as an in-memory seekable source.
///     Its sibling `Vec<u8>` would own a copy;
///     the fixture lives for the whole test.
/// Why:
///     The old player reads from memory so storage latency is outside the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Cursor is a readable over a Uint8Array.
/// ```
use std::io::Cursor;
/// What:
///     `symphonia` is the pinned previous-player media library.
///     `AudioDecoder` is its decoder trait and `AudioDecoderOptions` holds decoder options;
///     `FormatReader` is its container reader trait;
///     `SeekMode::Accurate` asks for a precise seek and `SeekTo::Timestamp` seeks to a track timestamp;
///     `TrackType::Audio` selects an audio track;
///     `Hint` carries an empty probe hint;
///     `MediaSourceStream` wraps the in-memory source;
///     `TimeBase` is a rational tick length and `Timestamp` is a tick value.
///     Their siblings are the shared player's `Track`,
///     `Access` and `Opened`,
///     used by the candidate arm elsewhere.
/// Why:
///     The control must use the exact old reader,
///     decoder and timestamp types the previous player shipped with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no Node equivalent; this control runs the Rust crate the previous player used.
/// ```
use symphonia::core::{
    codecs::audio::{
        AudioDecoder,
        AudioDecoderOptions,
    },
    formats::{
        FormatReader,
        SeekMode,
        SeekTo,
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
    units::{
        TimeBase,
        Timestamp,
    },
};
/// What:
///     `TruePeakMeter` is the shared streaming peak meter both apps use for normalization.
///     Its sibling is a whole-buffer peak scan,
///     which would retain a second copy of the track.
/// Why:
///     The peak phase must feed the actual player meter the same audible span while both arms pay the same cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TruePeakMeter } from "../../../music-player/truepeak-core/src/true_peak_meter.ts";
/// ```
use truepeak_core::TruePeakMeter;

/// What:
///     `Previous<'a>` is one opened previous-player Matroska track.
///     `source` keeps the fork's packet and cluster cursor,
///     `decoder` holds one decoder for the selected track,
///     `id` is that track's identifier,
///     `time_base` converts requested output frames to container ticks,
///     and `case` borrows the fixture description and its bytes for the whole run.
///     The lifetime `'a` says every borrowed field lives at least as long as this track.
/// Why:
///     Timed turns need a fresh open,
///     and checks need repeated first,
///     whole,
///     peak and seek reads from the same bytes.
///     Keeping the reader and decoder in one struct reproduces the old player's state and cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Previous {
///   source: FormatReader;
///   decoder: AudioDecoder;
///   id: number;
///   timeBase?: TimeBase;
///   case: Case;
/// }
/// ```
pub(super) struct Previous<'a> {
    /// What:
    ///     `source: Box<dyn FormatReader + 'a>` is the fork's container reader behind a heap trait object.
    ///     `Box<dyn ...>` owns one value of an unknown concrete type;
    ///     its sibling `Rc<dyn ...>` would share ownership,
    ///     while this track owns its reader alone.
    ///     The `'a` bound lets the reader borrow the fixture bytes.
    /// Why:
    ///     The old player opened different Matroska fixtures through one common reader interface.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// source: FormatReader;
    /// ```
    source: Box<dyn FormatReader + 'a>,
    /// What:
    ///     `decoder: Box<dyn AudioDecoder>` is one old decoder for the selected track behind a heap trait object.
    /// Why:
    ///     Every packet of the track is decoded by the same old registry decoder before its samples are compared.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decoder: AudioDecoder;
    /// ```
    decoder: Box<dyn AudioDecoder>,
    /// What:
    ///     `id: u32` is the selected track's identifier as Symphonia reports it.
    ///     Its sibling `usize` is for indexing sample arrays,
    ///     while packet `track_id` fields use `u32`.
    /// Why:
    ///     Every non-selected packet,
    ///     including another audio track,
    ///     must be ignored exactly as the old player ignored it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: number;
    /// ```
    id: u32,
    /// What:
    ///     `time_base: Option<TimeBase>` is the selected track's optional rational tick length.
    ///     `Some(base)` carries the ratio;
    ///     `None` means one tick is one frame.
    ///     Its sibling `Duration` is an absolute tick span rather than the length of one tick.
    /// Why:
    ///     A seek target in output frames must be converted back to the container's tick units before asking for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// timeBase?: TimeBase;
    /// ```
    time_base: Option<TimeBase>,
    /// What:
    ///     `case: &'a Case<'a>` borrows the fixture description used to convert channel counts,
    ///     interleave samples,
    ///     apply leading and trailing trims and read the frame counts.
    /// Why:
    ///     The previous arm and the shared arm must read the same bytes with the same rate,
    ///     channel and trim metadata.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// case: Case;
    /// ```
    case: &'a Case<'a>,
}

/// What:
///     The `impl<'a> Previous<'a>` block holds the previous player's open,
///     read,
///     trim,
///     peak,
///     timeline and seek methods.
///     The lifetime `'a` ties every opened track to the borrowed fixture it reads.
/// Why:
///     These methods reproduce the old Matroska player's state changes and costs for each timed phase and sample check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Previous
/// ```
impl<'a> Previous<'a> {
    /// What:
    ///     `open` starts a new previous-player Matroska track with no cached handles or decoder state.
    ///     It wraps the fixture bytes in an in-memory stream,
    ///     probes the container,
    ///     chooses the first audio track,
    ///     builds its old decoder and records the track id and time base.
    /// Why:
    ///     Each measurement includes a fresh open,
    ///     and probing plus track selection is part of the cost a listener pays before sound starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(case: Case): Previous {
    ///   const source = probe(new Hint(), new MediaSourceStream(new Cursor(case.bytes)));
    ///   const track = source.firstTrackKnownCodec(TrackType.Audio);
    ///   return new Previous(source, codecs.makeAudioDecoder(track.codecParams), track.id, track.timeBase, case);
    /// }
    /// ```
    pub(super) fn open(case: &'a Case<'a>) -> Self {
        // What:
        //     `MediaSourceStream::new(Box::new(Cursor::new(case.bytes)), Default::default())` wraps the borrowed
        //     fixture bytes in a Cursor, puts it on the heap with `Box::new`, and gives it to Symphonia's stream.
        //     `Box<T>` is an owning heap pointer; its siblings `Rc<T>` and `Arc<T>` share ownership with counting.
        // Why:
        //     The old container reader needs a seekable media source over the fixture bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = new MediaSourceStream(new Cursor(case.bytes));
        // ```
        let stream = MediaSourceStream::new(Box::new(Cursor::new(case.bytes)), Default::default());
        // Probe the in-memory bytes with the previous player's format registry.
        let source = symphonia::default::get_probe()
            .probe(&Hint::new(), stream, Default::default(), Default::default())
            .expect("reference Matroska stream");
        // Select the first known audio track from the opened container.
        let track = source
            .first_track_known_codec(TrackType::Audio)
            .expect("reference audio");
        // What:
        //     `track.codec_params.as_ref().and_then(|found| return found.audio()).expect("codec")`
        //     borrows the optional codec parameters, keeps the audio variant through a closure,
        //     and unwraps it or stops the test if the track is not audio.
        // Why:
        //     The old decoder is built from the audio codec parameters the container reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const params = track.codecParams?.audio();
        // ```
        let params = track
            .codec_params
            .as_ref()
            .and_then(|found| return found.audio())
            .expect("codec");
        // Build the old Symphonia decoder for those parameters.
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("reference decoder");
        // Copy the selected track's id and optional time base for packet filtering and seek conversion.
        let id = track.id;
        let time_base = track.time_base;
        // What:
        //     `Self { source, decoder, id, time_base, case }` builds the record using shorthand field names.
        // Why:
        //     The opened reader, decoder and fixture metadata become one previous-player track for the next phase.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Previous(source, decoder, id, timeBase, kase);
        // ```
        return Self {
            source,
            decoder,
            id,
            time_base,
            case,
        };
    }

    /// What:
    ///     `next` reads the next packet of the selected track and decodes it to interleaved floats,
    ///     returning the packet timestamp in ticks together with the untrimmed samples,
    ///     including a Vorbis primer of zero length.
    ///     `None` means the container has no more selected packets.
    /// Why:
    ///     Every higher method works on the same packet stream,
    ///     and the timestamp is kept so a seek can match a landed packet to its recorded timeline place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function next(): [bigint, number[]] | undefined {
    ///   for (;;) { const packet = source.nextPacket(); if (!packet) return undefined;
    ///     if (packet.trackId !== this.id) continue; const output: number[] = [];
    ///     decoder.decode(packet).copyToVecInterleaved(output); return [packet.pts, output]; }
    /// }
    /// ```
    fn next(&mut self) -> Option<(i64, Vec<f32>)> {
        // What:
        //     `while let Some(packet) = self.source.next_packet().expect("reference packet")`
        //     keeps asking the old reader for the next packet until it answers `None`;
        //     each packet is unwrapped from its `Option` by the loop pattern.
        // Why:
        //     A Matroska file may interleave several tracks, and this loop must find the selected one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (const packet = source.nextPacket())
        // ```
        while let Some(packet) = self.source.next_packet().expect("reference packet") {
            if packet.track_id != self.id {
                continue;
            }
            // Allocate one empty interleaved float list for this packet's decoded samples.
            let mut output: Vec<f32> = Vec::new();
            // What:
            //     `self.decoder.decode(&packet).expect("reference PCM")` borrows the packet and decodes it,
            //     and `.copy_to_vec_interleaved(&mut output)` copies the result into the list in interleaved order.
            //     `&mut output` lends the list mutably so it can be filled.
            // Why:
            //     The comparison needs owned samples independent of the decoder's internal buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.decoder.decode(packet).copyToVecInterleaved(output);
            // ```
            self.decoder
                .decode(&packet)
                .expect("reference PCM")
                .copy_to_vec_interleaved(&mut output);
            // What:
            //     `Some((packet.pts.get(), output))` wraps the tuple of timestamp and samples
            //     in the present variant of `Option`, and the explicit `return` hands it to the caller.
            // Why:
            //     `Some` means a packet was decoded and `None` at the end means end of track.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [packet.pts, output];
            // ```
            return Some((packet.pts.get(), output));
        }
        // What:
        //     `return None;` constructs the absent variant of `Option`, meaning no selected packet remains.
        // Why:
        //     The callers stop their loops when the track ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }

    /// What:
    ///     `first` decodes through the first audible packet even when the first AAC packet is wholly encoder delay,
    ///     returning the first samples after dropping the fixture's leading frames.
    /// Why:
    ///     A listener waits for the first sound,
    ///     and the old path must skip the same priming frames as the shared reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function first(): number[] {
    ///   let skip = case.leading * case.channels;
    ///   for (;;) { const [, samples] = next(); if (!samples) break;
    ///     if (samples.length > skip) return skip === 0 ? samples : samples.slice(skip);
    ///     skip -= samples.length; }
    ///   throw new Error("no reference sound");
    /// }
    /// ```
    pub(super) fn first(&mut self) -> Vec<f32> {
        // What:
        //     `self.case.leading * self.case.channels` converts the fixture's leading frame count
        //     into an interleaved sample count to discard before the audible start.
        //     The type is `usize`, the index-sized unsigned integer used for slice lengths and indexes.
        // Why:
        //     Encoder priming and container edits are reported in frames, while a sample buffer is interleaved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let skip = case.leading * case.channels;
        // ```
        let mut skip = self.case.leading * self.case.channels;
        // Read and decode packets until one reaches past the remaining leading samples.
        while let Some((_, samples)) = self.next() {
            // What:
            //     `samples.len() > skip` is true when this packet contains at least one audible sample;
            //     `samples[skip..].to_vec()` slices away the first `skip` samples and copies the rest into an owned vector.
            // Why:
            //     The first audible packet may start with a whole priming packet,
            //     so earlier packets only reduce the remaining skip count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (samples.length > skip) return skip === 0 ? samples : samples.slice(skip);
            // ```
            if samples.len() > skip {
                if skip == 0 {
                    return samples;
                }
                return samples[skip..].to_vec();
            }
            // Drop this whole packet from the remaining leading sample count.
            skip -= samples.len();
        }
        // Stop the test if the fixture never produced audible samples.
        panic!("no reference sound");
    }

    /// What:
    ///     `whole` reads the old decoder's whole track and retains the exact interval in the reference,
    ///     dropping the fixture's leading and trailing trims.
    /// Why:
    ///     Whole-playback timing must include every packet,
    ///     while sample checks compare only the same audible interval as the shared player.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function whole(): number[] {
    ///   const audio = first();
    ///   for (;;) { const nextPacket = next(); if (!nextPacket) break; audio.push(...nextPacket[1]); }
    ///   audio.length = audio.length - case.trailing * case.channels;
    ///   return audio;
    /// }
    /// ```
    pub(super) fn whole(&mut self) -> Vec<f32> {
        // Start with the first audible packet's samples.
        let mut audio = self.first();
        // Decode and append every remaining packet of the track.
        while let Some((_, samples)) = self.next() {
            audio.extend(samples);
        }
        // What:
        //     `audio.len().checked_sub(self.case.trailing * self.case.channels)` subtracts the trailing trim
        //     in interleaved samples, returning `Option<usize>` and `None` instead of underflowing when too short;
        //     `.expect("tail trim")` stops the test if the fixture ends before its declared trim.
        // Why:
        //     The old Matroska path may retain padding frames, and the comparison must remove the same tail as the shared reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = audio.length - case.trailing * case.channels;
        // ```
        let end = audio
            .len()
            .checked_sub(self.case.trailing * self.case.channels)
            .expect("tail trim");
        // Shorten the owned list to the audible end and return it.
        audio.truncate(end);
        return audio;
    }

    /// What:
    ///     `peak` feeds the actual player meter the same audible span without storing a second track,
    ///     returning the measured true peak.
    /// Why:
    ///     Peak measurement is a separate D203 phase,
    ///     and the old and shared arms must feed the meter the same samples.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function peak(): number {
    ///   const meter = new TruePeakMeter(case.channels);
    ///   let remaining = case.frames * case.channels, skip = case.leading * case.channels;
    ///   for (;;) { const nextPacket = next(); if (!nextPacket) break; const samples = nextPacket[1];
    ///     const start = Math.min(skip, samples.length); skip -= start;
    ///     const count = Math.min(samples.length - start, remaining);
    ///     meter.feed(samples.slice(start, start + count)); remaining -= count; }
    ///   if (remaining !== 0) throw new Error("reference ended before its last audible frame");
    ///   return meter.peak();
    /// }
    /// ```
    pub(super) fn peak(&mut self) -> f32 {
        // Construct a streaming true-peak meter for the fixture's interleaved channel count.
        let mut meter = TruePeakMeter::new(self.case.channels);
        // Count samples still to feed: audible frames times channels.
        let mut remaining = self.case.frames * self.case.channels;
        // Start with the fixture's leading sample count to skip.
        let mut skip = self.case.leading * self.case.channels;
        // Feed each decoded packet's audible portion into the meter.
        while let Some((_, samples)) = self.next() {
            // How many leading samples of this packet still fall before the audible span.
            let start = skip.min(samples.len());
            // Reduce the remaining skip by the samples consumed in this packet.
            skip -= start;
            // Take at most the samples left before the declared audible end.
            let count = (samples.len() - start).min(remaining);
            // What:
            //     `meter.feed(&samples[start..start + count])` borrows the audible slice of this packet
            //     read-only and streams it into the true-peak meter.
            // Why:
            //     The meter needs the same interleaved samples the listener hears, without a second track copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // meter.feed(samples.subarray(start, start + count));
            // ```
            meter.feed(&samples[start..start + count]);
            // Subtract the samples just fed from the remaining audible count.
            remaining -= count;
        }
        // What:
        //     `assert_eq!(remaining, 0, "reference ended before its last audible frame")` stops the test
        //     when the old track produced fewer audible samples than the fixture declares.
        // Why:
        //     A truncated old output would make the peak comparison meaningless.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (remaining !== 0) throw new Error("reference ended before its last audible frame");
        // ```
        assert_eq!(
            remaining, 0,
            "reference ended before its last audible frame"
        );
        // Return the measured peak value as one 32-bit float.
        return meter.peak();
    }

    /// What:
    ///     `timeline` records every packet's original timestamp and its starting audible frame once,
    ///     outside every timed run,
    ///     and returns the pairs in order.
    /// Why:
    ///     Millisecond timestamps can differ from the frame clock by a tick.
    ///     Subtracting the exposed AAC delay moves packet zero before the audible origin.
    ///     Vorbis produces no frames from its initial packet,
    ///     so it needs no such correction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function timeline(): [bigint, bigint][] {
    ///   const starts: [bigint, bigint][] = [];
    ///   let frame = -case.leading;
    ///   for (;;) { const nextPacket = next(); if (!nextPacket) break;
    ///     starts.push([nextPacket[0], frame]); frame += nextPacket[1].length / case.channels; }
    ///   if (frame !== case.frames + case.trailing) throw new Error("timeline length");
    ///   return starts;
    /// }
    /// ```
    pub(super) fn timeline(&mut self) -> Vec<(i64, i64)> {
        // Create an empty list of `(timestamp, starting frame)` pairs.
        let mut starts = Vec::new();
        // What:
        //     `let mut frame = -(self.case.leading as i64);` starts the frame coordinate at minus the leading frame count.
        //     `as i64` widens the platform-sized count to the signed integer used for frame positions,
        //     and unary `-` makes the priming region negative before audible frame zero.
        // Why:
        //     AAC priming packets have negative timestamps, and the audible origin is frame zero after leading frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let frame = -case.leading;
        // ```
        let mut frame = -(self.case.leading as i64);
        // Record every packet's timestamp and frame start while decoding the whole track.
        while let Some((pts, samples)) = self.next() {
            // Append this packet's timestamp and current starting frame into the pair list.
            starts.push((pts, frame));
            // Advance the frame position by this packet's frame count (interleaved samples divided by channels).
            frame += (samples.len() / self.case.channels) as i64;
        }
        // What:
        //     `assert_eq!(frame, (self.case.frames + self.case.trailing) as i64)` checks that the decoded
        //     packet lengths cover the audible frames plus trailing padding after starting at minus leading.
        // Why:
        //     The timeline lookup and seek slicing rely on every fixture packet landing inside this coordinate system.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (frame !== case.frames + case.trailing) throw new Error("timeline");
        // ```
        assert_eq!(frame, (self.case.frames + self.case.trailing) as i64);
        return starts;
    }

    /// What:
    ///     `seek` uses the original 80 ms overlap history and then retains samples from the requested frame.
    ///     `target` is an output frame on the audible timeline,
    ///     and `starts` is the recorded packet timeline.
    ///     It converts the earlier seek point to container ticks,
    ///     asks the old reader for an accurate timestamp,
    ///     resets the decoder and slices the first landed packet that reaches the target.
    /// Why:
    ///     A listener hears sound from the requested place,
    ///     and the old player rebuilt up to 80 ms of decoder history
    ///     before dropping samples so a jump matches continuous playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function seek(target: number, starts: [bigint, bigint][]): number[] {
    ///   const history = Math.trunc(case.rate * 80 / 1000);
    ///   const ticks = ticksFromFrames(timeBase, case.rate, Math.max(0, target - history));
    ///   source.seek(Accurate, { ts: ticks, trackId: id }); decoder.reset();
    ///   for (;;) { const nextPacket = next(); if (!nextPacket) break;
    ///     const [time, samples] = nextPacket;
    ///     const index = starts.findIndex(([pts]) => pts === time);
    ///     const before = Math.max(0, target - starts[index][1]) * case.channels;
    ///     if (before >= samples.length) continue;
    ///     const count = Math.min(samples.length - before, (case.frames - target) * case.channels);
    ///     return samples.slice(before, before + count);
    ///   }
    ///   throw new Error("reference seek produced no sound");
    /// }
    /// ```
    pub(super) fn seek(
        &mut self,
        target: usize,
        starts: &[(i64, i64)],
    ) -> Vec<f32> {
        // Copy the sample rate and compute the 80 ms history in output frames.
        let rate = self.case.rate;
        let history = rate as usize * 80 / 1000;
        // What:
        //     `ticks_from_frames(self.time_base, rate, target.saturating_sub(history) as i64)`
        //     asks for the frame place up to 80 ms before the target,
        //     saturating at zero so the subtraction cannot wrap, and converts it to container ticks.
        // Why:
        //     The old reader seeks by timestamp, and 80 ms is the pre-roll history it decoded before the place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ticks = ticksFromFrames(timeBase, rate, Math.max(0, target - history));
        // ```
        let ticks = ticks_from_frames(self.time_base, rate, target.saturating_sub(history) as i64);
        // What:
        //     `self.source.seek(SeekMode::Accurate, SeekTo::Timestamp { ts: Timestamp::new(ticks), track_id: self.id })`
        //     asks the old reader to move precisely to that timestamp on the selected track;
        //     `Timestamp::new(ticks)` wraps the tick count and `.expect("reference seek")` fails on refusal.
        // Why:
        //     The control must reproduce the old container seek and its pre-roll behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // source.seek(SeekMode.Accurate, { ts: ticks, trackId: id });
        // ```
        self.source
            .seek(
                SeekMode::Accurate,
                SeekTo::Timestamp {
                    ts: Timestamp::new(ticks),
                    track_id: self.id,
                },
            )
            .expect("reference seek");
        // Clear decoder history so samples before the landed place cannot leak into the new position.
        self.decoder.reset();
        // Loop over packets decoded from the landed position until one reaches the requested frame.
        while let Some((time, mut samples)) = self.next() {
            // What:
            //     `starts.binary_search_by_key(&time, |entry| return entry.0)` searches the sorted timeline
            //     for the entry whose timestamp equals this packet's timestamp;
            //     `.expect("packet PTS")` fails if the old reader landed on an unrecorded packet.
            // Why:
            //     The matching timeline entry gives the frame position where this packet begins.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const index = starts.findIndex(([pts]) => pts === time);
            // ```
            let index = starts
                .binary_search_by_key(&time, |entry| return entry.0)
                .expect("packet PTS");
            // What:
            //     `(target as i64 - starts[index].1).max(0) as usize * self.case.channels`
            //     computes the interleaved sample offset of the target inside this packet;
            //     `max(0)` clamps a packet that starts after the target, and `as usize` makes the offset indexable.
            // Why:
            //     Packets landed before the target are skipped by this offset rather than re-decoding from the target.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const before = Math.max(0, target - starts[index][1]) * channels;
            // ```
            let before = (target as i64 - starts[index].1).max(0) as usize * self.case.channels;
            // If this whole packet lies before the target, continue to the next landed packet.
            if before >= samples.len() {
                continue;
            }
            // What:
            //     `(samples.len() - before).min((self.case.frames - target) * self.case.channels)`
            //     takes the samples available after the offset but never more than remain until the audible end.
            // Why:
            //     The returned slice must stop at the fixture's declared last audible frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const count = Math.min(samples.length - before, (case.frames - target) * channels);
            // ```
            let count =
                (samples.len() - before).min((self.case.frames - target) * self.case.channels);
            // What:
            //     `samples.copy_within(before..before + count, 0)` copies the kept range to the start of the
            //     same buffer without allocating; `samples.truncate(count)` then drops the old prefix and tail.
            // Why:
            //     This yields the requested packet slice as an owned vector for the caller to check.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // samples.copyWithin(0, before, before + count); samples.length = count;
            // ```
            samples.copy_within(before..before + count, 0);
            samples.truncate(count);
            return samples;
        }
        // What:
        //     `panic!` stops the test with the fixture name and target when the old seek produced no packet
        //     reaching the requested place; the formatting placeholders insert `self.case.name` and `target`.
        // Why:
        //     A missing reference sound would make the seek comparison meaningless.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`reference seek produced no sound for ${case.name} at ${target}`);
        // ```
        panic!(
            "reference seek produced no sound for {} at {target}",
            self.case.name
        );
    }
}
