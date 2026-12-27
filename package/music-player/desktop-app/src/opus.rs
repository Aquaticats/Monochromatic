//! Opus decode path.
//!  symphonia 0.6 demuxes Ogg/Opus (parsing `OpusHead`,
//! reporting the pre-skip in `Track::delay`,
//!  and yielding raw Opus packets) but the symphonia meta-crate exposes no Opus decoder (the `symphonia-codec-opus`
//! crate exists but is not wired into the `all` feature set),
//!  so we feed those raw packets to libopus through the `opus` crate.
//!  Output is always 48 kHz.

/// What:
///      `use symphonia::core::errors::Error;` imports symphonia's error enum.
/// Why:
///       We match its `ResetRequired` variant (treated as end-of-track) and propagate any other error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SymphoniaError } from "symphonia/errors";
/// ```
use symphonia::core::errors::Error;

/// What:
///      `use truepeak_core::pcm_conversion::opus_audible_samples;` imports the shared pre-skip
///      and interleaved slice step both apps call after libopus decodes a packet.
/// Why:
///       Keeping this conversion in hashed shared code makes both apps measure alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { opusAudibleSamples } from "truepeak-core";
/// ```
use truepeak_core::pcm_conversion::opus_audible_samples;

/// What:
///      `use symphonia::core::formats::{FormatReader, Track};`.
///  `FormatReader` = the demuxer trait;
///  `Track` = one track's id,
///  codec params,
///  and timing (channels,
///           pre-skip `delay`,
///  `num_frames`).
///  The seeking enums (`SeekMode`/`SeekTo`) are
///           not imported here because the actual seek happens inside `seek_format` in `decode.rs`;
///  this module holds the demuxer and delegates.
/// Why:
///       `OpusSource` stores a `Box<dyn FormatReader>` and reads channels/delay/
///           frame-count from the owned `Track` `new` receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormatReader, Track } from "symphonia/formats";
/// ```
use symphonia::core::formats::{
    FormatReader,
    Track,
};
/// Import the packet type for the Matroska seek hand-off.
use symphonia::core::packet::Packet;
/// Import the time base type for packet timestamps.
use symphonia::core::units::TimeBase;

/// What:
///      `use crate::decode::{AudioSpec, Source, seek_format};` imports our spec record,
///  the `Source` interface,
///  and the shared seek helper from the sibling `decode.rs` module.
/// Why:
///       `OpusSource` returns an `AudioSpec`,
///  implements `Source`,
///  and delegates its `seek` to `seek_format` so the start-frame math lives in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioSpec, Source, seekFormat } from "./decode";
/// ```
use crate::decode::{
    AudioSpec,
    Source,
    container_duration_secs,
    format_mut_of,
    format_of,
    frames_from_ticks,
    place_of,
    reopen_after_the_end,
    seek_format,
};

/// What:
///      `use crate::error::PlayerError;` imports our app-wide error type.
/// Why:
///       Every fallible method here returns `PlayerError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "@/error";
/// ```
use crate::error::PlayerError;

/// What:
///     Import the step that cuts decoded sound at the place a seek asked for,
///     from the crate both apps share.
/// Why:
///     Both apps must cut alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dropBeforeThePlace } from "truepeak-core/seek-to-the-place";
/// ```
use truepeak_core::seek_to_the_place::{
    LastSound,
    drop_before_the_place,
};

/// What:
///      `const OPUS_RATE: u32 = 48_000;`.
///  A named compile-time constant:
///  the fixed output sample rate libopus always decodes to.
///  `u32` matches `AudioSpec.rate`
///           and the opus API;
///  the `_` in `48_000` is a digit separator (purely cosmetic).
/// Why:
///       Opus is defined to output 48 kHz;
///  naming it avoids a magic number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPUS_RATE = 48_000;
/// ```
const OPUS_RATE: u32 = 48_000;

