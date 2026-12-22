//! What:
//!  Round nine of the crate split:
//!  folder-rule allow-list entries over the program crate and every standing
//!  lifted package.
//! Why:
//!  The plan's measure is that no entry is left in the program's list or in
//!  the list of any lifted package whose manifest stands,
//!  and a package that owes a list that is not there is named.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-file-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundNine, UNREAD_FOLDER_LISTS } from './the-crate-split-rounds-left-file-readings.ts';
//! ```

/// Import the package list reader and shared clauses.
use crate::split_file_and_library_readings_layout_lists::{
    entries_of_the_lists,
    folder_rule_list_of,
    lists_that_are_missing,
    lists_that_stand,
    missing_lists_said,
    package_lists_of,
};
/// Import the round refusal type.
use crate::split_file_and_library_readings_error::SplitFileAndLibraryReadingsError;
/// Import the shared reading records and constants.
use crate::split_placement_inputs::{
    FOLDER_RULE_ALLOW_LIST,
    ReadReading,
    ReadingContext,
    RoundReading,
    read_text,
};
/// Import the line reader.
use crate::split_syntax_in_code_lines::entry_lines;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What round nine's line says it did not read.
/// Why:
///  The folder rule reads the folders' file lists,
///  the `uses/` links and the group summaries themselves,
///  while this line reads the allow lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREAD_FOLDER_LISTS = "it reads the allow lists and not the folders' file lists, the uses/ links and the group summaries themselves, which the folder rule reports";
/// ```
pub const UNREAD_FOLDER_LISTS: &str = "it reads the allow lists and not the folders' file lists, the uses/ links and the group summaries themselves, which the folder rule reports";

/// What:
///  Round nine,
///  `refactor/git-policy-cli-split-folder-lists-and-links`:
///  the rest of step eight.
/// Why:
///  Done means the program's list and every standing lifted package's list
///  were read and hold no entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundNine({ root });
/// ```
pub fn round_nine(
    root: &Path
) -> Result<RoundReading, SplitFileAndLibraryReadingsError> {
    // The repository root held in the shared reading context.
    let context = ReadingContext::new(root.to_path_buf());
    // The program's own folder-rule allow list path.
    let program_list: PathBuf = context.root.join(FOLDER_RULE_ALLOW_LIST);
    // The program's list's whole text.
    let text: String = read_text(program_list.as_path())?;
    // The program's list's entries.
    let entries: Vec<String> = entry_lines(text.as_str());
    // The folder-rule lists the standing lifted packages owe.
    let package_lists = package_lists_of(root, folder_rule_list_of)?;
    // The package lists that stand and were read.
    let read = lists_that_stand(package_lists.lists.as_slice());
    // The packages whose list the rule owes and no file stands at.
    let missing = lists_that_are_missing(package_lists.lists.as_slice());
    // Every entry the read package lists hold.
    let package_entries: Vec<String> = entries_of_the_lists(read.as_slice());
    // Every finding the lists read tolerate.
    let every_finding: usize = entries.len() + package_entries.len();
    // The clauses of the printed reason.
    let mut said: Vec<String> = Vec::new();
    if entries.is_empty() {
        said.push(format!("no line is left in {FOLDER_RULE_ALLOW_LIST}"));
    } else {
        said.push(format!(
            "{} findings are still tolerated in {FOLDER_RULE_ALLOW_LIST}",
            entries.len()
        ));
    }
    if !read.is_empty() {
        // The paths of the package lists that were read.
        let mut list_paths: Vec<String> = Vec::new();
        for one in &read {
            list_paths.push(one.list.clone());
        }
        said.push(format!(
            "the folder-rule allow lists of {} lifted packages were read too: {}, holding {} findings",
            read.len(),
            list_paths.join(", "),
            package_entries.len()
        ));
    }
    if !missing.is_empty() {
        said.push(missing_lists_said(
            missing.as_slice(),
            "folder-rule allow list",
        ));
    }
    if let Some(problem) = &package_lists.problem {
        said.push(format!("no lift is known: {problem}"));
    }
    // Whether every list was read and holds no entry.
    let done: bool = every_finding == 0
        && missing.is_empty()
        && package_lists.problem.is_none();
    return Ok(RoundReading {
        number: 9,
        round: "split-folder-lists-and-links".to_string(),
        done,
        read: ReadReading {
            count: 1 + read.len(),
            noun: "file".to_string(),
        },
        reason: format!("{}; {UNREAD_FOLDER_LISTS}", said.join("; ")),
        tool_failure: None,
    });
}
