//! What:
//!     Header facts for unrecognized MP4 playback codecs.
//!     The sample description names a codec and a sound layout independently of installed decoders,
//!     so File details can label AC-3,
//!     E-AC-3,
//!     IMA ADPCM,
//!     A-law,
//!     mu-law,
//!     PCM and Vorbis tracks even when playback does not decode them.
//! Why:
//!     File details should describe a file even when a decoder cannot play it,
//!     and the QuickTime sample entry carries the channel count and rate before the codec-specific children.
//!     The version-zero template says 16 bits even for a floating-point track,
//!     so ISO/IEC 23003-5's `pcmC` box supplies the actual precision.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readOtherDescription(facts: AudioFileFacts, description: Uint8Array): string | undefined;
//! ```

/// What:
///     `crate::AudioFileFacts` is the shared facts record that both music players read.
/// Why:
///     This reader fills the same record's channel count,
///     rate,
///     precision,
///     float flag and bit rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFileFacts } from './public_types.ts';
/// ```
use crate::AudioFileFacts;
/// What:
///     `monochromatic_audio_decode::mp4::boxes` provides `child` to find one child box,
///     `field` to read a fixed-width slice,
///     `next` to walk boxes in a slice and `word` to read a big-endian 32-bit word.
/// Why:
///     A sample description and its codec-specific children use the same bounded ISO boxes as the rest of the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { child, field, next, word } from '../../../audio-decode/core-rust/src/mp4_boxes.ts';
/// ```
use monochromatic_audio_decode::mp4::boxes::{
    child,
    field,
    next,
    word,
};
/// What:
///     `std::io` is Rust's standard input and output module,
///     providing `io::Result` and `io::Error`.
/// Why:
///     A malformed sample description returns an `io::Error` to the movie reader,
///     while an unrecognized codec returns `Ok(None)`.
///     In TypeScript,
///     a thrown `Error` and a `string | undefined` return play those roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw new Error(...) for malformed data; return undefined for an unknown codec.
/// ```
use std::io;

/// What:
///     `vorbis` reports whether an `esds` descriptor is a Vorbis stream description.
///     `descriptor` is the `esds` body containing variable-length MPEG-4 descriptor tags.
///     The Vorbis identification header starts with packet type 1 and the `vorbis` signature,
///     and the comment and setup headers must follow it in order as types 3 and 5.
/// Why:
///     Some MP4 files carry Vorbis in an `mp4a` sample entry,
///     while playback may not decode Vorbis from MP4.
///     File details still recognises the codec by its three required header signatures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isVorbis(descriptor: Uint8Array): boolean {
///   let rest = descriptor;
///   for (const kind of [1, 3, 5]) {
///     const at = findBytes(rest, [kind, ...utf8('vorbis')]);
///     if (at === -1) return false;
///     rest = rest.subarray(at + 7);
///   }
///   return true;
/// }
/// ```
fn vorbis(descriptor: &[u8]) -> bool {
    // Start scanning from the full descriptor body.
    let mut rest = descriptor;
    // The three Vorbis headers must appear in this order: identification (1), comment (3), setup (5).
    for kind in [1, 3, 5] {
        // What:
        //     `rest.windows(7)` yields every seven-byte window in order.
        //     The loop finds the first window whose first byte is the header kind and whose remaining six bytes spell `vorbis`.
        //     A missing window returns `false`.
        // Why:
        //     The MPEG-4 descriptor wrapper can contain variable-length fields before the headers,
        //     so the signatures are found by scanning rather than by a fixed offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let at = -1;
        // for (let i = 0; i + 7 <= rest.length; i += 1) {
        //   if (rest[i] === kind && matchesAscii(rest.subarray(i + 1, i + 7), 'vorbis')) { at = i; break; }
        // }
        // if (at === -1) return false;
        // ```
        let mut found = None;
        // Walk each seven-byte window in order.
        for (index, bytes) in rest.windows(7).enumerate() {
            // The window starts with this header kind and continues with the `vorbis` signature.
            if bytes[0] == kind && &bytes[1..] == b"vorbis" {
                found = Some(index);
                break;
            }
        }
        // `let Some(at) = found else` returns `false` when this header kind is absent.
        let Some(at) = found else {
            return false;
        };
        // Continue after the seven signature bytes so the next header is searched later in the descriptor.
        rest = &rest[at + 7..];
    }
    // `true` reports that all three signatures appeared in the required order.
    return true;
}

