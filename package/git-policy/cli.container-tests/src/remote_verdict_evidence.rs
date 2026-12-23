//! Gate evidence paths,
//! tail count and file-size lines.
//! The lines are computed from the text a call already holds,
//! with JavaScript string lengths counted in UTF-16 code units.

use std::path::PathBuf;

use crate::container_image_base_image_constants::repository_root;
use crate::remote_verdict_script_constants::{
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
    RENTED_GATE_SAMPLES_FILE,
    RENTED_GATE_TIMELINE,
};

/// The variable `mvm` reads a machine's size from.
pub const FLAVOR_VARIABLE: &str = "MVM_OVH_FLAVOR";

/// How many of a failed gate's own last lines a call prints.
pub const FAILED_GATE_TAIL_LINES: i64 = 40;

/// The repository checkout root,
/// four folders above `package/git-policy/cli/bin`.
pub fn worktree_root() -> PathBuf {
    return repository_root();
}

/// The three files only a `gate` call's script writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateEvidenceTexts {
    /// The gate's own log.
    pub log: String,
    /// The machine's samples.
    pub samples: String,
    /// The machine's step marks.
    pub timeline: String,
}

/// One evidence file's path and text.
struct EvidenceText<'text> {
    path: &'static str,
    text: &'text str,
}

/// Count a JavaScript string's length in UTF-16 code units.
fn utf16_length(text: &str) -> usize {
    return text.encode_utf16().count();
}

/// Size each file of one call's evidence in reader order.
pub fn evidence_lines_of(
    checks_text: &str,
    gate: Option<&GateEvidenceTexts>,
) -> Vec<String> {
    let mut texts: Vec<EvidenceText<'_>> = Vec::new();
    if let Some(files) = gate {
        texts.push(EvidenceText {
            path: RENTED_GATE_LOG,
            text: files.log.as_str(),
        });
    }
    texts.push(EvidenceText {
        path: RENTED_GATE_CHECKS_LOG,
        text: checks_text,
    });
    if let Some(files) = gate {
        texts.push(EvidenceText {
            path: RENTED_GATE_SAMPLES_FILE,
            text: files.samples.as_str(),
        });
        texts.push(EvidenceText {
            path: RENTED_GATE_TIMELINE,
            text: files.timeline.as_str(),
        });
    }
    let mut lines: Vec<String> = Vec::new();
    for file in texts {
        lines.push(format!(
            "{}={} bytes",
            file.path,
            utf16_length(file.text)
        ));
    }
    return lines;
}
