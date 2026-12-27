//! The proven reasons a file goes to the installed FFmpeg instead of Symphonia.
//!
//! An entry has one of two kinds:
//! - `Answer`:
//!   the exact words of a Symphonia `DecodeError` for a missing element that no player needs.
//! - `FileSaysWronglyDecoded`:
//!   a fact the file states about itself where Symphonia decodes wrongly without an error.
//! Only an entry on this list sends a file to FFmpeg;
//! any other answer or file stays on the existing path.
//!
//! Each entry names the container format,
//! the kind's matching facts,
//! and the proof page and heading that prove it.
//! Adding another entry of either kind needs no other code.

/// Import the audio codec parameters a file says its own facts through.
use symphonia::core::codecs::audio::AudioCodecParameters;
/// Import the Symphonia error to match against the exact words of an answer entry.
use symphonia::core::errors::Error;
/// Import the container format identifiers used by entries.
use symphonia::core::formats::{
    FormatId,
    well_known::{
        FORMAT_ID_FLAC,
        FORMAT_ID_MKV,
        FORMAT_ID_WAVE,
    },
};

/// The page and section that prove one entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Proof {
    /// Repository-relative path of the proof page.
    pub(crate) page: &'static str,
    /// Heading or bullet text on that page that proves the entry.
    pub(crate) heading: &'static str,
}

/// The proof page of the Matroska missing-element refusals.
pub(crate) const PROOF_PAGE: &str =
    "doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid.md";

/// The Matroska Info section proof.
const PROOF_INFO: Proof = Proof {
    page: PROOF_PAGE,
    heading: "### Info: MuxingApp and WritingApp",
};
/// The Matroska EditionUID section proof.
const PROOF_EDITION_UID: Proof = Proof {
    page: PROOF_PAGE,
    heading: "### EditionUID",
};
/// The Matroska missing-element list proof.
const PROOF_MISSING_ELEMENT_LIST: Proof = Proof {
    page: PROOF_PAGE,
    heading: "- Element carrying nothing a player needs and refused while `ffprobe` stays silent:",
};
/// The FLAC 32-bit wrong-decode proof.
const PROOF_FLAC_32_BIT: Proof = Proof {
    page: "doc/troubleshooting/symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.md",
    heading: "### 32-bit stereo: mid-side combine and 33-bit side channel in `i32`",
};
/// The FLAC 768 kHz sample-rate refusal proof.
const PROOF_FLAC_SAMPLE_RATE: Proof = Proof {
    page: "doc/troubleshooting/symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.md",
    heading: "### 768 kHz: a bound of 655,350 Hz on the 20-bit STREAMINFO field",
};
/// The proof page of the extra refusals recommended for the player's list.
const PROOF_PLANNING: &str = "doc/planning/which-files-symphonia-refuses-and-ffmpeg-reads.md";
/// The Matroska missing Tracks element proof.
const PROOF_MKV_MISSING_TRACKS: Proof = Proof {
    page: PROOF_PLANNING,
    heading: "### Matroska with junk bytes after an unknown-size Segment header",
};
/// The WAV IMA ADPCM 3 bits proof.
const PROOF_WAV_IMA_ADPCM: Proof = Proof {
    page: PROOF_PLANNING,
    heading: "### WAV IMA ADPCM with `wBitsPerSample` 3",
};

/// The section heading of an entry's proof page.
pub(crate) fn proof_heading(proof: Proof) -> &'static str {
    return proof.heading;
}

/// The container format one refusal belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RefusalFormat {
    /// Symphonia's Matroska / WebM reader.
    Matroska,
    /// Symphonia's FLAC reader.
    Flac,
    /// Symphonia's WAV reader.
    Wave,
}

/// Matching a `RefusalFormat` against Symphonia's format identifier.
impl RefusalFormat {
    /// Whether this entry's format is the probed container format.
    pub(crate) fn names(
        self,
        format: FormatId,
    ) -> bool {
        return match self {
            RefusalFormat::Matroska => format == FORMAT_ID_MKV,
            RefusalFormat::Flac => format == FORMAT_ID_FLAC,
            RefusalFormat::Wave => format == FORMAT_ID_WAVE,
        };
    }
}

/// The two kinds of proven reason.
#[derive(Clone, Copy, Debug)]
pub(crate) enum RefusalKind {
    /// Exact words of a Symphonia refusal during probing.
    Answer {
        /// Exact refusal text Symphonia answers with.
        words: &'static str,
    },
    /// The file declares `bits_per_sample`,
    /// while Symphonia decodes it wrongly without an error.
    FileSaysWronglyDecoded {
        /// Bits per sample the file declares.
        bits_per_sample: u32,
    },
}

