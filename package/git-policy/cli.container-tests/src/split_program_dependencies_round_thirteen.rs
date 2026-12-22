//! What:
//!  Round thirteen of the crate split:
//!  what step 11 keeps in the program's manifest and what it loses.
//! Why:
//!  The program crate is what is left,
//!  so its manifest keeps the binary,
//!  a test target,
//!  the binstall metadata and the release profile,
//!  holds a line for every lifted library a file of the program names,
//!  holds no line for a crate a lifted library took and no held program file
//!  writes,
//!  and every lifted library stands as a package of its own.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundThirteen } from './the-crate-split-rounds-left-round-thirteen.ts';
//! ```

/// Import the existing lifted package manifest path helper.
use crate::split_lifted_crate_names_library_names::library_manifest_path_of;
/// Import the lifted libraries decision reader and record.
use crate::split_lifted_crate_names_lifted_libraries::{
    LiftedLibrariesReading,
    lifted_libraries_reading_of,
};
/// Import the shared reading records,
/// constants and file readers.
use crate::split_placement_inputs::{
    CrateSources,
    PROGRAM_MANIFEST,
    ReadReading,
    ReadingContext,
    RoundReading,
    manifest_stands,
    read_text,
};
/// Import the program dependency lines reader and its records.
use crate::split_program_dependencies_program_keeps::dependency_lines_the_program_keeps;
/// Import the refusal type.
use crate::split_program_dependencies_error::SplitProgramDependenciesError;
/// Import the returned line records.
use crate::split_program_dependencies_types::{
    DependencyLineOwed,
    DependencyLineToLose,
};
/// Import owned path types for the manifest path.
use std::path::PathBuf;

// The sections step 11 keeps in the program's manifest.
const KEPT_SECTIONS: [&str; 4] = [
    "[[bin]]",
    "[[test]]",
    "[package.metadata.binstall]",
    "[profile.release]",
];

// What every run ends with about what it did not read.
const UNREAD_LEFTOVERS: &str = "it does not read that the test target it finds is the one the built program's tests run in, nor what the sections it finds hold";

// How many files name a library's crate,
// in words a reader is not left counting.
fn files_of_the_program_saying(count: usize) -> String {
    if count == 1 {
        return "1 file of the program names it".to_string();
    }
    return format!("{count} files of the program name it");
}

// One dependency line that must go,
// said as the printed reason writes it.
fn line_to_lose_sentence_of(to_lose: &DependencyLineToLose) -> String {
    if to_lose.named_library.is_some() {
        return format!(
            "still names {}, which no file of the program names",
            to_lose.crate_name
        );
    }
    return format!(
        "still names {}, which {} took: no file the program crate holds names it",
        to_lose.crate_name,
        to_lose.took_by.join(", ")
    );
}

// What one run found,
// as one sentence before the unread sentence is appended.
fn found_of(
    missing: &[String],
    owed: &[DependencyLineOwed],
    to_lose: &[DependencyLineToLose],
    standing: usize,
    libraries: usize,
    program_files: usize,
    library_files: usize,
) -> String {
    if !missing.is_empty() {
        return format!(
            "{PROGRAM_MANIFEST} no longer holds {}",
            missing.join(", ")
        );
    }
    if !owed.is_empty() {
        let mut clauses: Vec<String> = Vec::new();
        for one in owed {
            clauses.push(format!(
                "{PROGRAM_MANIFEST} holds no line for {}, which {}",
                one.crate_name,
                files_of_the_program_saying(one.files.len())
            ));
        }
        return clauses.join("; ");
    }
    if !to_lose.is_empty() {
        let mut clauses: Vec<String> = Vec::new();
        for one in to_lose {
            clauses.push(line_to_lose_sentence_of(one));
        }
        return format!("{PROGRAM_MANIFEST} {}", clauses.join("; "));
    }
    if standing < libraries {
        return format!(
            "only {standing} of {libraries} libraries stand, so a manifest with no line for a crate a library took proves nothing"
        );
    }
    return format!(
        "{PROGRAM_MANIFEST} keeps its binary, its test target, the binstall metadata and its release profile, holds a line for every library one of the {program_files} files the placing gives the program names, and holds no line for a crate one of the {library_files} files the lifted packages hold names"
    );
}

/// What:
///  Round thirteen,
///  `refactor/git-policy-cli-split-program-leftovers`:
///  step 11,
///  the program crate as what is left.
/// Why:
///  Done means the manifest keeps each kept section,
///  holds every owed library line,
///  holds no line a library took away,
///  and every lifted library stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundThirteen({ root, sources });
/// ```
pub fn round_thirteen(
    context: &ReadingContext,
    sources: Option<&CrateSources>,
) -> Result<RoundReading, SplitProgramDependenciesError> {
    // The program's own manifest text.
    let manifest_path: PathBuf = context.root.join(PROGRAM_MANIFEST);
    let manifest: String = read_text(manifest_path.as_path())?;
    // The plan's lifted libraries list and its refusal when none could be read.
    let decision: LiftedLibrariesReading =
        lifted_libraries_reading_of(context.root.as_path());
    let LiftedLibrariesReading {
        lifted: libraries,
        folded,
        problem: decision_problem,
    } = decision;
    if let Some(problem) = decision_problem {
        return Ok(RoundReading {
            number: 13,
            round: "split-program-leftovers".to_string(),
            done: false,
            read: ReadReading {
                count: 1,
                noun: "entry".to_string(),
            },
            reason: format!(
                "no lift is known, so an empty dependency list proves nothing: {problem}"
            ),
            tool_failure: None,
        });
    }
    // The kept sections the manifest no longer holds.
    let mut missing: Vec<String> = Vec::new();
    for section in KEPT_SECTIONS {
        if !manifest.contains(section) {
            missing.push(section.to_string());
        }
    }
    // How many lifted libraries stand as packages of their own.
    let mut standing: usize = 0;
    for library in &libraries {
        let path: PathBuf =
            library_manifest_path_of(context.root.as_path(), library.as_str());
        if manifest_stands(path.as_path())? {
            standing += 1;
        }
    }
    // The lines the manifest owes and the lines it must lose.
    let lines = dependency_lines_the_program_keeps(
        context,
        libraries.as_slice(),
        folded.as_slice(),
        sources,
    )?;
    // Whether every kept section,
    // line and standing library holds.
    let done: bool = missing.is_empty()
        && lines.owed.is_empty()
        && lines.to_lose.is_empty()
        && !libraries.is_empty()
        && standing == libraries.len();
    // The sentence naming done or every finding.
    let found: String = found_of(
        missing.as_slice(),
        lines.owed.as_slice(),
        lines.to_lose.as_slice(),
        standing,
        libraries.len(),
        lines.program_files,
        lines.library_files,
    );
    return Ok(RoundReading {
        number: 13,
        round: "split-program-leftovers".to_string(),
        done,
        read: ReadReading {
            count: 1 + libraries.len(),
            noun: "entries".to_string(),
        },
        reason: format!("{found}; {UNREAD_LEFTOVERS}"),
        tool_failure: None,
    });
}
