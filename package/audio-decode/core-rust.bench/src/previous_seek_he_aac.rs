//! HE-AAC seek control from `desktop-app/src/decode.rs`
//! and `audio-decode/core-rust/src/aac.rs` at `22151f56da04`.
//! Both arms open the same bytes once.
//! Each jump includes packet lookup,
//! decoder reset,
//! hidden packet synthesis and the first requested samples.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Compare the old HE-AAC seek path with the shared MP4 player on equal fixtures.
//! ```

/// What:
///     `super` is the parent `previous_seek` module.
///     From it this file imports `Previous`,
///     the opened-track type with its reader and seek helper;
///     `frames_from_ticks`,
///     the old tick-to-frame conversion,
///     and `seek_to_before_the_place`,
///     the shared pre-roll planner both players use.
/// Why:
///     The HE-AAC control is a specialization of the common old-player seek state,
///     so it reuses the parent's opener,
///     unpacking and frame conversion without copying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Previous, framesFromTicks, seekToBeforeThePlace } from "./previous_seek.ts";
/// ```
use super::{
    Previous,
    frames_from_ticks,
    seek_to_before_the_place,
};
/// What:
///     `crate::compare_playback_cost` is the shared turn-rotating timing judge.
///     `CANDIDATE` is the arm number (1) that selects the shared player;
///     `compare_turns` rotates candidate and control,
///     extends overlapping samples,
///     and records failures.
/// Why:
///     HE-AAC cold and replay seeks must be compared with the same median and control rule as every D203 case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CANDIDATE, compareTurns } from "./compare_playback_cost.ts";
/// ```
use crate::compare_playback_cost::{
    CANDIDATE,
    compare_turns,
};
/// What:
///     `aac_decoder` is the external HE-AAC decoder crate the previous player used for this comparison.
///     `AudioSpecificConfig` is its parsed AudioSpecificConfig record,
///     `Decoder` is its raw HE-AAC decoder,
///     `Ps` is its parametric-stereo setting (Present or absent),
///     and `Sbr` is its spectral-band-replication setting,
///     carrying the reconstructed output rate when present.
///     Their siblings are the production `rusty_aac` decoder,
///     used for current playback and an upstream sample control.
/// Why:
///     This file is the old-player control for HE-AAC seeks,
///     so it must run the old `aac_decoder` implementation with the profile's actual output clock and channel expansion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no Node equivalent; this control runs the Rust crate the previous player used.
/// ```
use aac_decoder::{
    AudioSpecificConfig,
    Decoder,
    Ps,
    Sbr,
};
/// What:
///     `monochromatic_audio_decode::playback` is the shared player's dispatching playback layer.
///     `Access::Complete` tells the reader the whole file is available,
///     `Opened::open` probes the MP4 bytes into a playable track,
///     and `Track` is the format-agnostic track whose methods this test calls for the candidate arm.
///     Their siblings are the lower-level MP4 reader and packet decoder,
///     which the shared player hides.
/// Why:
///     The candidate arm of the HE-AAC seek test must use the same public playback track the music player opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, Opened, Track } from "../../../audio-decode/core-rust/src/playback.ts";
/// ```
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
    Track,
};
/// What:
///     `TakeATurn` is the trait the shared comparison helper calls to time one arm of one turn.
///     Its `take_a_turn` method receives the arm number and returns that turn's durations.
/// Why:
///     Implementing it lets `compare_turns` alternate the shared track and the old decoder on every turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TakeATurn } from "../../../speed-comparison-in-turns/core-rust/src/taking_turns.ts";
/// ```
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
/// What:
///     `std` is Rust's standard library.
///     `hint::black_box` blocks optimization of the timed result.
///     `io::Cursor` wraps the in-memory fixture bytes as a source for the shared MP4 player.
///     `Duration` and `Instant` are the monotonic timing types.
///     Their siblings are an owned `Vec<u8>` source copy and `SystemTime`,
///     which can jump with the wall clock.
/// Why:
///     Both arms read the same static fixture in memory and each jump is timed with a monotonic clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { performance } from "node:perf_hooks";
/// // Built in: a Cursor is a readable over a Uint8Array, and `blackBox` is a benchmark fence.
/// ```
use std::{
    hint::black_box,
    io::Cursor,
    time::{
        Duration,
        Instant,
    },
};
/// What:
///     `symphonia` is the pinned previous-player demuxer library.
///     `TrackType::Audio` selects the audio track,
///     `Hint` carries an empty probe hint,
///     and `MediaSourceStream` wraps the in-memory fixture for the old player's probe.
/// Why:
///     The old HE-AAC control uses Symphonia only to read the MP4 packet timestamps and bytes,
///     then decodes them with the old `aac_decoder` crate.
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
    io::MediaSourceStream,
};

