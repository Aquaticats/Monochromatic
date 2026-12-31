//! Header facts for unrecognized MP4 playback codecs.
//! The sample description
//! names a codec and a sound layout independently of installed decoders.

use crate::AudioFileFacts;
use monochromatic_audio_decode::mp4::boxes::{
    child,
    field,
    next,
    word,
};
use std::io;

/// The Vorbis identification header starts with packet type 1 and the
/// signature.
/// The comment and setup headers must follow it,
/// in that order.
/// The MPEG-specific descriptor wrapper can include variable-length fields.
fn vorbis(descriptor: &[u8]) -> bool {
    let mut rest = descriptor;
    for kind in [1, 3, 5] {
        let Some(at) = rest
            .windows(7)
            .position(|bytes| return bytes[0] == kind && &bytes[1..] == b"vorbis")
        else {
            return false;
        };
        rest = &rest[at + 7..];
    }
    return true;
}

/// What:
/// Keep the first sample entry's explicit codec,
/// rate and channel count.
/// Why:
/// The version-zero template says 16 bits even for a floating-point
/// track.
/// ISO/IEC 23003-5 puts its actual precision in the pcmC box.
/// In TypeScript,
/// `return { ...soundEntry, bits: pcmC.sampleSize }`.
pub(super) fn read(
    facts: &mut AudioFileFacts,
    description: &[u8],
) -> io::Result<Option<&'static str>> {
    let Some(mut entries) = description.get(8..) else {
        return Ok(None);
    };
    let Some((kind, entry)) = next(&mut entries)? else {
        return Ok(None);
    };
    if entry.len() < 28 {
        return Ok(None);
    }
    let channels = u16::from_be_bytes(field(entry, 16)?);
    let rate = word(entry, 24)? >> 16;
    facts.channels = (channels != 0).then_some(usize::from(channels));
    facts.sample_rate = (rate != 0).then_some(rate);
    let codec = match &kind {
        b"ac-3" => "AC-3",
        b"ec-3" => "E-AC-3",
        b"ima4" => {
            facts.bits_per_sample = Some(4);
            "IMA ADPCM"
        }
        b"alaw" | b"ulaw" => {
            // As with AIFF, a companded byte does not describe linear precision.
            facts.sound_bit_rate_bps =
                Some(u64::from(rate) * u64::from(channels) * u64::from(u8::BITS));
            if &kind == b"alaw" { "A-law" } else { "mu-law" }
        }
        b"ipcm" | b"fpcm" => {
            if let Some(config) = child(&entry[28..], b"pcmC")?
                && let [0, 0, 0, 0, _, width] = config
                && *width != 0
            {
                facts.bits_per_sample = Some(u32::from(*width));
                facts.float_bits = &kind == b"fpcm";
                facts.sound_bit_rate_bps =
                    Some(u64::from(rate) * u64::from(channels) * u64::from(*width));
            }
            "PCM"
        }
        b"mp4a"
            if field::<2>(entry, 8)? == [0; 2]
                && child(&entry[28..], b"esds")?.is_some_and(vorbis) =>
        {
            "Vorbis"
        }
        _ => return Ok(None),
    };
    return Ok(Some(codec));
}