/// One proven entry of either kind.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProvenRefusal {
    /// Container format the entry belongs to.
    pub(crate) format: RefusalFormat,
    /// Which kind of proof this entry carries.
    pub(crate) kind: RefusalKind,
    /// Page and heading that prove the entry.
    pub(crate) proof: Proof,
}

/// Matching entries against probe answers and file facts.
impl ProvenRefusal {
    /// The exact answer words of an answer entry.
    #[cfg(test)]
    pub(crate) fn listed_answer(&self) -> Option<&'static str> {
        return match self.kind {
            RefusalKind::Answer {
                words,
            } => Some(words),
            RefusalKind::FileSaysWronglyDecoded {
                ..
            } => None,
        };
    }

    /// Whether this entry is the exact answer Symphonia gave.
    pub(crate) fn names_answer(
        &self,
        words: &str,
    ) -> bool {
        return matches!(self.kind, RefusalKind::Answer { words: listed } if listed == words);
    }

    /// Whether the probed format and the file's declared bits per sample match this entry.
    pub(crate) fn matches_file(
        &self,
        format: FormatId,
        audio: &AudioCodecParameters,
    ) -> bool {
        let RefusalKind::FileSaysWronglyDecoded {
            bits_per_sample,
        } = self.kind
        else {
            return false;
        };
        return self.format.names(format) && audio.bits_per_sample == Some(bits_per_sample);
    }
}

/// Every proven entry,
/// one per proof page heading:
/// the Matroska missing-element answers,
/// the FLAC 768 kHz answer,
/// the Matroska missing Tracks answer,
/// the WAV IMA ADPCM answer,
/// and the FLAC 32-bit file-fact entry.
pub(crate) const PROVEN_REFUSALS: &[ProvenRefusal] = &[
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing info muxing app",
        },
        proof: PROOF_INFO,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing info writing app",
        },
        proof: PROOF_INFO,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing edition uid",
        },
        proof: PROOF_EDITION_UID,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing track uid",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing seek track id",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing seek track position",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing time in cue",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing positions in cue",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing track in cue track positions",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing position in cue track positions",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing tag name",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing attached file uid",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing chapter uid",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing chapter atom time start",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing chapter display name",
        },
        proof: PROOF_MISSING_ELEMENT_LIST,
    },
    ProvenRefusal {
        format: RefusalFormat::Flac,
        kind: RefusalKind::Answer {
            words: "flac: stream sample rate out of bounds",
        },
        proof: PROOF_FLAC_SAMPLE_RATE,
    },
    ProvenRefusal {
        format: RefusalFormat::Matroska,
        kind: RefusalKind::Answer {
            words: "mkv: missing Tracks element",
        },
        proof: PROOF_MKV_MISSING_TRACKS,
    },
    ProvenRefusal {
        format: RefusalFormat::Wave,
        kind: RefusalKind::Answer {
            words: "wav: bits per sample for fmt_adpcm must be 4 bits",
        },
        proof: PROOF_WAV_IMA_ADPCM,
    },
    ProvenRefusal {
        format: RefusalFormat::Flac,
        kind: RefusalKind::FileSaysWronglyDecoded {
            bits_per_sample: 32,
        },
        proof: PROOF_FLAC_32_BIT,
    },
];

/// The answer entry that matches Symphonia's error,
/// or `None` when the error is not on the list.
pub(crate) fn proven_refusal(error: &Error) -> Option<&'static ProvenRefusal> {
    let answer = match error {
        Error::DecodeError(words) | Error::Unsupported(words) => *words,
        _ => return None,
    };
    for entry in PROVEN_REFUSALS {
        if entry.names_answer(answer) {
            return Some(entry);
        }
    }
    return None;
}

/// The file-fact entry that matches a file Symphonia decodes without an error.
pub(crate) fn file_says_wrongly_decoded(
    format: FormatId,
    audio: &AudioCodecParameters,
) -> Option<&'static ProvenRefusal> {
    for entry in PROVEN_REFUSALS {
        if entry.matches_file(format, audio) {
            return Some(entry);
        }
    }
    return None;
}

/// The D190 decision for one file's facts read.
#[path = "decode_refusals_file.rs"]
mod file;
/// Pass the decision on at this module's path.
pub(crate) use file::path_goes_to_ffmpeg;
/// The FFmpeg opening steps for proven refusals and wrongly decoded files.
#[path = "decode_refusals_open.rs"]
mod open;
/// Checks that each proven refusal reaches the installed FFmpeg.
#[cfg(test)]
#[path = "decode_proven_refusal_tests.rs"]
mod tests;
/// Pass the opening functions on at this module's path.
pub(crate) use open::{
    open_decoded_wrongly,
    open_if_refused,
};
