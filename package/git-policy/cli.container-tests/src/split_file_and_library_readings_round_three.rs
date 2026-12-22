//! What:
//!  Round three of the crate split:
//!  file-loop allow-list entries over the program crate and every standing
//!  lifted package.
//! Why:
//!  A tolerated file loop is one `file-uses` entry of a file-loop allow list,
//!  and a lift writes its package's own list beside its crate.
//!  A package that stands and owes a list that is not there is named and keeps
//!  the line not done,
//!  as does a lifted-library decision that cannot be read.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-file-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundThree, UNREAD_LOOP_BREAKS } from './the-crate-split-rounds-left-file-readings.ts';
//! ```

/// Import the package list reader and shared clauses.
use crate::split_file_and_library_readings_layout_lists::{
    entries_of_the_lists,
    file_loops_of,
    file_rule_list_of,
    lists_that_are_missing,
    lists_that_stand,
    missing_lists_said,
    package_lists_of,
};
/// Import the round refusal type.
use crate::split_file_and_library_readings_error::SplitFileAndLibraryReadingsError;
/// Import the shared reading records and constants.
use crate::split_placement_inputs::{
    FILE_RULE_ALLOW_LIST,
    ReadReading,
    ReadingContext,
    RoundReading,
    read_text,
};
/// Import the line reader and first-few formatter.
use crate::split_syntax_in_code_lines::{
    entry_lines,
    first_few,
};
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What round three's line says it did not read.
/// Why:
///  The same two lists hold `index-item` entries,
///  a different finding of the same rule that no step of the plan names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREAD_LOOP_BREAKS = 'it does not read the index-item entries of the same lists, which no step of the plan names';
/// ```
pub const UNREAD_LOOP_BREAKS: &str = "it does not read the index-item entries of the same lists, which no step of the plan names";

/// What:
///  Round three,
///  `refactor/git-policy-cli-split-loop-breaks`:
///  step three's file loops.
/// Why:
///  Done means the program's list and every standing lifted package's list
///  were read and hold no `file-uses` entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundThree({ root });
/// ```
pub fn round_three(
    root: &Path
) -> Result<RoundReading, SplitFileAndLibraryReadingsError> {
    // The repository root held in the shared reading context.
    let context = ReadingContext::new(root.to_path_buf());
    // The program's own file-loop allow list path.
    let program_list: PathBuf = context.root.join(FILE_RULE_ALLOW_LIST);
    // The program's list's whole text.
    let text: String = read_text(program_list.as_path())?;
    // The program's list's entries.
    let entries: Vec<String> = entry_lines(text.as_str());
    // The program's entries that record a file loop.
    let loops: Vec<String> = file_loops_of(entries.as_slice());
    // The file-loop lists the standing lifted packages owe.
    let package_lists = package_lists_of(root, file_rule_list_of)?;
    // The package lists that stand and were read.
    let read = lists_that_stand(package_lists.lists.as_slice());
    // The packages whose list the rule owes and no file stands at.
    let missing = lists_that_are_missing(package_lists.lists.as_slice());
    // Every entry the read package lists hold.
    let package_entries: Vec<String> = entries_of_the_lists(read.as_slice());
    // The package file loops, each named with its library.
    let mut package_loops: Vec<String> = Vec::new();
    for one in &read {
        // The entries of this package's list,
        // empty when the list holds none.
        let held: &[String] = match one.entries.as_deref() {
            Some(found) => found,
            None => &[],
        };
        for entry in file_loops_of(held) {
            package_loops.push(format!("{}: {entry}", one.library));
        }
    }
    // Every file loop the lists read tolerate.
    let every_loop: usize = loops.len() + package_loops.len();
    // The clauses of the printed reason.
    let mut said: Vec<String> = Vec::new();
    if !loops.is_empty() {
        said.push(format!(
            "{} file loops are still tolerated in {FILE_RULE_ALLOW_LIST}, of its {} entries",
            loops.len(),
            entries.len()
        ));
    } else {
        said.push(format!(
            "{FILE_RULE_ALLOW_LIST} was read and holds {} entries, none of them a file loop",
            entries.len()
        ));
    }
    if !read.is_empty() {
        // The paths of the package lists that were read.
        let mut list_paths: Vec<String> = Vec::new();
        for one in &read {
            list_paths.push(one.list.clone());
        }
        // The clause about the package loops or the absence of one.
        let loop_sentence: String = if package_loops.is_empty() {
            "none of them a file loop".to_string()
        } else {
            format!(
                "{} of them file loops: {}",
                package_loops.len(),
                first_few(package_loops.as_slice())
            )
        };
        said.push(format!(
            "the file-loop allow lists of {} lifted packages were read too: {}, holding {} entries, {loop_sentence}",
            read.len(),
            list_paths.join(", "),
            package_entries.len()
        ));
    }
    if !missing.is_empty() {
        said.push(missing_lists_said(
            missing.as_slice(),
            "file-loop allow list",
        ));
    }
    if let Some(problem) = &package_lists.problem {
        said.push(format!("no lift is known: {problem}"));
    }
    // Whether every list was read and holds no file-loop entry.
    let done: bool = every_loop == 0
        && missing.is_empty()
        && package_lists.problem.is_none();
    return Ok(RoundReading {
        number: 3,
        round: "split-loop-breaks".to_string(),
        done,
        read: ReadReading {
            count: 1 + read.len(),
            noun: "file".to_string(),
        },
        reason: format!("{}; {UNREAD_LOOP_BREAKS}", said.join("; ")),
        tool_failure: None,
    });
}
