//! Check every presented AAC sample against the unmodified upstream decoder.
//! This control is independent of the old player's codec implementation.

use monochromatic_audio_decode::mp4::{
    Codec,
    Reader,
};
use std::io::Cursor;

/// What:
/// Verify the signed lookups,
/// history allocation and shared windows bit for bit.
/// Why:
/// The previous player used different floating-point algorithms.
/// Its bounded numerical comparison alone would miss a small optimization bug.
/// In TypeScript,
/// `assert.deepEqual(newSamples, present(originalSamples, edits))`.
pub(super) fn check(
    bytes: &[u8],
    actual: &[f32],
) -> f32 {
    let mut reader = Reader::try_open(Cursor::new(bytes), bytes.len())
        .unwrap_or_else(|(_, e)| panic!("reference MP4 reader: {e}"));
    let info = reader.description();
    let old_limit = match info.codec {
        Codec::Opus => return 1.0 / 32_768.0,
        Codec::Alac | Codec::Pcm(_) | Codec::Flac(_) => return 0.0,
        Codec::MpegAudio => return 1.0 / 32_768.0,
        // The two AAC-LC decoders differ by rounding at the final transform.
        // Each reached at most one f32 epsilon against FFmpeg on these tracks.
        Codec::Aac => 2.0 * f32::EPSILON,
        // The previous player's largest observed HE-AAC v2 difference
        // was 0.000034642 against FFmpeg. Include the new decoder's
        // 0.000000105 on that file, rounded up to the next millionth.
        Codec::HeAac => 0.000035,
    };
    let config = rusty_aac::config::parse(&info.config).expect("reference AAC configuration");
    let mut original =
        rusty_aac::decode::Decoder::with_stream_config(config).expect("reference AAC decoder");
    let mut seen = 0;
    while let Some(packet) = reader.next_packet().expect("reference AAC packet") {
        let number = packet.number;
        let decoded = original
            .decode(packet.bytes, None)
            .expect("reference raw access unit");
        let frames = u32::try_from(decoded.frames()).expect("AAC frames per packet");
        let timing = reader
            .clock()
            .packet(number, frames)
            .expect("reference AAC timeline");
        let width = usize::from(decoded.channels);
        let begin = timing.trim_start as usize * width;
        let end = (frames - timing.trim_end) as usize * width;
        let expected = &decoded.samples[begin..end];
        assert!(
            actual[seen..seen + expected.len()]
                .iter()
                .zip(expected)
                .all(|(a, b)| return a.to_bits() == b.to_bits()),
            "AAC packet {number} differs from the original decoder"
        );
        seen += expected.len();
    }
    assert_eq!(seen, actual.len(), "reference AAC output length");
    return old_limit;
}