/// What:
///      `const MAX_FRAMES_PER_CHANNEL: usize = 5760;`.
///  The largest number of samples per channel a single Opus packet can decode to (a 120 ms frame at 48 kHz =
///           0.120 * 48000 = 5760).
///  `usize` because it sizes a buffer (memory length),
///           which is what `usize` is for.
/// Why:
///       We pre-allocate a scratch buffer big enough for any packet so `decode_float` never overflows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_FRAMES_PER_CHANNEL = 5760;
/// ```
const MAX_FRAMES_PER_CHANNEL: usize = 5760;

/// What:
///      `const STEREO: usize = 2;`.
///  Named constant for the stereo channel count,
///  used to branch mono vs stereo.
///  `usize` to compare against the `usize` channel count without a cast.
/// Why:
///       Avoid a bare `2` literal when classifying the layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEREO = 2;
/// ```
const STEREO: usize = 2;

/// What:
///      `const MONO: usize = 1;`.
///  Named constant for the mono channel count.
/// Why:
///       Avoid a bare `1` literal when classifying the layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MONO = 1;
/// ```
const MONO: usize = 1;

/// What:
///      `pub struct OpusSource { ... }`.
///  The live Opus decode state.
/// Why:
///       Bundles the demuxer,
///  libopus decoder,
///  and reusable scratch so the `Source` methods can advance them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpusSource implements Source { format; decoder; trackId; channels; spec; scratch; preSkip; }
/// ```
pub struct OpusSource {
    /// What:
    ///      `format: Box<dyn FormatReader>`.
    ///  Owning,
    ///  heap,
    ///  type-erased Ogg demuxer
    ///           (single owner;
    ///  not the shared `Rc`/`Arc`).
    /// Why:
    ///       Source of raw Opus packets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// format: FormatReader;
    /// ```
    format: Option<Box<dyn FormatReader>>,
    /// What:
    ///      `decoder: opus::Decoder`.
    ///  The libopus decoder VALUE (owned by this struct,
    ///           not boxed:
    ///  it is a concrete type,
    ///  not a trait object).
    /// Why:
    ///       Decodes each Opus packet to f32 PCM.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decoder: OpusDecoder;
    /// ```
    decoder: opus::Decoder,
    /// What:
    ///      `track_id: u32`.
    ///  Id of the Opus track (matches `u32` symphonia ids).
    /// Why:
    ///       Skip packets from other tracks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// trackId: number;
    /// ```
    track_id: u32,
    /// What:
    ///      `channels: usize`.
    ///  Channel count kept as `usize` (1 or 2) for buffer math
    ///           (frames * channels) without casts.
    /// Why:
    ///       Slice the decoded output and size the scratch buffer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    channels: usize,
    /// What:
    ///      `spec: AudioSpec`.
    ///  Cached rate(=48000)/channels/duration.
    /// Why:
    ///       `spec()` returns it directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec: AudioSpec;
    /// ```
    spec: AudioSpec,
    /// What:
    ///      `scratch: Vec<f32>`.
    ///  A reusable owned f32 buffer libopus writes into each call (sized `MAX_FRAMES_PER_CHANNEL * channels`).
    /// Why:
    ///       Avoid allocating a fresh buffer per packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scratch: Float32Array;
    /// ```
    scratch: Vec<f32>,
    /// What:
    ///      `pre_skip: usize`.
    ///  Remaining encoder-delay frames-per-channel to discard at the very start (Opus prepends silence/priming).
    /// Why:
    ///       Dropping them avoids a click and aligns playback to t=0.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preSkip: number;
    /// ```
    pre_skip: usize,
    /// What:
    ///     `origin: Option<i64>` is the frame number of the first sound:
    ///     the first packet's number plus the pre-skip.
    ///     `i64` because packet numbers are signed.
    /// Why:
    ///     Second 0 of a seek is there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// origin?: number;
    /// ```
    origin: Option<i64>,
    /// The track's time base,
    /// for packet timestamps.
    time_base: Option<TimeBase>,
    /// A packet read while stepping to a Matroska place,
    /// for the decoder to take first.
    pending_packet: Option<Packet>,
    /// What:
    ///     `place: Option<i64>` is the frame still to be reached after a seek.
    /// Why:
    ///     Sound before it is dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// place?: number;
    /// ```
    place: Option<i64>,
    /// What:
    ///     `pending: Option<Vec<f32>>` is the chunk `new` decoded to see that the track has sound.
    /// Why:
    ///     The first `next_chunk` hands it out,
    ///     so nothing is lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pending?: number[];
    /// ```
    pending: Option<Vec<f32>>,
    /// Whether the reader has answered that there are no more packets.
    ended: bool,
    /// What:
    ///     `last: LastSound` is the sound handed out last.
    /// Why:
    ///     A seek into it or just past it needs no move of the reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// last: LastSound;
    /// ```
    last: LastSound,
}

