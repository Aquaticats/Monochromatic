//! The most bytes of its file a decoder takes for one chunk,
//! read from what the open file says about itself.
//!
//! The player's thread decodes only what is held in memory,
//! so it has to know how far ahead one chunk can reach.

/// The set of channels a header names.
use symphonia::core::audio::Channels;
/// Import the description of a track's sound.
/// What:
///     `AudioCodecParameters` is what symphonia learned about a track from its header:
///     the codec,
/// the channels,
/// the bits of a sample and more.
/// Why:
///     The size of a packet follows from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioCodecParameters } from "symphonia/codecs";
/// ```
use symphonia::core::codecs::audio::AudioCodecParameters;
/// Import FLAC's name among the codecs.
/// What:
///     `CODEC_ID_FLAC` is the value the parameters carry for a FLAC track.
/// Why:
///     A FLAC file states its largest packet in its own header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CODEC_ID_FLAC } from "symphonia/codecs";
/// ```
use symphonia::core::codecs::audio::well_known::CODEC_ID_FLAC;

/// How many channels a header names.
fn channel_count(channels: &Channels) -> u64 {
    return channels.count() as u64;
}

/// What:
///     The answer is a `u64` (not `usize`:
///     a size in a file),
///     0 when the header does not say.
///     A FLAC header (its "stream info" block) holds the most frames of a packet in bytes 2 and 3
///     and the most bytes of one in bytes 7 to 9,
///     the biggest byte first;
///     0 there means "not known".
/// Why:
///     Other formats say how many frames a packet holds at most;
///     uncompressed,
///     that many frames take this many bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function largestPacketBytes(params: AudioCodecParameters): number
/// ```
pub(super) fn largest_packet_bytes(params: &AudioCodecParameters) -> u64 {
    // What:     `map_or` reads the channel count with `channel_count`, or takes 0 when the header names no channels.
    let channels = params.channels.as_ref().map_or(0, channel_count);
    // What:     `unwrap_or(32)` takes the bits of a sample, or the widest usual ones when not said.
    let sample_bytes = u64::from(params.bits_per_sample.unwrap_or(32).div_ceil(8));
    let mut frames = params.max_frames_per_packet.unwrap_or(0);
    // What:     `if ... && let Some(...)` runs only for FLAC with a header;
    //           `as_ref()` lends the bytes without taking them.
    if params.codec == CODEC_ID_FLAC
        && let Some(info) = params.extra_data.as_ref()
    {
        // What:     `get(7..10)` lends bytes 7, 8 and 9, or nothing when the header is shorter;
        //           `[high, middle, low]` takes the three apart.
        if let Some([high, middle, low]) = info.get(7..10) {
            // What:     `u32::from_be_bytes` reads four bytes, biggest first, as one number.
            let stated = u32::from_be_bytes([0, *high, *middle, *low]);
            if stated > 0 {
                return u64::from(stated);
            }
        }
        if let Some([high, low]) = info.get(2..4) {
            frames = u64::from(u16::from_be_bytes([*high, *low]));
        }
    }
    // What:     `saturating_mul` stays at the largest number instead of wrapping around.
    return frames.saturating_mul(channels).saturating_mul(sample_bytes);
}
