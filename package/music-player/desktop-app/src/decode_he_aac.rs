//! Optional HE-AAC support for MP4 audio tracks.
//! FFmpeg reads only the chosen local input,
//! emits audio through a bounded OS pipe and never creates a converted file.
//! The WAV header on that pipe gives the real output rate and channel count after SBR or stereo expansion.

/// The installed FFmpeg decoder path shared with proven refusals.
use super::ffmpeg;
/// Keep the test and controller look-up at this module's path.
#[cfg(test)]
pub(crate) use super::ffmpeg::installed_ffmpeg;
/// Decoder types shared with the parent module.
use super::{
    PlayerError,
    Source,
    Track,
    audio_params_of,
};
/// Borrowed filesystem path type.
use std::path::Path;
/// Audio codec identifiers and AAC profile constants from Symphonia.
use symphonia::core::codecs::audio::well_known::{
    CODEC_ID_AAC,
    profiles::{
        CODEC_PROFILE_AAC_HE,
        CODEC_PROFILE_AAC_HE_V2,
    },
};
/// Container format identifiers used to select MP4 tracks.
use symphonia::core::formats::{
    FormatId,
    well_known::FORMAT_ID_ISOMP4,
};

/// Return the container track's presentation duration in seconds.
fn track_duration_secs(track: &Track) -> f64 {
    let Some((base, duration)) = track.time_base.zip(track.duration) else {
        return 0.0;
    };
    let Some(time) = base.calc_duration(duration) else {
        return 0.0;
    };
    return time.as_secs_f64();
}

/// Retain the MP4 track ID and presentation duration before passing the format to Symphonia.
pub(super) struct Candidate {
    /// MP4 track identifier passed to FFmpeg's `-map`.
    id: u32,
    /// Presentation duration in seconds from the container track.
    duration_secs: f64,
}

/// Selection and opening of candidate HE-AAC tracks.
impl Candidate {
    /// Ordinary AAC,
    /// bad containers and unrelated decoder failures stay on the existing path.
    pub(super) fn from_track(
        format: FormatId,
        track: &Track,
    ) -> Option<Self> {
        if format != FORMAT_ID_ISOMP4 {
            return None;
        }
        let audio = audio_params_of(track)?;
        if audio.codec != CODEC_ID_AAC
            || !matches!(
                audio.profile,
                Some(CODEC_PROFILE_AAC_HE | CODEC_PROFILE_AAC_HE_V2)
            )
        {
            return None;
        }
        let duration_secs = track_duration_secs(track);
        return Some(Self {
            id: track.id,
            duration_secs,
        });
    }

    /// Absence of the optional decoder leaves the normal unsupported-file handling intact.
    pub(super) fn open(
        self,
        path: &Path,
        native_error: PlayerError,
    ) -> Result<Box<dyn Source>, PlayerError> {
        let selection = ffmpeg::Selection::container_track("mov", self.id, self.duration_secs);
        return ffmpeg::open(path, selection, native_error);
    }
}