/// What:
///      `impl OpusSource { ... }`.
///  Inherent methods (the constructor).
/// Why:
///       Holds `new`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpusSource { static create(...) { ... } }
/// ```
impl OpusSource {
    /// What:
    ///     `fn decode_next_raw(&mut self) -> Result<Vec<f32>, PlayerError>` decodes packets until one gives sound.
    ///     An empty list is the end of the track.
    /// Why:
    ///     Both `new` and `next_chunk` use it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeNextRaw(): number[]
    /// ```
    fn decode_next_raw(&mut self) -> Result<Vec<f32>, PlayerError> {
        // What:     `loop { ... }`. Repeat because some packets are other tracks or get
        //           fully consumed by pre-skip and yield nothing.
        // Why:      Keep going until we have audible samples or hit EOF.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What:     `let packet = match self.format.next_packet() { ... };`. In 0.6
            //           `next_packet` returns `Result<Option<Packet>>`: `Ok(Some(p))` is a
            //           packet, `Ok(None)` is clean end-of-stream (0.5 signalled EOF via an
            //           `UnexpectedEof` IoError).
            // Why:      Get a raw Opus packet, handling end-of-stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const p = format.nextPacket(); // null at EOF
            // ```
            let packet = match self.pending_packet.take() {
                Some(packet) => packet,
                None => {
                    let Some(format) = self.format.as_mut() else {
                        return Err(PlayerError::Unsupported(
                            "opus: the file is not open".to_string(),
                        ));
                    };
                    match format.next_packet() {
                        // What:     `Ok(Some(p)) => p`. A packet was produced; unwrap it.
                        // Why:      We have something to decode.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // packet = p;
                        // ```
                        Ok(Some(p)) => p,
                        // What:     `Ok(None) => return Ok(Vec::new())`. End of stream -> empty Vec
                        //           (our signal).
                        // Why:      End of file -> stop cleanly.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // return [];
                        // ```
                        Ok(None) => {
                            self.ended = true;
                            return Ok(Vec::new());
                        }
                        // What:     `Err(Error::ResetRequired) => return Ok(Vec::new())`. Treat
                        //           reset-required as end-of-track.
                        // Why:      Simple player: end instead of resetting.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (e.kind === "ResetRequired") return [];
                        // ```
                        Err(Error::ResetRequired) => return Ok(Vec::new()),
                        // What:     `Err(e) => return Err(e.into())`. Other errors: `.into()`
                        //           converts via the `From` impl to `PlayerError` and propagates.
                        // Why:      Surface genuine demux failures.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // throw toPlayerError(e);
                        // ```
                        Err(e) => return Err(e.into()),
                    }
                }
            };

            // What:     `if packet.track_id != self.track_id { continue; }`. Skip packets
            //           that are not our Opus track. In 0.6 `track_id` is a public FIELD
            //           (the 0.5 `track_id()` getter was removed).
            // Why:      A container can interleave multiple tracks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (packet.trackId !== this.trackId) continue;
            // ```
            if packet.track_id != self.track_id {
                continue;
            }

            // What:     `get_or_insert` stores the value only when there is none yet. `packet.pts.get()` is the packet's frame number,
            //           and `i64::try_from(...).unwrap_or(0)` converts the pre-skip to the same signed type.
            // Why:      The first packet of the track, plus the pre-skip, marks second 0.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.origin ??= packet.pts + this.preSkip;
            // ```
            let pts_frames = frames_from_ticks(self.time_base, OPUS_RATE, packet.pts.get());
            self.origin.get_or_insert(
                pts_frames.saturating_add(i64::try_from(self.pre_skip).unwrap_or(0)),
            );

            // What:     `let frames = self.decoder.decode_float(&packet.data, &mut self.scratch, false)?;`.
            //           `packet.data` is the raw Opus bytes (`Box<[u8]>`; 0.6 made it a
            //           public field, replacing the 0.5 `packet.buf()` getter); `&packet.data`
            //           deref-coerces to the `&[u8]` libopus wants. `&mut self.scratch` lends
            //           the output buffer mutably; `false` = "this is not
            //           forward-error-correction recovery". Returns frames PER CHANNEL
            //           (`usize`). `?` converts an `opus::Error` to `PlayerError`.
            // Why:      Decode one packet into the scratch buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frames = decoder.decodeFloat(packet.data, scratch, false);
            // ```
            let frames = self
                .decoder
                .decode_float(&packet.data, &mut self.scratch, false)?;

            // What:     `let samples = opus_audible_samples(&self.scratch, frames, self.channels,
            //           &mut self.pre_skip);`. Call the shared step that computes the interleaved
            //           range, drops remaining pre-skip frames, updates the counter, and returns
            //           the audible slice; `&self.scratch` lends the buffer read-only and
            //           `&mut self.pre_skip` lends the counter mutably. Tail binding -> samples.
            // Why:      Pre-skip and slice arithmetic affect the measured peak, so they live in
            //           hashed truepeak-core code shared by both apps.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const samples = opusAudibleSamples(scratch, frames, channels, preSkip);
            // ```
            let samples =
                opus_audible_samples(&self.scratch, frames, self.channels, &mut self.pre_skip);

            // What:     `if samples.is_empty() { continue; }`. If this packet was entirely
            //           pre-skip (or empty), get the next one.
            // Why:      Never return an empty Vec except at true EOF (which would be misread
            //           as end-of-stream).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (samples.length === 0) continue;
            // ```
            if samples.is_empty() {
                continue;
            }

            // What:     `samples.len() / self.channels` is the number of frames kept, so `frames` less that is how many the pre-skip took.
            //           `i64::try_from(...)` converts the count to the type of frame numbers.
            // Why:      This is the frame number of the first sample kept.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const startsAt = packet.pts + (frames - samples.length / channels);
            // ```
            let skipped = frames.saturating_sub(samples.len() / self.channels);
            let starts_at = frames_from_ticks(self.time_base, OPUS_RATE, packet.pts.get())
                .saturating_add(i64::try_from(skipped).unwrap_or(0));
            // What:     `.to_vec()` copies the borrowed samples into an owned list, and `drop_before_the_place` cuts off
            //           the frames before the place a seek asked for (`&mut self.place` lends the place).
            // Why:      The first sound after a seek is then the sound at the place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kept = dropBeforeThePlace(this, startsAt, Array.from(samples), channels);
            // ```
            // Where the kept samples will begin: the place still to be reached, or the packet's first kept frame.
            let asked = self.place.unwrap_or(starts_at);
            let kept =
                drop_before_the_place(&mut self.place, starts_at, samples.to_vec(), self.channels);
            if kept.is_empty() {
                continue;
            }
            // The next seek may land in this sound.
            self.last
                .remember(starts_at.max(asked), &kept, self.channels);

            // What:     `return Ok(kept);` hands the owned samples back as success.
            // Why:      The caller keeps them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return kept;
            // ```
            return Ok(kept);
        }
    }

    /// What:
    ///      `pub fn new(format: Box<dyn FormatReader>, track: Track, track_id: u32) -> Result<Self, PlayerError>`.
    ///           Takes ownership of the demuxer and the owned `Track`;
    ///  builds a libopus decoder.
    ///  `Self` is `OpusSource`.
    /// Why:
    ///       Set up Opus decoding for this track,
    ///  rejecting >2 channels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(format, track, trackId): OpusSource { ... }
    /// ```
    pub fn new(
        format: Box<dyn FormatReader>,
        track: Track,
        track_id: u32,
    ) -> Result<Self, PlayerError> {
        // What:     `audio_params_or_unsupported(&track, ...)` gives the audio variant of the track's optional
        //           `CodecParameters`, or the unsupported error with the message it was given. `?` unwraps the
        //           parameters or returns the error.
        // Why:      The channel layout lives on the audio params.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const audio = track.codecParams?.audio();
        // if (!audio) throw new PlayerError.Unsupported("opus: no audio codec parameters");
        // ```
        let audio_params =
            crate::decode::audio_params_or_unsupported(&track, "opus: no audio codec parameters")?;

        // What:     `let channels = match &audio_params.channels { ... };`. Pattern-match
        //           the borrowed `&Option<Channels>` to a numeric count, erroring if
        //           absent. Matching on `&...` keeps `c` a `&Channels`.
        // Why:      We must know the layout to configure libopus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = audio.channels?.count();
        // if (channels == null) throw new PlayerError.Unsupported("opus: unknown channels");
        // ```
        let channels = match &audio_params.channels {
            // What:     `Some(c) => c.count()`. Present: `.count()` -> `usize`.
            // Why:      Real channel count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // channels = c.count();
            // ```
            Some(c) => c.count(),
            // What:     `None => return Err(PlayerError::Unsupported(...))`. Missing layout:
            //           `.to_string()` makes an owned message; return early.
            // Why:      Cannot decode without knowing channels.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new PlayerError.Unsupported("opus: unknown channel layout");
            // ```
            None => {
                return Err(PlayerError::Unsupported(
                    "opus: unknown channel layout".to_string(),
                ));
            }
        };

        // What:     `let opus_channels = match channels { ... };`. Map the numeric count to
        //           libopus's `Channels` enum, rejecting anything else.
        // Why:      libopus's API takes the enum, not a number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opusChannels = channels === 1 ? Channels.Mono
        //   : channels === 2 ? Channels.Stereo
        //   : (() => { throw new PlayerError.Unsupported(`opus: ${channels} channels`); })();
        // ```
        let opus_channels = match channels {
            // What:     `MONO => opus::Channels::Mono`. The `Channels::Mono` enum variant
            //           (a unit constructor, value 1).
            // Why:      One channel.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 1: return Channels.Mono;
            // ```
            MONO => opus::Channels::Mono,
            // What:     `STEREO => opus::Channels::Stereo`. The stereo variant (2).
            // Why:      Two channels.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 2: return Channels.Stereo;
            // ```
            STEREO => opus::Channels::Stereo,
            // What:     `other => return Err(PlayerError::Unsupported(format!(...)))`. Bind
            //           the unmatched count to `other`; `format!` builds an owned `String`
            //           with it interpolated (`{other}`); return early.
            // Why:      We only support mono/stereo (no surround) in this toy player.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new PlayerError.Unsupported(`opus: ${other} channels (only mono/stereo)`);
            // ```
            other => {
                return Err(PlayerError::Unsupported(format!(
                    "opus: {other} channels (only mono/stereo supported)"
                )));
            }
        };

        // What:     `let decoder = opus::Decoder::new(OPUS_RATE, opus_channels)?;`.
        //           Constructs the libopus decoder at 48 kHz for the layout. `?` converts
        //           an `opus::Error` to `PlayerError` and returns on fail.
        // Why:      The decoder we feed packets to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoder = new OpusDecoder(OPUS_RATE, opusChannels);
        // ```
        let decoder = opus::Decoder::new(OPUS_RATE, opus_channels)?;

        // What:     `let pre_skip = track.delay.unwrap_or(0) as usize;`. In 0.6 the pre-skip
        //           lives on `Track::delay` (`Option<u32>`; the Ogg mapper read it from
        //           `OpusHead`), not on the codec params as in 0.5. `.unwrap_or(0)` defaults
        //           to 0; `as usize` widens to the buffer-math type.
        // Why:      Number of priming frames-per-channel to discard at the start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const preSkip = track.delay ?? 0;
        // ```
        let pre_skip = track.delay.unwrap_or(0) as usize;

        // What:     `let duration_secs = match track.num_frames { ... };`. Compute seconds
        //           from the total frame count (0.6 `Track::num_frames`; always at 48 kHz
        //           for Opus).
        // Why:      The seek bar needs the track length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const durationSecs = track.numFrames != null ? track.numFrames / 48000 : 0;
        // ```
        let container_duration = container_duration_secs(format.as_ref());
        let duration_secs = match track.num_frames {
            // What:     `Some(n) => n as f64 / OPUS_RATE as f64`. Cast both to f64 before
            //           dividing (integer division would truncate).
            // Why:      seconds = frames / 48000.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return n / 48000;
            // ```
            Some(n) => n as f64 / OPUS_RATE as f64,
            // What:     `None => container_duration.unwrap_or(0.0)`. Container media duration
            //           answers for Matroska and WebM tracks with no frame count.
            // Why:      Without it a long film has an unknown length.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return containerDuration ?? 0;
            // ```
            None => container_duration.unwrap_or(0.0),
        };

        // What:     `let spec = AudioSpec { rate: OPUS_RATE, channels: channels as u16, duration_secs };`.
        //           Build the public spec; `channels as u16` narrows the `usize` count to
        //           the `u16` field; `duration_secs` is field shorthand.
        // Why:      Report 48 kHz + layout + length to callers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spec = { rate: OPUS_RATE, channels, durationSecs };
        // ```
        let spec = AudioSpec {
            rate: OPUS_RATE,
            channels: channels as u16,
            duration_secs,
        };

        // What:     `let scratch = vec![0.0f32; MAX_FRAMES_PER_CHANNEL * channels];`. The
        //           `vec![value; count]` macro builds a `Vec<f32>` of `count` copies of
        //           `0.0f32` (the `f32` suffix fixes the float type).
        // Why:      A buffer guaranteed large enough for one decoded Opus packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scratch = new Float32Array(MAX_FRAMES_PER_CHANNEL * channels);
        // ```
        let scratch = vec![0.0f32; MAX_FRAMES_PER_CHANNEL * channels];

        // What:     `let mut source = OpusSource { ... };` builds the record first (each name is a field and a local),
        //           and `mut` lets the next lines change it. `None` is "no value yet".
        // Why:      One packet is decoded before the source is handed out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = new OpusSource(format, decoder, trackId, channels, spec, scratch, preSkip);
        // ```
        let time_base = track.time_base;
        let mut source = OpusSource {
            format: Some(format),
            decoder,
            track_id,
            channels,
            spec,
            scratch,
            pre_skip,
            time_base,
            pending_packet: None,
            origin: None,
            ended: false,
            place: None,
            pending: None,
            last: LastSound::default(),
        };
        // What:     `source.decode_next_raw()?` decodes until a packet gives sound; `?` hands an error on.
        //           An empty answer is the end of the track, and `Err(...)` is the failure answer.
        // Why:      A track of which no packet gives sound is one that cannot be played, told when it is opened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = source.decodeNextRaw();
        // if (first.length === 0) throw new PlayerError("no sound");
        // ```
        let first = source.decode_next_raw()?;
        if first.is_empty() {
            return Err(PlayerError::Unsupported(
                "no packet of the track could be decoded".to_string(),
            ));
        }
        // What:     `Some(first)` stores the chunk as present.
        // Why:      Kept for the first `next_chunk`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // source.pending = first;
        // ```
        source.pending = Some(first);
        // What:     `Ok(source)` is success carrying the source, and the function's return value.
        // Why:      Hand back the ready source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return source;
        // ```
        return Ok(source);
    }
}

