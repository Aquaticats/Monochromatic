//! Answers whether the player sends one file to FFmpeg by asking the D190 list.

/// Import the refusal list matchers from the parent module.
use super::{
    file_says_wrongly_decoded,
    proven_refusal,
};
/// Import the audio codec parameter reader.
use crate::decode::audio_params_of;
/// Import the counted file open that keeps eject safe.
use crate::files_on_the_drive::Counted;
/// Import the file type and path of the file.
use std::fs::File;
/// Import the borrowed path type.
use std::path::Path;
/// Import the probe hint,
/// format options,
/// track type and metadata options.
use symphonia::core::formats::{
    FormatOptions,
    TrackType,
    probe::Hint,
};
/// Import the media source stream.
use symphonia::core::io::MediaSourceStream;
/// Import the metadata options.
use symphonia::core::meta::MetadataOptions;

/// Whether the D190 list sends this file to the installed FFmpeg.
pub(crate) fn path_goes_to_ffmpeg(path: &Path) -> bool {
    let Ok(file) = Counted::<File>::open(path) else {
        return false;
    };
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(std::ffi::OsStr::to_str) {
        hint.with_extension(extension);
    }
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let format = match symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    ) {
        Ok(format) => format,
        Err(error) => return proven_refusal(&error).is_some(),
    };
    let Some(track) = format.first_track_known_codec(TrackType::Audio) else {
        return false;
    };
    let Some(audio) = audio_params_of(track) else {
        return false;
    };
    return file_says_wrongly_decoded(format.format_info().format, audio).is_some();
}
