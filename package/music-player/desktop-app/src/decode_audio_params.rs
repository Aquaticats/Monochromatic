//! Reading the audio codec parameters of a Symphonia track.

/// Import the player's unsupported-track error.
use crate::error::PlayerError;
/// Import the audio codec parameters the readers need.
use symphonia::core::codecs::audio::AudioCodecParameters;
/// Import the container track type whose parameters are read.
use symphonia::core::formats::Track;

/// What:
/// `audio_params_of` gives the audio codec parameters of a track,
/// or nothing when the track carries none.
/// Why:
/// a track's parameters are an optional enum over audio,
/// video and subtitles,
/// and every reader here wants the audio variant or nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const audioParamsOf = (track: Track): AudioCodecParameters | null => track.codecParams?.audio() ?? null;
/// ```
pub(crate) fn audio_params_of(track: &Track) -> Option<&AudioCodecParameters> {
    return match track.codec_params.as_ref() {
        Some(params) => params.audio(),
        None => None,
    };
}

/// What:
/// `audio_params_or_unsupported` gives the audio codec parameters of a track,
/// or the unsupported error with this message.
/// Why:
/// a track without audio parameters cannot be decoded,
/// and each caller names the step that found out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audioParamsOrUnsupported(track: Track, message: string): AudioCodecParameters { ... throw new PlayerError.Unsupported(message) ... }
/// ```
pub(crate) fn audio_params_or_unsupported<'track>(
    track: &'track Track,
    message: &str,
) -> Result<&'track AudioCodecParameters, PlayerError> {
    return match audio_params_of(track) {
        Some(params) => Ok(params),
        None => Err(PlayerError::Unsupported(message.to_string())),
    };
}
