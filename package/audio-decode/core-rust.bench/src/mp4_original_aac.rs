//! What:
//!     Checks every presented AAC sample against the unmodified upstream decoder.
//!     This control is independent of the old player's codec implementation.
//! Why:
//!     The previous player is kept as the speed and audible control,
//!     but it used different floating-point algorithms.
//!     Its bounded numerical comparison alone would miss a small optimization bug,
//!     so this bit-for-bit check guards the shared AAC presentation while the turn-taking speed test compares both players.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function check(bytes: Uint8Array, actual: number[]): number;
//! ```

/// What:
///     `monochromatic_audio_decode::mp4` is the shared library's MP4 reader module.
///     `Codec` is the enum of codec identifiers the container description reports,
///     and `Reader` opens the MP4 bytes,
///     lists packets and exposes the presentation clock.
///     Their siblings are the shared playback `Opened` route and the previous player's Symphonia reader;
///     this control uses the packet-level `Reader` so it can compare one raw access unit at a time.
/// Why:
///     The same packet numbers and presentation trims must map the upstream decoder's samples onto the shared output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Codec, Reader } from "../../../audio-decode/core-rust/src/mp4.ts";
/// ```
use monochromatic_audio_decode::mp4::{
    Codec,
    Reader,
};
/// What:
///     `std::io::Cursor` wraps the borrowed fixture bytes as an in-memory seekable reader.
///     Its sibling `Vec<u8>` would own a copy,
///     while the fixture is already a static byte slice.
/// Why:
///     The MP4 reader accepts any `Read + Seek` source,
///     and the benchmark keeps storage latency outside the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Cursor is a readable over a Uint8Array.
/// ```
use std::io::Cursor;