/// What:
///     `read` reads the first sample entry's channel count,
///     rate and codec-specific precision for codecs the playback parser does not recognise.
///     `facts` receives the sound layout,
///     and `description` is the sample description box body starting after its eight-byte header.
///     The result is `io::Result<Option<&'static str>>`:
///     `Ok(Some(codec))` names a recognized codec and `Ok(None)` leaves it for the caller.
/// Why:
///     The version-zero template says 16 bits even for a floating-point track,
///     and ISO/IEC 23003-5 puts the actual precision of `ipcm` and `fpcm` in its `pcmC` box.
///     G.711 A-law and mu-law store companded bytes,
///     so their bit rate uses eight bits per stored byte without claiming linear precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOtherDescription(facts: AudioFileFacts, description: Uint8Array): string | undefined {
///   // read the first sample entry: channels at 16, rate at 24, then codec-specific children
///   return undefined;
/// }
/// ```
pub(super) fn read(
    facts: &mut AudioFileFacts,
    description: &[u8],
) -> io::Result<Option<&'static str>> {
    // A sample description starts with eight bytes before its first sample entry;
    // `description.get(8..)` borrows the entry list, or returns `Ok(None)` when too short.
    let Some(mut entries) = description.get(8..) else {
        return Ok(None);
    };
    // `next(&mut entries)?` reads the first sample entry's four-byte format and body slice.
    // A description with no entry returns `Ok(None)`.
    let Some((kind, entry)) = next(&mut entries)? else {
        return Ok(None);
    };
    // A sound sample entry needs at least 28 bytes before its codec-specific children.
    if entry.len() < 28 {
        return Ok(None);
    }
    // `field(entry, 16)?` reads the two-byte big-endian channel count.
    let channels = u16::from_be_bytes(field(entry, 16)?);
    // `word(entry, 24)? >> 16` reads the 16.16 fixed-point sample rate and keeps its whole-hertz part.
    let rate = word(entry, 24)? >> 16;
    facts.channels = (channels != 0).then_some(usize::from(channels));
    facts.sample_rate = (rate != 0).then_some(rate);
    // `match &kind` maps the four-byte sample entry format to a display codec and fills its fields.
    let codec = match &kind {
        // Dolby AC-3 and E-AC-3 sample entries.
        b"ac-3" => "AC-3",
        b"ec-3" => "E-AC-3",
        // IMA ADPCM in QuickTime has a fixed four-bit stored sample.
        b"ima4" => {
            facts.bits_per_sample = Some(4);
            "IMA ADPCM"
        }
        // A-law and mu-law store one companded byte per sample, so the bit rate is eight bits per byte.
        b"alaw" | b"ulaw" => {
            // As with AIFF, a companded byte does not describe linear precision.
            facts.sound_bit_rate_bps =
                Some(u64::from(rate) * u64::from(channels) * u64::from(u8::BITS));
            if &kind == b"alaw" { "A-law" } else { "mu-law" }
        }
        // `ipcm` and `fpcm` are uncompressed integer and float PCM sample entries.
        b"ipcm" | b"fpcm" => {
            // What:
            //     `child(&entry[28..], b"pcmC")?` finds the optional ISO/IEC 23003-5 config box.
            //     The array pattern matches a six-byte box body whose first four bytes are zero and whose last byte is the width;
            //     `*width != 0` ignores an unset width.
            //     `Some(...)` is the present `Option` variant; the `if let ... && let ...` chain needs both matches.
            // Why:
            //     The template sample size in the sample entry is not trustworthy for float tracks,
            //     and `pcmC` carries the actual compressed sample width.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const config = child(entry.subarray(28), 'pcmC');
            // if (config?.length === 6 && config[0..4].every(b => b === 0) && config[5] !== 0) {
            //   facts.bitsPerSample = config[5];
            //   facts.floatBits = kind === 'fpcm';
            //   facts.soundBitRateBps = rate * channels * config[5];
            // }
            // ```
            if let Some(config) = child(&entry[28..], b"pcmC")?
                && let [0, 0, 0, 0, _, width] = config
                && *width != 0
            {
                // Store the pcmC precision and whether the entry is the floating-point variant.
                facts.bits_per_sample = Some(u32::from(*width));
                facts.float_bits = &kind == b"fpcm";
                // Compute the stored bit rate from rate, channels and the pcmC byte width.
                facts.sound_bit_rate_bps =
                    Some(u64::from(rate) * u64::from(channels) * u64::from(*width));
            }
            "PCM"
        }
        // A version-zero `mp4a` entry whose `esds` descriptor holds the three Vorbis headers is Vorbis.
        b"mp4a"
            if field::<2>(entry, 8)? == [0; 2]
                && child(&entry[28..], b"esds")?.is_some_and(vorbis) =>
        {
            "Vorbis"
        }
        // Any other sample entry is left to another reader.
        _ => return Ok(None),
    };
    // `Ok(Some(codec))` wraps the recognized codec name in the success result.
    return Ok(Some(codec));
}