/// What:
///     `HighEfficiency` groups the old HE-AAC decoder with its parsed configuration.
///     `config: AudioSpecificConfig` is the parsed sample-rate,
///     channel and SBR/PS profile,
///     and `raw: Decoder` is the mutable raw packet decoder that is recreated on each seek.
///     Its sibling is a decoder-less control that would only time demuxing without synthesis.
/// Why:
///     Recreating `raw` from the same `config` on every jump matches the old player's fresh decoder,
///     and both fields are needed by the decode closure in `he_at`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HighEfficiency = { config: AudioSpecificConfig; raw: Decoder };
/// ```
struct HighEfficiency {
    /// What:
    ///     `config: AudioSpecificConfig` is the old decoder's parsed AudioSpecificConfig record,
    ///     including the SBR output rate and parametric-stereo flag.
    ///     Its sibling `Decoder` holds the mutable decoder state built from this config.
    /// Why:
    ///     Each seek creates a fresh `Decoder` from the same parsed profile.
    config: AudioSpecificConfig,
    /// What:
    ///     `raw: Decoder` is the old crate's mutable raw HE-AAC decoder.
    /// Why:
    ///     Decoding packets advances this decoder,
    ///     and a seek replaces it with a fresh one.
    raw: Decoder,
}

/// What:
///     The `impl Previous<HighEfficiency>` block opens an old HE-AAC track
///     and performs its extra-history seek and trim.
/// Why:
///     HE-AAC needs the old profile-specific setup and a longer pre-roll than the common 80 ms,
///     and both live beside each other for the benchmark test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Previous<HighEfficiency>.openHe(bytes), .heAt(target)
/// ```
impl Previous<HighEfficiency> {
    /// What:
    ///     `open_he` probes `bytes` with the old Symphonia reader,
    ///     selects the audio track and its `AudioSpecificConfig`,
    ///     requires an SBR profile with its reconstructed sample rate,
    ///     sets the channel width to two when parametric stereo is present or else the config's own channel count,
    ///     reads the track's clock,
    ///     start and duration into frame bounds,
    ///     and returns a `Previous<HighEfficiency>`.
    ///     This branch used `aac-decoder` with the profile's actual output clock:
    ///     a PS stream expands a single core channel to two presentation channels.
    /// Why:
    ///     HE-AAC signals a lower encoded core rate and reconstructs a higher output rate through SBR,
    ///     and HE-AAC v2 adds parametric stereo,
    ///     so the old control must use the profile's real output clock and width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static openHe(bytes: Uint8Array): Previous<HighEfficiency> {
    ///   const reader = probe(new Hint(), new MediaSourceStream(new Cursor(bytes)));
    ///   const track = reader.firstTrackKnownCodec(TrackType.Audio);
    ///   const config = AudioSpecificConfig.parse(track.codecParams.audio().extraData);
    ///   const rate = config.sbr().sampleRate; // Sbr.Present
    ///   const width = config.ps() === Ps.Present ? 2 : config.channels();
    ///   ...
    ///   return new Previous(..., new HighEfficiency(config, new Decoder(config)));
    /// }
    /// ```
    fn open_he(bytes: &'static [u8]) -> Self {
        // What:
        //     `MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default())`
        //     builds an in-memory source over the static fixture bytes for the old reader.
        // Why:
        //     Both arms open the same bytes once, and Symphonia's probe expects this stream wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const media = new MediaSourceStream(new Cursor(bytes));
        // ```
        let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        // What:
        //     `symphonia::default::get_probe().probe(&Hint::new(), media, ...)`
        //     returns the old format reader; `.expect("old reader")` fails the test if probing fails.
        // Why:
        //     The control must read MP4 packet framing with the previous player's demuxer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = probe(new Hint(), media);
        // ```
        let reader = symphonia::default::get_probe()
            .probe(&Hint::new(), media, Default::default(), Default::default())
            .expect("old reader");
        // What:
        //     `reader.first_track_known_codec(TrackType::Audio).expect("track")` selects the audio track.
        // Why:
        //     The fixture contains one audio track whose packets drive the old HE decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const track = reader.firstTrackKnownCodec(TrackType.Audio);
        // ```
        let track = reader
            .first_track_known_codec(TrackType::Audio)
            .expect("track");
        // What:
        //     `track.codec_params.as_ref().and_then(|p| return p.audio()).expect("AAC")`
        //     extracts the audio codec parameters, failing if the track is not AAC.
        // Why:
        //     The HE-AAC configuration lives in the audio codec parameters' extra data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const params = track.codecParams?.audio();
        // ```
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| return p.audio())
            .expect("AAC");
        // What:
        //     `AudioSpecificConfig::parse(params.extra_data.as_deref().expect("config")).expect("AudioSpecificConfig")`
        //     borrows the optional codec extra data as a byte slice (`as_deref`) and parses it into the old crate's config;
        //     `.expect(...)` fails the test if the data is missing or unparseable.
        // Why:
        //     HE-AAC decoding needs the AudioSpecificConfig to learn the SBR rate and channel layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const config = AudioSpecificConfig.parse(params.extraData);
        // ```
        let config = AudioSpecificConfig::parse(params.extra_data.as_deref().expect("config"))
            .expect("AudioSpecificConfig");
        // What:
        //     `let Sbr::Present { sample_rate: rate } = config.sbr() else { panic!(...) };`
        //     matches only the present-SBR variant and binds its reconstructed `sample_rate` to `rate`;
        //     any other SBR state panics with the fixture's missing-SBR message.
        // Why:
        //     Only HE-AAC has SBR, and the fixture must be HE-AAC for this control to mean anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sbr = config.sbr();
        // if (sbr.kind !== "Present") panic("missing SBR in HE-AAC fixture");
        // const rate = sbr.sampleRate;
        // ```
        let Sbr::Present {
            sample_rate: rate,
        } = config.sbr()
        else {
            panic!("missing SBR in HE-AAC fixture");
        };
        // What:
        //     `assert_eq!(params.sample_rate, Some(rate))` checks the track advertises the same rate SBR reconstructs.
        // Why:
        //     The old branch used the profile's actual output clock, and a disagreement means the fixture is not what this test expects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(params.sampleRate).toBe(rate);
        // ```
        assert_eq!(params.sample_rate, Some(rate));
        // What:
        //     `width` is two when `config.ps() == Ps::Present`, otherwise `config.channels()`.
        //     `Ps::Present` marks parametric stereo, which the old decoder expands from one core channel to two presentation channels.
        // Why:
        //     Interleaved trimming and sample offsets need the real presentation channel count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = config.ps() === Ps.Present ? 2 : config.channels();
        // ```
        let width = if config.ps() == Ps::Present {
            2
        } else {
            config.channels()
        };
        // What:
        //     `clock`, `lowest` and `highest` copy the track's optional time base and
        //     convert its start timestamp and optional duration ticks to frame bounds with `frames_from_ticks`.
        // Why:
        //     The seek planner clamps requests with these bounds, and the decoder strips trims in output frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clock = track.timeBase;
        // const lowest = framesFromTicks(clock, rate, track.startTs.get());
        // const highest = track.duration === undefined ? undefined : lowest + framesFromTicks(clock, rate, track.duration.get());
        // ```
        let clock = track.time_base;
        let lowest = frames_from_ticks(clock, rate, track.start_ts.get());
        let highest = track.duration.map(|ticks| {
            return lowest + frames_from_ticks(clock, rate, ticks.get() as i64);
        });
        // What:
        //     `Self { decoder: HighEfficiency { raw, config }, id, clock, lowest, highest, rate, width, reader }`
        //     builds the generic old-track state with a fresh old HE decoder and the profile's output clock and width.
        // Why:
        //     The control starts from the same opened state the old player had,
        //     before any seek reset or preset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Previous(reader, { raw: new Decoder(config), config }, track.id, clock, rate, width, lowest, highest);
        // ```
        return Self {
            decoder: HighEfficiency {
                raw: Decoder::new(&config),
                config,
            },
            id: track.id,
            clock,
            lowest,
            highest,
            rate,
            width,
            reader,
        };
    }

    /// What:
    ///     `he_at` seeks the old HE-AAC track to the requested frame `target`
    ///     and returns the first requested interleaved samples.
    ///     It retains the previous player's extra history before its common 80 ms:
    ///     `EXTRA_MS = 250 - 80` is the additional 170 ms,
    ///     `before` subtracts that many frames at `self.rate` from `target`,
    ///     and `seek_to_before_the_place(before, ...)` asks the old reader to land before it.
    ///     It replaces the raw decoder with a fresh `Decoder::new(&config)`,
    ///     then reads packets with `read_to_place` and a decode closure that:
    ///     decodes `packet.data` with the old raw decoder,
    ///     takes its interleaved samples and channel count,
    ///     converts `trim_start` and `trim_end` ticks to frame samples with `frames_from_ticks`,
    ///     clamps the front trim to the sample length and the end trim to at least the front,
    ///     and returns the sliced samples as a new `Vec<f32>`.
    /// Why:
    ///     The old HE-AAC player needed 250 ms before the place to rebuild SBR history,
    ///     and its presentation trims must be applied in output frames before dropping whole packets,
    ///     or the control's audible start would differ from the candidate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heAt(target: number): number[] {
    ///   const EXTRA_MS = 250 - 80;
    ///   const before = Math.max(0, target - Math.trunc((this.rate * EXTRA_MS) / 1000));
    ///   seekToBeforeThePlace(before, this.rate, this.lowest, this.highest, this);
    ///   this.decoder.raw = new Decoder(this.decoder.config);
    ///   return this.readToPlace(target, (decoder, packet) => { ... });
    /// }
    /// ```
    fn he_at(
        &mut self,
        target: i64,
    ) -> Vec<f32> {
        /// What:
        ///     `const EXTRA_MS: i64 = 250 - 80;` is the old player's extra seek history in milliseconds
        ///     beyond the shared 80 ms pre-roll,
        ///     evaluated at compile time.
        ///     `i64` matches the signed frame arithmetic;
        ///     its siblings `u32` and `u64` cannot hold a negative result.
        /// Why:
        ///     The old HE-AAC path decoded 250 ms before the place instead of the common 80 ms,
        ///     and the benchmark must reproduce that extra history to compare the same work.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const EXTRA_MS = 250 - 80;
        /// ```
        const EXTRA_MS: i64 = 250 - 80;
        // What:
        //     `rate`, `clock` and `before` copy the output rate and time base and compute
        //     `target.saturating_sub(i64::from(rate) * EXTRA_MS / 1000)`:
        //     the extra history in frames is `rate * EXTRA_MS / 1000`, and `saturating_sub` stops at zero
        //     rather than wrapping below it when the target is near the file's start.
        // Why:
        //     The old seek needs to ask for an earlier position that may lie before the file's first frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = this.rate, clock = this.clock;
        // const before = Math.max(0, target - Math.trunc((rate * EXTRA_MS) / 1000));
        // ```
        let rate = self.rate;
        let clock = self.clock;
        let before = target.saturating_sub(i64::from(rate) * EXTRA_MS / 1000);
        // What:
        //     `seek_to_before_the_place(before, rate, self.lowest, self.highest, self).expect("seek")`
        //     moves the old reader to a position before the earlier history target,
        //     using the shared planner and failing the test on error.
        // Why:
        //     The shared planner handles readers that overshoot or refuse positions near the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // seekToBeforeThePlace(before, rate, this.lowest, this.highest, this);
        // ```
        seek_to_before_the_place(before, rate, self.lowest, self.highest, self).expect("seek");
        // What:
        //     `self.decoder.raw = Decoder::new(&self.decoder.config)` replaces the raw decoder with a fresh one
        //     built from the stored configuration, matching the old player's reset on every seek.
        // Why:
        //     HE-AAC synthesis carries history from earlier packets, so a seek must start a clean decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.decoder.raw = new Decoder(this.decoder.config);
        // ```
        self.decoder.raw = Decoder::new(&self.decoder.config);
        // What:
        //     `return self.read_to_place(target, |decoder, packet| { ... })` runs the shared packet loop
        //     with a closure that decodes with the old raw decoder and returns the packet's trimmed samples.
        //     Inside the closure:
        //     `decoder.raw.decode(&packet.data).expect("old HE-AAC")` produces the decoded block;
        //     `block.interleaved()` borrows its interleaved sample slice;
        //     `trim` converts a tick trim to `frames_from_ticks(...) as usize * block.channels()` samples;
        //     `front` is the front trim capped at the sample length,
        //     `end` is the sample length minus the back trim, never below `front`,
        //     and `samples[front..end].to_vec()` copies out the kept slice as an owned `Vec<f32>`.
        // Why:
        //     Trims arrive in packet ticks but apply to interleaved output samples,
        //     and the closure keeps the old decoder's trim handling identical to the retired player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.readToPlace(target, (decoder, packet) => {
        //   const block = decoder.raw.decode(packet.data);
        //   const samples = block.interleaved();
        //   const trim = (ticks) => Math.trunc(framesFromTicks(clock, rate, ticks) * block.channels());
        //   const front = Math.min(trim(packet.trimStart), samples.length);
        //   const end = Math.max(front, samples.length - trim(packet.trimEnd));
        //   return Array.from(samples.slice(front, end));
        // });
        // ```
        return self.read_to_place(target, |decoder, packet| {
            // Decode this packet with the old raw HE-AAC decoder.
            let block = decoder.raw.decode(&packet.data).expect("old HE-AAC");
            // Borrow the decoded block's interleaved samples.
            let samples = block.interleaved();
            // What:
            //     `let trim = |ticks: u64| { return frames_from_ticks(clock, rate, ticks as i64) as usize * block.channels(); };`
            //     defines a closure converting a packet tick trim to an interleaved sample count:
            //     `ticks as i64` widens the unsigned trim to the signed timestamp conversion,
            //     `as usize` makes the frame count indexable, and `* block.channels()` multiplies by channels per frame.
            // Why:
            //     Both packet trims are stored in ticks but cut whole output samples in an interleaved block.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const trim = (ticks: number) => Math.trunc(framesFromTicks(clock, rate, ticks)) * block.channels();
            // ```
            let trim = |ticks: u64| {
                return frames_from_ticks(clock, rate, ticks as i64) as usize * block.channels();
            };
            // What:
            //     `front = trim(packet.trim_start.get()).min(samples.len())`
            //     caps the front trim at the block's sample count;
            //     `end = samples.len().saturating_sub(trim(packet.trim_end.get())).max(front)`
            //     subtracts the back trim without underflow and keeps the end at or after the front.
            // Why:
            //     A malformed trim must never index outside the decoded block or produce a reversed slice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const front = Math.min(trim(packet.trimStart.get()), samples.length);
            // const end = Math.max(front, samples.length - trim(packet.trimEnd.get()));
            // ```
            let front = trim(packet.trim_start.get()).min(samples.len());
            let end = samples
                .len()
                .saturating_sub(trim(packet.trim_end.get()))
                .max(front);
            // What:
            //     `samples[front..end].to_vec()` borrows the kept range as a slice and copies it into a new `Vec<f32>`.
            // Why:
            //     The closure must return owned samples because the decoded block is dropped when the closure ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Array.from(samples.slice(front, end));
            // ```
            return samples[front..end].to_vec();
        });
    }
}

