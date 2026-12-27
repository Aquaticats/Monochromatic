//! Opening proven refused and wrongly decoded files through the installed FFmpeg.

/// Import the proven list helpers from the parent module.
use super::{
    ProvenRefusal,
    proof_heading,
    proven_refusal,
};
/// Import the player's error types.
use crate::decode::{
    Error,
    PlayerError,
    Source,
    ffmpeg,
};
/// Import the path type of the file.
use std::path::Path;

/// Open a file through the installed FFmpeg when Symphonia's answer is on the list,
/// and otherwise return that answer unchanged.
pub(crate) fn open_if_refused(
    path: &Path,
    error: Error,
) -> Result<Box<dyn Source>, PlayerError> {
    let Some(entry) = proven_refusal(&error) else {
        return Err(error.into());
    };
    let native_error = PlayerError::Decode(error);
    tracing::info!(
        path = %path.display(),
        format = ?entry.format,
        cause = %native_error,
        page = %entry.proof.page,
        proof = %proof_heading(entry.proof),
        "Symphonia refused a file for a listed missing element; using installed FFmpeg"
    );
    return ffmpeg::open(path, ffmpeg::Selection::first_sound_track(), native_error);
}

/// Open a file through the installed FFmpeg when its own declared facts match a listed wrong decode.
/// Without an installed FFmpeg,
/// returns `None` so the caller keeps today's Symphonia decode.
pub(crate) fn open_decoded_wrongly(
    path: &Path,
    entry: &ProvenRefusal,
) -> Option<Result<Box<dyn Source>, PlayerError>> {
    if ffmpeg::installed_ffmpeg().is_none() {
        let searched = ffmpeg::lookup::candidate_paths();
        tracing::info!(
            path = %path.display(),
            format = ?entry.format,
            kind = ?entry.kind,
            executable = "ffmpeg",
            searched = ?searched,
            "no installed FFmpeg found for a listed wrongly decoded file; keeping Symphonia's decode"
        );
        return None;
    }
    let native_error = PlayerError::Unsupported(
        "Symphonia decodes this file wrongly and no installed FFmpeg was found".to_string(),
    );
    tracing::info!(
        path = %path.display(),
        format = ?entry.format,
        kind = ?entry.kind,
        page = %entry.proof.page,
        proof = %proof_heading(entry.proof),
        "a file fact is on the proven list; using installed FFmpeg"
    );
    return Some(ffmpeg::open(
        path,
        ffmpeg::Selection::first_sound_track(),
        native_error,
    ));
}
