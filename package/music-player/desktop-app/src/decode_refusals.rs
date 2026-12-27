//! Proven refusals of Symphonia:
//! a file refused for a missing element that no player needs,
//! which FFmpeg reads without an error.
//!
//! Each entry names the container format,
//! the exact error text Symphonia's Matroska reader answers with,
//! and the page that proves the file is valid or that the missing element is not needed to play it.
//! Only these exact answers send a file to FFmpeg.
//! Any other error stays what it was:
//! a damaged file is told as one that cannot be played.
//!
//! When a later Symphonia reads one of these files,
//! its test fails and the entry is removed.
//! Page:
//! `doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid.md`.

/// Import the player's error type.
use super::PlayerError;
/// Import the decoder source handed back to the caller.
use super::Source;
/// Import the shared installed FFmpeg decoder.
use super::ffmpeg;
/// Import the path type of the refused file.
use std::path::Path;
/// Import the Symphonia error to match against the exact words of each entry.
use symphonia::core::errors::Error;

/// The proof page or the section of it that carries one refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Proof {
    /// The root cause section on `Info`,
    /// `MuxingApp` and `WritingApp`.
    RootCauseInfo,
    /// The root cause section on `EditionUID`.
    RootCauseEditionUid,
    /// The missing-element refusal list that shows `ffprobe` stays silent.
    MissingElementList,
}

/// The page that holds every proof,
/// and the section each entry names.
pub(crate) const PROOF_PAGE: &str =
    "doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid.md";

/// The container format one refusal belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RefusalFormat {
    /// Symphonia's Matroska / WebM reader.
    Matroska,
}

/// One proven refusal of Symphonia.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProvenRefusal {
    /// Container format the reader refused.
    pub(crate) format: RefusalFormat,
    /// Exact `DecodeError` text Symphonia answers with.
    pub(crate) answer: &'static str,
    /// Section of the proof page that proves this refusal.
    pub(crate) proof: Proof,
}

/// The section heading of `PROOF_PAGE` that proves one entry.
pub(crate) fn proof_heading(proof: Proof) -> &'static str {
    return match proof {
        Proof::RootCauseInfo => "### Info: MuxingApp and WritingApp",
        Proof::RootCauseEditionUid => "### EditionUID",
        Proof::MissingElementList => {
            "- Element carrying nothing a player needs and refused while `ffprobe` stays silent:"
        }
    };
}

/// Every element the proof page lists that carries nothing a player needs.
pub(crate) const PROVEN_REFUSALS: &[ProvenRefusal] = &[
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing info muxing app",
        proof: Proof::RootCauseInfo,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing info writing app",
        proof: Proof::RootCauseInfo,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing edition uid",
        proof: Proof::RootCauseEditionUid,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing track uid",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing seek track id",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing seek track position",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing time in cue",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing positions in cue",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing track in cue track positions",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing position in cue track positions",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing tag name",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing attached file uid",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing chapter uid",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing chapter atom time start",
        proof: Proof::MissingElementList,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        answer: "mkv: missing chapter display name",
        proof: Proof::MissingElementList,
    },
];

/// The entry that matches Symphonia's error,
/// or `None` when the error is not on the list.
pub(crate) fn proven_refusal(error: &Error) -> Option<&'static ProvenRefusal> {
    let Error::DecodeError(answer) = error else {
        return None;
    };
    return PROVEN_REFUSALS
        .iter()
        .find(|entry| return entry.answer == *answer);
}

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
        page = %PROOF_PAGE,
        proof = %proof_heading(entry.proof),
        "Symphonia refused a file for a listed missing element; using installed FFmpeg"
    );
    return ffmpeg::open(path, ffmpeg::Selection::first_sound_track(), native_error);
}

/// Checks that each proven refusal reaches the installed FFmpeg.
#[cfg(test)]
#[path = "decode_proven_refusal_tests.rs"]
mod tests;