/// What:
///     `Jumps` is the timed workload for the HE-AAC seek comparison:
///     one shared player track opened once,
///     one old `Previous<HighEfficiency>` opened once,
///     and four absolute frame targets replayed on every turn.
///     `candidate: Box<Track<Cursor<&'static [u8]>>>` is the shared MP4 playback track,
///     `old` is the previous-player control,
///     and `targets: [i64; 4]` are the four frame positions to jump to.
///     Its sibling is the cold-open comparison in playback tests,
///     which includes opening cost.
/// Why:
///     Each jump excludes open cost and includes packet lookup,
///     reset,
///     hidden synthesis and first samples,
///     matching the seek work a listener waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Jumps = { candidate: Track; old: Previous<HighEfficiency>; targets: [number, number, number, number] };
/// ```
struct Jumps {
    /// What:
    ///     `candidate: Box<Track<Cursor<&'static [u8]>>>` owns the shared playback track over an in-memory MP4 source.
    ///     `Box` puts the track on the heap and `Cursor` reads the static fixture bytes.
    ///     Its sibling is the old control's Symphonia reader,
    ///     which reads the same bytes separately.
    /// Why:
    ///     The candidate arm must play and seek through the shared `Track` API the player uses.
    candidate: Box<Track<Cursor<&'static [u8]>>>,
    /// What:
    ///     `old: Previous<HighEfficiency>` owns the opened previous-player track with its old raw decoder.
    ///     `Previous` is the parent module's struct with the fields shared by all old-player controls.
    /// Why:
    ///     The control arm must jump with the old player's decoder and history lengths.
    old: Previous<HighEfficiency>,
    /// What:
    ///     `targets: [i64; 4]` is the fixed four-element array of signed frame positions jumped to in each turn.
    ///     Its sibling `Vec<i64>` would allow a varying count,
    ///     while these four targets are fixed per fixture.
    /// Why:
    ///     Each turn exercises the same four jumps in the same order on both arms,
    ///     including two boundary cases.
    targets: [i64; 4],
}

