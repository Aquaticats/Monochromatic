//! What:
//!     The pre-port playback path that the shared reader must match or beat.
//!     It opens the same in-memory bytes with the previous player's Symphonia fork,
//!     selects the audio track,
//!     and runs the old AAC,
//!     C Opus or Symphonia decoder.
//!     Include probing,
//!     track selection,
//!     synthesis and interleaving;
//!     exclude device and filesystem latency.
//! Why:
//!     The previous decoder is kept only as the control for D203,
//!     because the comparison needs the exact old cost and audible output on identical input.
//!     Every turn is interleaved with the shared player and two copies of this control by `compare_playback_cost`,
//!     so a slow moment of the computer hits both programs and does not decide the result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function decode(bytes: Uint8Array, first: boolean): number[];
//! ```

/// What:
///     `crate::previous_clock::frames_from_ticks` converts a Symphonia tick count through the track's
///     optional time base into frames at a sample rate.
/// Why:
///     HE-AAC and Opus packet start and end trims arrive in container ticks,
///     and the old player converted them to frames with this exact arithmetic before trimming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { framesFromTicks } from "./previous_clock.ts";
/// ```
use crate::previous_clock::frames_from_ticks;
/// What:
///     `std::io::Cursor` wraps a borrowed byte slice as an in-memory seekable reader.
///     Its sibling `Vec<u8>` would own the bytes,
///     while the fixture is already a static slice.
/// Why:
///     Both players read the fixture from memory so storage latency stays outside the timing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Cursor is a readable over a Uint8Array.
/// ```
use std::io::Cursor;
/// What:
///     `symphonia` is the pinned previous-player media library.
///     `AudioDecoderOptions` holds its decoder options;
///     `CODEC_ID_OPUS` is its Opus codec identifier,
///     and `CODEC_PROFILE_AAC_HE` and `CODEC_PROFILE_AAC_HE_V2` identify the two high-efficiency AAC profiles;
///     `TrackType::Audio` selects an audio track;
///     `Hint` carries an empty probe hint;
///     and `MediaSourceStream` wraps the in-memory source for probing.
///     Their siblings are the shared reader's `Track` and the C Opus bindings,
///     which the two comparison arms use for the new and old paths.
/// Why:
///     The control must open the fixture and dispatch codecs exactly as the retired player did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no Node equivalent; this control runs the Rust crate the previous player used.
/// ```
use symphonia::core::{
    codecs::audio::{
        AudioDecoderOptions,
        well_known::{
            CODEC_ID_OPUS,
            profiles::{
                CODEC_PROFILE_AAC_HE,
                CODEC_PROFILE_AAC_HE_V2,
            },
        },
    },
    formats::{
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
};
/// What:
///     `opus_audible_samples` is the shared truepeak-core helper that slices one decoded Opus packet
///     down to its audible interleaved samples,
///     dropping both encoder pre-skip and packet trims.
///     It returns the kept slice and how many frames were dropped from the front.
///     Its sibling is the previous player's own trimming loop,
///     which the helper was extracted from so both apps match.
/// Why:
///     The control must cut the same pre-skip and packet padding as the shared player before comparing samples and cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { opusAudibleSamples } from "../../../music-player/truepeak-core/src/pcm_conversion.ts";
/// ```
use truepeak_core::pcm_conversion::opus_audible_samples;

/// What:
///     `decode` produces one packet or the whole recording,
///     as requested by the timed turn.
///     `bytes` borrows the in-memory fixture,
///     and `first` switches between first audible output and complete playback.
///     It probes the container,
///     selects the first audio track,
///     then runs the HE-AAC,
///     C Opus or generic Symphonia decoder for that track.
/// Why:
///     Both the first audible frame and sustained throughput matter to a listener,
///     and the speed comparison times this function as one arm against the shared player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decode(bytes: Uint8Array, first: boolean): number[] {
///   const reader = probe(new Hint(), new MediaSourceStream(new Cursor(bytes)));
///   const track = reader.firstTrackKnownCodec(TrackType.Audio);
///   // decode packets with the old AAC, Opus or Symphonia path
/// }
/// ```
pub(super) fn decode(
    bytes: &[u8],
    first: bool,
) -> Vec<f32> {
    // What:
    //     `MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default())` wraps the borrowed
    //     fixture slice in a `Cursor`, puts the cursor on the heap with `Box::new`, and gives it to
    //     Symphonia's media source with default options from `Default::default()`.
    //     `Box<T>` is Rust's heap pointer; its siblings `Rc<T>` and `Arc<T>` share ownership with reference counting,
    //     while this stream needs one owner.
    // Why:
    //     The old player's probe and decoder expect a `MediaSourceStream` over the fixture bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const media = new MediaSourceStream(new Cursor(bytes));
    // ```
    let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    // What:
    //     `symphonia::default::get_probe().probe(&Hint::new(), media, Default::default(), Default::default())`
    //     runs the old format probe over the source; `&Hint::new()` borrows an empty hint,
    //     and `.expect("reference container")` stops the test if no format claims the bytes.
    //     `mut reader` lets the loop below call `next_packet` which advances the reader.
    // Why:
    //     Reading only compressed bytes would miss the probe, track-selection and container work a listener pays for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let reader = probe(new Hint(), media);
    // ```
    let mut reader = symphonia::default::get_probe()
        .probe(&Hint::new(), media, Default::default(), Default::default())
        .expect("reference container");
    // Select the first audio track from the probed container.
    let track = reader
        .first_track_known_codec(TrackType::Audio)
        .expect("reference audio");
    // Remember the selected track's identifier so packets of other tracks can be ignored.
    let id = track.id;
    // What:
    //     `track.codec_params.as_ref()` borrows the optional codec parameters without moving them,
    //     `.and_then(|params| return params.audio())` keeps only the audio variant through a closure,
    //     and `.expect("reference codec")` fails if the track has no audio parameters.
    // Why:
    //     The decoder branch below needs the audio codec identifier, profile, channel layout and extra data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const params = track.codecParams?.audio();
    // ```
    let params = track
        .codec_params
        .as_ref()
        .and_then(|params| return params.audio())
        .expect("reference codec");
    // Start with an empty output list for the whole-recording case.
    let mut output = Vec::new();
    // What:
    //     `matches!(params.profile, Some(CODEC_PROFILE_AAC_HE | CODEC_PROFILE_AAC_HE_V2))` tests whether
    //     the profile is either high-efficiency AAC variant.
    //     `matches!` is a boolean test macro over a pattern, and `A | B` inside `Some(...)` is an or-pattern.
    // Why:
    //     The retired player used the separate `aac_decoder` crate for both HE-AAC profiles,
    //     while ordinary AAC-LC went through Symphonia.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (params.profile === CODEC_PROFILE_AAC_HE || params.profile === CODEC_PROFILE_AAC_HE_V2)
    // ```
    if matches!(
        params.profile,
        Some(CODEC_PROFILE_AAC_HE | CODEC_PROFILE_AAC_HE_V2)
    ) {
        // What:
        //     `aac_decoder::AudioSpecificConfig::parse` reads the old crate's decoder configuration from
        //     `params.extra_data.as_deref().expect("HE-AAC configuration")`.
        //     `as_deref` borrows the optional owned bytes as an optional byte slice so parsing does not take ownership.
        //     The second `.expect("HE-AAC configuration")` stops the test if the bytes do not parse.
        // Why:
        //     The previous HE-AAC decoder needs the AudioSpecificConfig to know SBR parameters and channel layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const settings = AudioSpecificConfig.parse(params.extraData);
        // ```
        let settings = aac_decoder::AudioSpecificConfig::parse(
            params.extra_data.as_deref().expect("HE-AAC configuration"),
        )
        .expect("HE-AAC configuration");
        // Construct a fresh old HE-AAC decoder borrowing the parsed settings.
        let mut decoder = aac_decoder::Decoder::new(&settings);
        // Copy the track's optional time base for converting packet trim ticks to output frames.
        let clock = track.time_base;
        // What:
        //     `while let Some(packet) = reader.next_packet().expect("reference packet")` loops until
        //     the container returns no more packets; the `Option` is unwrapped by the loop pattern.
        // Why:
        //     HE-AAC synthesis needs consecutive packets, including priming packets, to produce the track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (const packet = reader.nextPacket())
        // ```
        while let Some(packet) = reader.next_packet().expect("reference packet") {
            // Skip packets from tracks other than the selected audio track.
            if packet.track_id != id {
                continue;
            }
            // Decode this packet with the old raw HE-AAC decoder; `&packet.data` borrows the compressed bytes.
            let raw = decoder.decode(&packet.data).expect("HE-AAC reference");
            // Borrow the decoded interleaved samples and read the presentation channel count and output rate.
            let data = raw.interleaved();
            let channels = raw.channels();
            // Read the old decoder's presentation sample rate for converting trim ticks to frames.
            let rate = raw.sample_rate();
            // What:
            //     `let trim = |ticks: u64| return frames_from_ticks(clock, rate, ticks as i64) as usize * channels;`
            //     defines a closure converting a packet tick trim to an interleaved sample count:
            //     `ticks as i64` widens the unsigned trim for the signed timestamp conversion,
            //     `as usize` makes the frame count indexable, and `* channels` turns frames into samples.
            // Why:
            //     HE-AAC packet trims are stored in container ticks,
            //     while the decoded block is interleaved output samples at the presentation rate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const trim = (ticks: number) => Math.trunc(framesFromTicks(clock, rate, ticks)) * channels;
            // ```
            let trim = |ticks: u64| {
                return frames_from_ticks(clock, rate, ticks as i64) as usize * channels;
            };
            // What:
            //     `trim(packet.trim_start.get()).min(data.len())` turns the leading trim count into
            //     an interleaved sample offset and clamps it to the decoded block length.
            // Why:
            //     A malformed or oversized trim must never index past the decoded samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = Math.min(trim(packet.trimStart), data.length);
            // ```
            let start = trim(packet.trim_start.get()).min(data.len());
            // What:
            //     `data.len().saturating_sub(trim(packet.trim_end.get())).max(start)` subtracts the trailing trim
            //     from the sample count without underflowing, then keeps the end at or after the start.
            // Why:
            //     Trailing padding is cut from the back while the front cut never produces a reversed slice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = Math.max(start, data.length - trim(packet.trimEnd));
            // ```
            let end = data
                .len()
                .saturating_sub(trim(packet.trim_end.get()))
                .max(start);
            // Copy the kept interleaved range into a new owned sample vector.
            let samples = data[start..end].to_vec();
            // For the first-sound phase, stop at the first non-empty trimmed packet.
            if first && !samples.is_empty() {
                return samples;
            }
            // Otherwise append this packet's audible samples to the whole-recording output.
            output.extend(samples);
        }
    // What:
    //     `else if params.codec == CODEC_ID_OPUS` selects the old C Opus path when the track's codec identifier is Opus.
    // Why:
    //     The previous player sent Opus packets to the C decoder and used the shared pre-skip trimming helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // } else if (params.codec === CODEC_ID_OPUS) {
    // ```
    } else if params.codec == CODEC_ID_OPUS {
        // What:
        //     `params.channels.as_ref().expect("channel layout").count()` follows the optional channel layout
        //     and counts its channels; `as_ref` borrows it without moving.
        // Why:
        //     The Opus decoder and the interleaved scratch buffer are sized by the mono or stereo channel count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = params.channels.count;
        // ```
        let width = params.channels.as_ref().expect("channel layout").count();
        // What:
        //     `match width` picks the C Opus channel layout for one or two channels and panics on another width.
        //     `opus::Channels::Mono` and `opus::Channels::Stereo` are the C binding's enum variants.
        // Why:
        //     The C decoder requires a layout at construction time, and all test Opus fixtures are mono or stereo.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const layout = width === 1 ? Channels.Mono : width === 2 ? Channels.Stereo : panic();
        // ```
        let layout = match width {
            1 => opus::Channels::Mono,
            2 => opus::Channels::Stereo,
            _ => panic!("unsupported Opus layout in test data"),
        };
        // Copy the track's optional time base for converting packet trim ticks to frames.
        let clock = track.time_base;
        // What:
        //     `track.delay.unwrap_or(0) as usize` reads the optional encoder pre-skip frames,
        //     falling back to zero when the container gives none, and widens it for sample arithmetic.
        //     `unwrap_or` keeps the inner value or substitutes its argument without panicking.
        // Why:
        //     The shared trimming helper consumes remaining pre-skip frames from the front of decoded packets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let skip = track.delay ?? 0;
        // ```
        let mut skip = track.delay.unwrap_or(0) as usize;
        // Use the shared Opus output rate (48 kHz) for both the C decoder and the frame conversion.
        let rate = monochromatic_audio_decode::opus::RATE;
        // Construct the C Opus decoder for this rate and layout; `.expect("C Opus")` fails if the library refuses it.
        let mut decoder = opus::Decoder::new(rate, layout).expect("C Opus");
        // What:
        //     `vec![0.0; rate as usize * 120 / 1000 * width]` creates the decoder's float scratch buffer,
        //     sized for 120 milliseconds of interleaved output at this rate and channel width.
        //     `vec![value; count]` is the repeat constructor, and `as usize` converts the rate for indexing.
        // Why:
        //     RFC 6716 section 3.2.5 limits an Opus packet to 120 ms, so this is the largest packet's output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let scratch = new Float32Array(rate * 120 / 1000 * width);
        // ```
        let mut scratch = vec![0.0; rate as usize * 120 / 1000 * width];
        // Loop over all container packets from the selected track.
        while let Some(packet) = reader.next_packet().expect("reference packet") {
            if packet.track_id != id {
                continue;
            }
            // What:
            //     `decoder.decode_float(&packet.data, &mut scratch, false)` decodes one Opus packet into
            //     the mutable scratch buffer and returns the frame count; the final `false` disables
            //     decoding of forward-error-correction data. `&mut scratch` lends the buffer mutably so it can be filled.
            // Why:
            //     The C decoder writes its PCM into one reused buffer, avoiding an allocation per packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frames = decoder.decodeFloat(packet.data, scratch, false);
            // ```
            let frames = decoder
                .decode_float(&packet.data, &mut scratch, false)
                .expect("reference PCM");
            // What:
            //     `let trim = |ticks: u64| return frames_from_ticks(clock, rate, ticks as i64) as usize;`
            //     defines a closure converting a packet tick trim to whole output frames:
            //     `ticks as i64` widens the unsigned count to the signed conversion input,
            //     and `as usize` makes the frame count usable for slicing.
            // Why:
            //     Opus packet trims are stored in container ticks but the shared helper cuts output frames.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const trim = (ticks: number) => Math.trunc(framesFromTicks(clock, rate, ticks));
            // ```
            let trim = |ticks: u64| return frames_from_ticks(clock, rate, ticks as i64) as usize;
            // What:
            //     `opus_audible_samples(&scratch, frames, width, &mut skip, trim(start), trim(end))`
            //     borrows the decoded scratch buffer and returns a borrowed slice of audible samples plus the
            //     number of front frames dropped; the second tuple element is ignored with `_`.
            //     `&mut skip` lets the helper reduce the remaining pre-skip across packets.
            // Why:
            //     The old player and both apps must agree on pre-skip and packet trimming before playback cost is compared.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [samples] = opusAudibleSamples(scratch, frames, width, skip, trim(packet.trimStart), trim(packet.trimEnd));
            // ```
            let (samples, _) = opus_audible_samples(
                &scratch,
                frames,
                width,
                &mut skip,
                trim(packet.trim_start.get()),
                trim(packet.trim_end.get()),
            );
            if !samples.is_empty() {
                // For first sound, copy out the first packet slice that contains audible samples.
                if first {
                    return samples.to_vec();
                }
                // For whole playback, copy this packet's audible slice and append it to the output.
                output.extend(samples.to_vec());
            }
        }
    // What:
    //     The final `else` handles every other previous-player codec through Symphonia's registry decoder,
    //     which converts the packet to PCM and trims it internally.
    // Why:
    //     FLAC, Vorbis, MP3, ALAC and ordinary AAC-LC fixtures use the old generic Symphonia decoder path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // } else {
    // ```
    } else {
        // Construct the old Symphonia audio decoder for the selected track's parameters.
        let mut decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("reference decoder");
        // Loop over all packets from the selected track.
        while let Some(packet) = reader.next_packet().expect("reference packet") {
            if packet.track_id != id {
                continue;
            }
            // Create an empty output list for this packet's interleaved samples.
            let mut chunk: Vec<f32> = Vec::new();
            // What:
            //     `decoder.decode(&packet).expect("reference PCM")` returns the decoded audio block,
            //     and `.copy_to_vec_interleaved(&mut chunk)` copies its samples into our vector in interleaved order.
            //     `&mut chunk` lends the empty vector mutably so the method can fill it.
            // Why:
            //     The generic decoder owns its sample buffer, and the comparison needs an ordinary `Vec<f32>` copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // decoder.decode(packet).copyToVecInterleaved(chunk);
            // ```
            decoder
                .decode(&packet)
                .expect("reference PCM")
                .copy_to_vec_interleaved(&mut chunk);
            if first && !chunk.is_empty() {
                return chunk;
            }
            // Append the whole packet's samples for the whole-recording case.
            output.extend(chunk);
        }
    }
    // Return the accumulated samples; for first-sound this is only reached if the track produced no sound.
    return output;
}

/// What:
///     `#[cfg(test)] #[path = "previous_player_tests.rs"] mod tests;`
///     declares the sidecar module holding the HE-AAC trim conversion test.
/// Why:
///     The package keeps tests in sidecars,
///     and this test can still call the private `decode` control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./previous_player_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "previous_player_tests.rs"]
mod tests;
