//! What:
//!  The listings the rerere abort comparison reads:
//!  the unmerged paths of the operation,
//!  the conflict ids Git recorded in `MERGE_RR`,
//!  and the recorded cache entries those ids name.
//! Why:
//!  The comparison itself stays under the line bound by keeping its file and cache reads here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const unmerged = unmergedPaths(facts);
//! const mapping = mergeRrMapping(privateGit);
//! ```

use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    copy_file_bytes_by_reading_and_writing,
    read_plain_file,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Whether one byte is the tab that ends the header of a `-z` index field.
fn is_a_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// The conflict paths the index holds unmerged,
/// each once.
pub(super) fn unmerged_paths(facts: &mut GitFacts) -> Option<Vec<Vec<u8>>> {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    for token in [
        "--no-optional-locks",
        "ls-files",
        "--unmerged",
        "--full-name",
        "-z",
    ] {
        arguments.push(OsString::from(token));
    }
    let answer: MetadataOutput = facts
        .query(arguments, "the unmerged paths of this operation")
        .ok()?;
    if !answer.success {
        return None;
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for field in answer.stdout.split(is_nul_byte) {
        let Some(tab) = field.iter().position(is_a_tab) else {
            continue;
        };
        let path: Vec<u8> = field[tab + 1..].to_vec();
        if !path.is_empty() && !paths.contains(&path) {
            paths.push(path);
        }
    }
    return Some(paths);
}

/// The mapping `MERGE_RR` holds from conflict id to path.
pub(super) fn merge_rr_mapping(private_git: &Path) -> Option<Vec<(String, Vec<u8>)>> {
    let bytes: Vec<u8> =
        read_plain_file(private_git.join("MERGE_RR").as_path(), SMALL_FILE_LIMIT).ok()?;
    let mut mapping: Vec<(String, Vec<u8>)> = Vec::new();
    for field in bytes.split(is_nul_byte) {
        if field.is_empty() {
            continue;
        }
        let Some(tab) = field.iter().position(is_a_tab) else {
            continue;
        };
        let id: String = String::from_utf8_lossy(&field[..tab]).into_owned();
        mapping.push((id, field[tab + 1..].to_vec()));
    }
    return Some(mapping);
}

/// The real rr-cache entry directory whose name is the hash part of one conflict id.
pub(super) fn real_cache_entry(
    real_cache: &Path,
    id: &str,
) -> Option<PathBuf> {
    let base: &str = id.split('.').next()?;
    let entry: PathBuf = real_cache.join(base);
    if entry.is_dir() {
        return Some(entry);
    }
    return None;
}

/// Copy every plain file of one rr-cache entry directory into the private cache.
pub(super) fn copy_cache_entry(
    source: &Path,
    destination: &Path,
) -> Option<()> {
    let listing = std::fs::read_dir(source).ok()?;
    for entry in listing.flatten() {
        let path: PathBuf = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name();
        copy_file_bytes_by_reading_and_writing(path.as_path(), destination.join(name).as_path())
            .ok()?;
    }
    return Some(());
}
