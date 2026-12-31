//! Preserve the original Ogg container clock in File details.
//! The shared page reader checks the identification,
//! comments and final granule.
//! The supported codecs use Vorbis comment fields after their own signature.

use crate::{
    public_types::AudioFileFacts,
    vorbis_comments,
    words::format_display_name,
};
use monochromatic_audio_decode::ogg::Description;
use std::io::{
    self,
    Read,
    Seek,
};

/// Use the final granule even for an Opus track whose pre-skip leaves no audible sample.
/// The app can supply its own measured playback duration later.
pub(crate) fn read<R: Read + Seek>(input: &mut R) -> io::Result<AudioFileFacts> {
    let stream = Description::read(input)?;
    let mut facts = AudioFileFacts {
        format_name: format_display_name("ogg", Some(stream.codec)),
        sample_rate: Some(stream.rate),
        channels: Some(usize::from(stream.channels)),
        bits_per_sample: stream.bits_per_sample.map(u32::from),
        duration_secs: stream
            .frames
            .map(|frames| return frames as f64 / f64::from(stream.rate)),
        ..AudioFileFacts::default()
    };
    vorbis_comments::read(stream.comments(), &mut facts);
    return Ok(facts);
}

#[cfg(test)]
mod tests {
    use super::read;
    use std::io::Cursor;

    /// The lossless mapping carries the native STREAMINFO depth and Vorbis comments.
    #[test]
    fn flac_in_ogg_preserves_depth_duration_and_title() {
        const FILE: &[u8] =
            include_bytes!("../../../music-player/desktop-app/fixture/tone-flac.oga");
        let facts = read(&mut Cursor::new(FILE)).expect("Ogg FLAC facts");
        assert_eq!(facts.format_name, "FLAC in Ogg");
        assert_eq!(facts.sample_rate, Some(48_000));
        assert_eq!(facts.channels, Some(2));
        assert_eq!(facts.bits_per_sample, Some(16));
        assert_eq!(facts.duration_secs, Some(14_400.0 / 48_000.0));
        assert!(
            facts
                .tag_records
                .iter()
                .any(|tag| return tag.raw_key.eq_ignore_ascii_case("TITLE")
                    && tag.raw_text == "Generated FLAC control")
        );
    }

    /// Fixture granule positions are from FFmpeg n9.1 duration_ts.
    /// The offset and silent files would both report different lengths on the audible clock.
    #[test]
    fn opus_and_vorbis_preserve_original_duration_channels_and_encoder() {
        const OFFSET: &[u8] =
            include_bytes!("../../../music-player/desktop-app/fixture/offset.opus");
        const NO_SOUND: &[u8] =
            include_bytes!("../../../music-player/desktop-app/fixture/nosound.opus");
        const VORBIS: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.ogg");
        for (input, format, frames, channels, encoder) in [
            (OFFSET, "Opus", 38_712, 2, "Lavc62.28.101 libopus"),
            (NO_SOUND, "Opus", 5_112, 1, "Lavc libopus"),
            (VORBIS, "Vorbis", 14_400, 2, "Lavc62.28.101 libvorbis"),
        ] {
            let facts = read(&mut Cursor::new(input)).expect("native Ogg metadata");
            assert_eq!(facts.format_name, format);
            assert_eq!(facts.sample_rate, Some(48_000));
            assert_eq!(facts.channels, Some(channels));
            assert_eq!(facts.duration_secs, Some(f64::from(frames) / 48_000.0));
            assert_eq!(facts.bits_per_sample, None);
            assert_eq!(facts.sound_bit_rate_bps, None);
            assert!(
                facts
                    .tag_records
                    .iter()
                    .any(|tag| return tag.raw_key.eq_ignore_ascii_case("ENCODER")
                        && tag.raw_text == encoder)
            );
        }
    }
}