/// What:
///      `impl Source for OpusSource { ... }`.
///  Implements the shared interface.
/// Why:
///       So `open()` can return it as `Box<dyn Source>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // OpusSource implements the Source interface: spec(), next_chunk(), seek()
/// ```
impl Source for OpusSource {
    /// What:
    ///      `fn spec(&self) -> AudioSpec { self.spec }`.
    ///  Returns a copy of the cached spec (`AudioSpec` is `Copy`).
    /// Why:
    ///       Report the stream shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec(): AudioSpec { return this.spec; }
    /// ```
    fn spec(&self) -> AudioSpec {
        // What:     `self.spec` tail expression -> returned BY VALUE (copy, since
        //           `AudioSpec` derives `Copy`).
        // Why:      Hand back the spec.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.spec;
        // ```
        return self.spec;
    }

    /// What:
    ///      `fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>`.
    ///  Pulls the next Opus packet and decodes it to interleaved f32.
    ///  `&mut self` because decoding advances the demuxer and decoder.
    /// Why:
    ///       Produce the next PCM block (or EOF).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): number[] { ... }
    /// ```
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
        // What:     `if let Some(chunk) = self.pending.take()` takes the stored chunk out, when there is one.
        // Why:      The chunk `new` decoded is handed out first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pending) return takePending();
        // ```
        if let Some(chunk) = self.pending.take() {
            return Ok(chunk);
        }
        // What:     The last expression is the return value.
        // Why:      Everything after the first chunk is decoded on demand.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.decodeNextRaw();
        // ```
        return self.decode_next_raw();
    }

    /// What:
    ///      `fn seek(&mut self, secs: f64) -> Result<(), PlayerError>`.
    ///  Jump the demuxer to a time and clear decoder state.
    /// Why:
    ///       Implement seeking for Opus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(secs: number): void { ... }
    /// ```
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError> {
        // What:     `place_of(...)?` is the frame number of the place. `self.format.as_ref()` lends the demuxer read-only.
        //           `if let Some(tail) = ...` runs only when the last sound reaches the place;
        //           `.then_some(x)` is `Some(x)` when the condition holds and `None` otherwise.
        // Why:      Then the reader and the decoder stay as they are, and the sound goes on exactly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tail = this.last.from(place, rate);
        // if (tail) { this.place = tail.length ? undefined : place; this.pending = tail.length ? tail : undefined; return; }
        // ```
        let is_matroska = format_of(&self.format)?.format_info().short_name == "matroska";
        if self.ended || is_matroska {
            reopen_after_the_end(&mut self.format)?;
            self.ended = false;
        }
        let (place, rate) = place_of(format_of(&self.format)?, self.track_id, secs, self.origin)?;
        if let Some(tail) = self.last.from(place, rate) {
            self.place = tail.is_empty().then_some(place);
            self.pending = (!tail.is_empty()).then_some(tail);
            return Ok(());
        }
        self.last.forget();
        // What:     `seek_format(self.format.as_mut(), ...)` lends the demuxer to the shared helper, and `?` hands an error on.
        // Why:      The demuxer lands a little before the place, and the frames in between are dropped while decoding.
        // That is also the 80 ms of sound Opus needs before its output is right.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // seekFormat(this.format, this.trackId, place);
        // ```
        self.pending_packet = seek_format(format_mut_of(&mut self.format)?, self.track_id, place)?;
        self.place = Some(place);
        // The chunk decoded by `new` belongs to the start of the track.
        self.pending = None;

        // What:     `self.decoder.reset_state()?;`. Clears libopus's internal state so
        //           post-seek output has no leftover from before. Returns `Result<()>`; `?`
        //           converts/propagates an `opus::Error`.
        // Why:      Avoid stale samples / artifacts after a seek.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.decoder.resetState();
        // ```
        self.decoder.reset_state()?;

        // What:     `self.pre_skip = 0;`. After seeking we are mid-stream, so there is no
        //           encoder priming left to discard.
        // Why:      Pre-skip only applies at the very start of the stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.preSkip = 0;
        // ```
        self.pre_skip = 0;

        // What:     `Ok(())`. Success with the unit value. Tail -> return.
        // Why:      Seek done.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}
