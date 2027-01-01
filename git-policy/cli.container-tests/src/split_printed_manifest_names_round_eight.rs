//! What:
//!  Round eight of the crate split:
//!  the copied byte tests,
//!  their three kinds of excuse and the printed line.
//! Why:
//!  The round ends when the crate's one-line byte tests are calls of one shared file,
//!  and every other declaration counts against done by file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundEight } from './the-crate-split-rounds-left-round-eight.ts';
//! ```

/// Import the existing crate-source record.
use crate::source_layout_repair_placement::RepairCrateSources;
/// Import the reading refusal type.
use crate::split_printed_manifest_names_reading_error::SplitPrintedManifestNamesReadError;
/// Import the byte-test reading and its printed clauses.
use crate::split_printed_manifest_names_round_eight_byte_test_reading::{
    ByteTestReading,
    byte_test_reading_of,
    library_clause,
    published_clause,
    shared_clause,
};
/// Import the first-few helper.
use crate::split_printed_manifest_names_text_and_paths::first_few;
/// Import serialization for the captured reading record.
use serde::Serialize;
/// Import path types for the repository root.
use std::path::Path;

/// What:
///  The count one predicate read and the noun its line prints.
/// Why:
///  The command reads a zero count as a failure rather than a round that is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadReading = { readonly count: number; readonly noun: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReadReading {
    /// How many files the predicate read.
    pub count: usize,
    /// The noun written beside the count.
    pub noun: String,
}

/// What:
///  One round's answer:
///  which round,
///  what it is called,
///  whether the tree reads done,
///  how much it read and why.
/// Why:
///  The command prints this record and tests compare the printed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RoundReading = { readonly number: number; readonly round: string; readonly done: boolean; readonly read: ReadReading; readonly reason: string; readonly toolFailure?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoundReading {
    /// The round's number in the plan's order.
    pub number: u32,
    /// The branch name the line prints.
    pub round: String,
    /// Whether the tree reads the round done.
    pub done: bool,
    /// How many files the reading walked.
    pub read: ReadReading,
    /// Why the round is done or what it still counts.
    pub reason: String,
    /// A tool failure kept apart from a finding,
    /// absent when no tool failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_failure: Option<String>,
}

/// What:
///  The line round eight answers for one tree.
/// Why:
///  The reading decides done when one shared file holds the tests and no other declaration counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function roundEight({ root, sources }: { root: string; sources: CrateSources }): RoundReading
/// ```
pub fn round_eight(
    root: &Path,
    sources: &RepairCrateSources,
) -> Result<RoundReading, SplitPrintedManifestNamesReadError> {
    // What the crate's declarations are, sorted into the kinds of excuse.
    let reading: ByteTestReading = byte_test_reading_of(root, sources)?;
    // Whether every declaration is one of the three kinds and the shared home stands.
    let done: bool = reading.shared.is_some() && reading.counting.is_empty();
    // The files the declarations that count stand in, each named once.
    let mut counting_files: Vec<String> = Vec::new();
    for one in &reading.counting {
        if !counting_files.contains(&one.file) {
            counting_files.push(one.file.clone());
        }
    }
    // The clauses the line prints after the count of declarations, each refusal among them.
    let mut clauses: Vec<String> = vec![
        shared_clause(&reading),
        published_clause(&reading.published),
        library_clause(&reading.library),
    ];
    if let Some(problem) = &reading.published_problem {
        clauses.push(format!(
            "the list of published names could not be read: {problem}"
        ));
    }
    if let Some(problem) = &reading.lifted_problem {
        clauses.push(format!("the placement data could not be read: {problem}"));
    }
    // The files plural word after the counting files count.
    let files_word: &str = if counting_files.len() == 1 {
        "file"
    } else {
        "files"
    };
    // The sentence naming done or every declaration still counting.
    let reason: String = if done {
        clauses.join("; ")
    } else {
        format!(
            "{} declarations of a byte test stand in {} files; {}; {} count against done, in {} {}: {}",
            reading.declarations,
            reading.files,
            clauses.join("; "),
            reading.counting.len(),
            counting_files.len(),
            files_word,
            first_few(&counting_files)
        )
    };
    return Ok(RoundReading {
        number: 8,
        round: "split-byte-tests".to_string(),
        done,
        read: ReadReading {
            count: sources.sources.len(),
            noun: "source files".to_string(),
        },
        reason,
        tool_failure: None,
    });
}