/// What:
///     The `impl Jumps` block holds the shared-player jump used in the candidate arm.
/// Why:
///     The candidate arm converts a frame target to seconds and calls the same `seek_seconds` and `next_chunk` a listener's seek uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Jumps.jump(target): seek the shared track and return the next chunk.
/// ```
impl Jumps {
    /// What:
    ///     `jump` converts `target` frames to seconds by dividing by `self.candidate.rate()`,
    ///     calls `seek_seconds(seconds)` and then `next_chunk()` to obtain the sound after the seek.
    ///     `target as f64` widens the signed frame index,
    ///     and `.expect(...)` fails the test on seek or decode errors.
    /// Why:
    ///     This is the shared player's real seek operation,
    ///     and the returned chunk is the first sound after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// jump(target: number): number[] {
    ///   const seconds = target / this.candidate.rate();
    ///   this.candidate.seekSeconds(seconds);
    ///   return this.candidate.nextChunk();
    /// }
    /// ```
    fn jump(
        &mut self,
        target: i64,
    ) -> Vec<f32> {
        // Convert the frame target to seconds at the shared track's output rate.
        let seconds = target as f64 / f64::from(self.candidate.rate());
        // Seek the shared player to that time, failing the test on error.
        self.candidate.seek_seconds(seconds).expect("MP4 seek");
        // Return the first decoded chunk after the seek.
        return self.candidate.next_chunk().expect("sound after MP4 seek");
    }
}