/// What:
///     `check` compares `actual` sample-for-sample with the unmodified `rusty_aac` upstream decoder output
///     for the AAC packets of the MP4 fixture in `bytes`.
///     It returns the numeric tolerance allowed between that output and the previous player's output for the codec.
///     `bytes` borrows the compressed fixture and `actual` borrows the shared player's interleaved floats.
/// Why:
///     A listener must hear the same AAC samples before their timing matters;
///     this independent decoder keeps an optimization in shared windows or lookups from slipping past a loose bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function check(bytes: Uint8Array, actual: number[]): number {
///   const reader = Reader.tryOpen(new Cursor(bytes), bytes.length);
///   const limit = toleranceFor(reader.description().codec); // non-AAC codecs return at once
///   const original = rustyAac.decode.Decoder.withStreamConfig(parseConfig(info.config));
///   let seen = 0;
///   for (const packet of reader.packets()) {
///     const decoded = original.decode(packet.bytes);
///     const timing = reader.clock().packet(packet.number, decoded.frames);
///     const expected = decoded.samples.slice(timing.trimStart * width, (frames - timing.trimEnd) * width);
///     assertBitsEqual(actual.slice(seen, seen + expected.length), expected);
///     seen += expected.length;
///   }
///   assert(seen === actual.length);
///   return limit;
/// }
/// ```
pub(super) fn check(
    bytes: &[u8],
    actual: &[f32],
) -> f32 {
    // What:
    //     `Reader::try_open(Cursor::new(bytes), bytes.len())` opens the complete in-memory MP4 file;
    //     the second argument tells the reader the source's full length so it can skip to boxes below without probing the end.
    //     It returns a `Result` whose error carries the unconsumed source and the reason;
    //     `.unwrap_or_else(|(_, e)| panic!("reference MP4 reader: {e}"))` destructures that error tuple
    //     with the `(_, e)` closure pattern, ignores the returned source with `_`, and stops the test with the reason.
    // Why:
    //     Every fixture must open through the same MP4 description the shared player uses before its packets are checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = Reader.tryOpen(new Cursor(bytes), bytes.length);
    // ```
    let mut reader = Reader::try_open(Cursor::new(bytes), bytes.len())
        .unwrap_or_else(|(_, e)| panic!("reference MP4 reader: {e}"));
    // Read the container description, including the codec identifier and decoder configuration bytes.
    let info = reader.description();
    // What:
    //     `match info.codec` selects the codec-specific tolerance and returns it as `old_limit`;
    //     non-AAC arms return immediately from `check` with their allowed bound against the previous player.
    //     `1.0 / 32_768.0` is one signed 16-bit sample step; `0.0` demands exact equality.
    // Why:
    //     Non-AAC fixtures have no upstream AAC packet decoder,
    //     while the two AAC codecs continue into the bit-exact upstream comparison below and return their old-player bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldLimit = (() => {
    //   switch (info.codec) {
    //     case Codec.Opus: return 1 / 32768;
    //     case Codec.Alac: case Codec.Pcm: case Codec.Flac: return 0;
    //     case Codec.MpegAudio: return 1 / 32768;
    //     case Codec.Aac: return 2 * Number.EPSILON;
    //     case Codec.HeAac: return 0.000035;
    //   }
    // })();
    // ```
    let old_limit = match info.codec {
        // C Opus and the shared Opus decoder differ by at most one signed 16-bit step on these fixtures.
        Codec::Opus => return 1.0 / 32_768.0,
        // Lossless ALAC, PCM and FLAC must reproduce the previous player's samples exactly.
        Codec::Alac | Codec::Pcm(_) | Codec::Flac(_) => return 0.0,
        // MPEG audio and the previous float path differ by at most one signed 16-bit step.
        Codec::MpegAudio => return 1.0 / 32_768.0,
        // The two AAC-LC decoders differ by rounding at the final transform.
        // Each reached at most one f32 epsilon against FFmpeg on these tracks.
        Codec::Aac => 2.0 * f32::EPSILON,
        // The previous player's largest observed HE-AAC v2 difference
        // was 0.000034642 against FFmpeg. Include the new decoder's
        // 0.000000105 on that file, rounded up to the next millionth.
        Codec::HeAac => 0.000035,
    };
    // What:
    //     `rusty_aac::config::parse(&info.config)` parses the unmodified upstream crate's decoder configuration
    //     from the borrowed MP4 codec bytes, and `.expect("reference AAC configuration")` stops on malformed bytes.
    // Why:
    //     The upstream decoder needs the same AudioSpecificConfig the shared player parsed from the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = rustyAac.config.parse(info.config);
    // ```
    let config = rusty_aac::config::parse(&info.config).expect("reference AAC configuration");
    // What:
    //     `rusty_aac::decode::Decoder::with_stream_config(config)` builds the unmodified upstream AAC decoder,
    //     taking ownership of `config`; `.expect("reference AAC decoder")` stops if the configuration is refused.
    // Why:
    //     This decoder is independent of both the old player and the optimized shared decoder,
    //     so it catches small differences in shared windows, signed lookups or history allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let original = rustyAac.decode.Decoder.withStreamConfig(config);
    // ```
    let mut original =
        rusty_aac::decode::Decoder::with_stream_config(config).expect("reference AAC decoder");
    // Count how many interleaved samples of `actual` have been matched so far.
    let mut seen = 0;
    // Loop over every compressed MP4 packet in file order.
    while let Some(packet) = reader.next_packet().expect("reference AAC packet") {
        // Copy this packet's sample number, used to look up its presentation trim in the MP4 clock.
        let number = packet.number;
        // What:
        //     `original.decode(packet.bytes, None)` decodes one raw AAC access unit through the upstream crate;
        //     the second argument is the optional timestamp `None`, because only sample bits are compared here.
        //     `.expect("reference raw access unit")` stops on a decode error.
        // Why:
        //     Each packet's decoded block must be mapped through the same MP4 presentation trim as the shared output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoded = original.decode(packet.bytes, undefined);
        // ```
        let decoded = original
            .decode(packet.bytes, None)
            .expect("reference raw access unit");
        // What:
        //     `u32::try_from(decoded.frames()).expect("AAC frames per packet")` converts the decoded frame count
        //     to unsigned 32-bit; `try_from` returns a `Result` when the platform `usize` does not fit.
        //     `u32` is chosen because the MP4 clock API takes frame counts as `u32`;
        //     its siblings `usize` and `u64` would not match that signature, and `u16` is too narrow for one block.
        // Why:
        //     The presentation clock needs the decoded frame count to compute front and back trims for this packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = decoded.frames;
        // ```
        let frames = u32::try_from(decoded.frames()).expect("AAC frames per packet");
        // What:
        //     `reader.clock().packet(number, frames)` asks the shared MP4 presentation clock for this packet's
        //     start and end trims in output frames; `.expect("reference AAC timeline")` stops if the clock rejects it.
        // Why:
        //     The audible range is the decoded block minus those trims, matching what the shared player presents.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const timing = reader.clock().packet(number, frames);
        // ```
        let timing = reader
            .clock()
            .packet(number, frames)
            .expect("reference AAC timeline");
        // What:
        //     `usize::from(decoded.channels)` widens the channel count to the index-sized unsigned integer;
        //     its siblings `u16` and `u8` are the decoder's field widths and would need widening before slicing.
        // Why:
        //     Interleaved sample indexes are multiplied by the channel count to turn frame trims into sample offsets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = decoded.channels;
        // ```
        let width = usize::from(decoded.channels);
        // What:
        //     `timing.trim_start as usize * width` treats the front trim as a frame count,
        //     widens it to `usize`, and multiplies by channels to get the first audible sample index.
        // Why:
        //     The leading trim drops whole frames from the interleaved block before presentation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const begin = timing.trimStart * width;
        // ```
        let begin = timing.trim_start as usize * width;
        // What:
        //     `(frames - timing.trim_end) as usize * width` subtracts the trailing frame trim from the decoded
        //     frame count, widens it and converts it to the interleaved sample index after the last audible sample.
        // Why:
        //     The end trim removes whole frames from the back of the block before the shared output presents it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = (frames - timing.trimEnd) * width;
        // ```
        let end = (frames - timing.trim_end) as usize * width;
        // What:
        //     `&decoded.samples[begin..end]` borrows the audible slice of the upstream decoder's interleaved samples;
        //     `begin..end` is a half-open range, and `decoded.samples` is the owned sample list inside `decoded`.
        // Why:
        //     The bit-for-bit assertion compares only the samples the listener should hear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = decoded.samples.subarray(begin, end);
        // ```
        let expected = &decoded.samples[begin..end];
        // What:
        //     `actual[seen..seen + expected.len()]` takes the matching slice of the shared output;
        //     `.iter()` borrows each float, `.zip(expected)` pairs it with the upstream float,
        //     `.all(|(a, b)| return a.to_bits() == b.to_bits())` checks every pair through the closure
        //     and returns true only when all pairs match.
        //     `to_bits()` compares the exact 32-bit float representation, not numeric equality,
        //     so NaN, signed zero and one-bit rounding differences are caught.
        //     `assert!(condition, "AAC packet {number} differs from the original decoder")` stops the test on a mismatch.
        // Why:
        //     The upstream decoder is the bit-exact reference for the shared AAC optimizations.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < expected.length; i++) {
        //   const a = actual[seen + i], b = expected[i];
        //   if (!Object.is(Bits.float32ToInt32(a), Bits.float32ToInt32(b))) throw new Error(`AAC packet ${number} differs`);
        // }
        // ```
        assert!(
            actual[seen..seen + expected.len()]
                .iter()
                .zip(expected)
                .all(|(a, b)| return a.to_bits() == b.to_bits()),
            "AAC packet {number} differs from the original decoder"
        );
        // Advance the shared-output cursor by the samples just checked.
        seen += expected.len();
    }
    // What:
    //     `assert_eq!(seen, actual.len(), "reference AAC output length")` checks that the shared output
    //     has exactly the same number of samples as the sum of all upstream trimmed packets.
    // Why:
    //     Matching every prefix still passes if the shared output has extra or missing samples at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (seen !== actual.length) throw new Error("reference AAC output length");
    // ```
    assert_eq!(seen, actual.len(), "reference AAC output length");
    // Return the codec's allowed bound against the previous player for the caller's numeric comparison.
    return old_limit;
}