/// What:
///     The `impl TakeATurn for Jumps` block times one turn that runs all four jumps on one arm.
/// Why:
///     `compare_turns` rotates this batch between the candidate and the old control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Jumps implements TakeATurn.
/// ```
impl TakeATurn for Jumps {
    /// What:
    ///     `take_a_turn` starts `Instant::now()`,
    ///     loops over `self.targets`,
    ///     and for each target calls `black_box(self.jump(target))` when `arm == CANDIDATE`
    ///     or `black_box(self.old.he_at(target))` otherwise.
    ///     It returns `vec![start.elapsed()]` as the turn's duration.
    /// Why:
    ///     Every turn must do the same four jumps on one arm,
    ///     and `black_box` keeps the decoded samples from being optimized away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeATurn(arm: number): Duration[] {
    ///   const start = performance.now();
    ///   for (const target of this.targets) {
    ///     if (arm === CANDIDATE) blackBox(this.jump(target)); else blackBox(this.old.heAt(target));
    ///   }
    ///   return [performance.now() - start];
    /// }
    /// ```
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        // Record the monotonic start of this turn.
        let start = Instant::now();
        // What:
        //     `for target in self.targets` iterates the four fixed frame positions by value.
        //     `arm == CANDIDATE` selects the shared jump, otherwise the old `he_at` control runs.
        // Why:
        //     One turn times the whole target sequence for a single arm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const target of this.targets) { ... }
        // ```
        for target in self.targets {
            if arm == CANDIDATE {
                black_box(self.jump(target));
            } else {
                black_box(self.old.he_at(target));
            }
        }
        // Return the elapsed turn time.
        return vec![start.elapsed()];
    }
}

/// What:
///     `#[cfg(test)] #[path = "previous_seek_he_aac_tests.rs"] mod tests;`
///     declares the sidecar module holding the HE-AAC seek speed and sample test.
/// Why:
///     The test stays in its own file per the package rule and can still reach the private `Jumps` and `Previous`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./previous_seek_he_aac_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "previous_seek_he_aac_tests.rs"]
mod tests;
