//! What:
//!  Real Git run on a worktree with a named Git directory and index,
//!  and the listings and entries a stopped merge beside staged files is put together from.
//! Why:
//!  The same reads and writes are made while the merge is made and when a later command finishes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const place = { context, gitDir, root }; place.run(gitDir, index, args);
//! ```

/// The commands an index is read and written with.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// One run of real Git.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The fields of a `-z` listing are cut at this byte.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
/// The stop a test places between two steps.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
/// The paths a set of entries names,
/// looked up without a walk of the list.
use std::collections::HashSet;
/// Owned and borrowed operating-system text.
use std::ffi::{
    OsString,
};
/// A path's own bytes.
/// Owned and borrowed filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What an install or a recovery needs to know of the worktree.
pub(crate) struct Place {
    pub(crate) context: GitContext,
    pub(crate) git_dir: PathBuf,
    pub(crate) root: PathBuf,
}

impl Place {
    /// Run real Git on the worktree with the private or the real Git directory,
    /// from the top folder,
    /// so every listed path is relative to it.
    pub(crate) fn run(
        &self,
        git_dir: &Path,
        index: Option<&Path>,
        arguments: &[&str],
        input: Option<Vec<u8>>,
    ) -> Result<GitOutput, String> {
        let mut named: OsString = OsString::from("--git-dir=");
        named.push(git_dir);
        let mut tree: OsString = OsString::from("--work-tree=");
        tree.push(&self.root);
        let mut request: GitRequest = GitRequest::new(self.root.as_path(), arguments);
        request.repository_selection = vec![named, tree];
        request.index = index.map(Path::to_path_buf);
        request.input = input;
        return match run_git(&self.context, &request) {
            Ok(output) => Ok(output),
            Err(error) => Err(format!(
                "git {} could not start: {error}",
                arguments.join(" ")
            )),
        };
    }

    /// The same,
    /// where a failure of Git is a failure of the step.
    pub(crate) fn output(
        &self,
        git_dir: &Path,
        index: Option<&Path>,
        arguments: &[&str],
        input: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, String> {
        let output: GitOutput = self.run(git_dir, index, arguments, input)?;
        if !output.succeeded() {
            return Err(format!(
                "git {} failed: {}",
                arguments.join(" "),
                output.error_text()
            ));
        }
        return Ok(output.stdout);
    }

    /// The paths an index holds differently from `commit`,
    /// unmerged ones included,
    /// and files only announced with `git add --intent-to-add`.
    pub(crate) fn differing(
        &self,
        index: &Path,
        commit: &str,
    ) -> Result<Vec<Vec<u8>>, String> {
        let listed: Vec<u8> = self.output(
            self.git_dir.as_path(),
            Some(index),
            &[
                "diff-index",
                "--cached",
                "--name-only",
                "-z",
                "--no-renames",
                "--ita-visible-in-index",
                commit,
            ],
            None,
        )?;
        return Ok(fields(listed.as_slice()));
    }

    /// Set the entries of `paths` in `index` to those `records` name:
    /// each path is removed first,
    /// then every record of it is added.
    pub(crate) fn set_entries(
        &self,
        index: &Path,
        zero: &str,
        paths: &[Vec<u8>],
        records: &[(Vec<u8>, Vec<u8>)],
    ) -> Result<(), String> {
        let mut named: HashSet<&[u8]> = HashSet::new();
        let mut input: Vec<u8> = Vec::new();
        for path in paths {
            named.insert(path.as_slice());
            input.extend_from_slice(format!("0 {zero}\t").as_bytes());
            input.extend_from_slice(path.as_slice());
            input.push(0);
        }
        for (path, entry) in records {
            if named.contains(path.as_slice()) {
                input.extend_from_slice(entry.as_slice());
                input.push(b'\t');
                input.extend_from_slice(path.as_slice());
                input.push(0);
            }
        }
        self.output(
            self.git_dir.as_path(),
            Some(index),
            &["update-index", "-z", "--index-info"],
            Some(input),
        )?;
        return Ok(());
    }
}

/// A failed step as the sentence a person reads:
/// what could not be done,
/// then why.
pub(crate) fn told<T, E: std::fmt::Display>(
    result: Result<T, E>,
    what: &str,
) -> Result<T, String> {
    return match result {
        Ok(value) => Ok(value),
        Err(error) => Err(format!("{what}: {error}")),
    };
}

/// The byte between a record's fields and its path.
fn is_a_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// The non-empty fields of a `-z` listing.
pub(crate) fn fields(listed: &[u8]) -> Vec<Vec<u8>> {
    let mut found: Vec<Vec<u8>> = Vec::new();
    for field in listed.split(is_nul_byte) {
        if !field.is_empty() {
            found.push(field.to_vec());
        }
    }
    return found;
}

/// Every record of `git ls-files --stage -z` or `git ls-tree -r -z`,
/// as the path and what stands before its tab.
pub(crate) fn records(listed: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut found: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for field in fields(listed) {
        if let Some(tab) = field.iter().position(is_a_tab) {
            found.push((field[tab + 1..].to_vec(), field[..tab].to_vec()));
        }
    }
    return found;
}

/// The object id of all zeros,
/// which `update-index --index-info` reads as "remove this path".
pub(crate) fn zero_of(head: &str) -> String {
    return "0".repeat(head.len());
}

/// Copy the worktree's index to `to` as one self-contained file.
pub(crate) fn copy_the_index(
    place: &Place,
    to: &Path,
) -> Result<(), String> {
    let _copied = told(
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::copy_file_bytes_by_reading_and_writing(
            place.git_dir.join("index").as_path(),
            to,
        ),
        "the index could not be copied",
    )?;
    // A split index names a shared file that only its own Git directory holds.
    place.output(
        place.git_dir.as_path(),
        Some(to),
        &["update-index", "--no-split-index"],
        None,
    )?;
    return Ok(());
}

/// A stop a test placed here.
pub(crate) fn reach(phase: Phase) -> Result<(), String> {
    return told(
        reach_transaction_phase(phase, None),
        "a control's stop failed",
    );
}

/// The byte between a tree record's words.
fn is_a_space(byte: &u8) -> bool {
    return *byte == b' ';
}

/// What:
///  The captured work with every layer equal to an old or new head entry removed,
///  an absent layer counting as equal only when a listing has no entry at that path,
///  in one pass over each listing and one map lookup per listing entry.
/// Why:
///  A repository has many more entries than a capture has paths,
///  so looking through every entry for each captured path is quadratic work.
///  A deletion is carried as an absent layer,
///  so an absent layer that differs from a commit is the person's work to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureWithoutEntries = (capture, oldListing, headListing) => { const byPath = new Map(capture.paths.map((p, i) => [p.path, i])); const listed = [[false, false]]; for (const entry of records(oldListing).concat(records(headListing))) { const at = byPath.get(entry.path); if (at !== undefined) { markListed(entry, listed[at]); matchLayers(capture.paths[at], entry); } } return capture.paths.filter((p, at) => !(matchesAbsent(p, listed[at]) && matchesPresent(p, at))); };
/// ```
pub(crate) fn capture_without_entries(
    capture: &crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture,
    old_listing: &[u8],
    head_listing: &[u8],
) -> Option<crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture>{
    let mut by_path: std::collections::HashMap<&[u8], usize> = std::collections::HashMap::new();
    for (at, path) in capture.paths.iter().enumerate() {
        by_path.insert(path.path.as_slice(), at);
    }
    let mut worktree_matches: Vec<bool> = vec![false; capture.paths.len()];
    let mut index_matches: Vec<bool> = vec![false; capture.paths.len()];
    // What: whether the old listing and the head listing name each captured path at all.
    // Why:  an absent captured layer is equal to a commit only when that commit has no entry there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldListed = new Array(capture.paths.length).fill(false);
    // const headListed = new Array(capture.paths.length).fill(false);
    // ```
    let mut old_listed: Vec<bool> = vec![false; capture.paths.len()];
    let mut head_listed: Vec<bool> = vec![false; capture.paths.len()];
    for (listing, listed) in [
        (old_listing, &mut old_listed),
        (head_listing, &mut head_listed),
    ] {
        for (path, before) in crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::records(listing) {
            #[cfg(test)]
            {
                CAPTURE_LOOKUPS
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
            let Some(at): Option<&usize> = by_path.get(path.as_slice()) else {
                continue;
            };
            // What: mark this captured path as named by the listing being read.
            // Why:  a listing that names no entry at the path marks it absent, which is compared after both listings are read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // listed[*at] = true;
            // ```
            listed[*at] = true;
            let mut words = before.split(is_a_space);
            let Some(mode): Option<&[u8]> = words.next() else {
                continue;
            };
            let Some(_kind): Option<&[u8]> = words.next() else {
                continue;
            };
            let Some(oid): Option<&[u8]> = words.next() else {
                continue;
            };
            let captured = &capture.paths[*at];
            if let Some(file) = &captured.worktree
                && file.mode.as_bytes() == mode
                && file.blob.as_bytes() == oid
            {
                worktree_matches[*at] = true;
            }
            if let Some(entry) = &captured.index
                && entry.mode.as_bytes() == mode
                && entry.oid.as_bytes() == oid
            {
                index_matches[*at] = true;
            }
        }
    }
    // What: whether an absent layer matches a listing because that listing has no entry at this path.
    // Why:  a deletion already held by a commit is not the person's work to carry onto it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absentMatches = !(oldListed[at] && headListed[at]);
    // ```
    let mut paths = Vec::new();
    for (at, captured) in capture.paths.iter().enumerate() {
        let absent_matches: bool = !(old_listed[at] && head_listed[at]);
        if captured.worktree.is_none() && absent_matches {
            worktree_matches[at] = true;
        }
        if captured.index.is_none() && absent_matches {
            index_matches[at] = true;
        }
        if worktree_matches[at] && index_matches[at] {
            continue;
        }
        let worktree = if worktree_matches[at] {
            None
        } else {
            captured.worktree.clone()
        };
        let index = if index_matches[at] {
            None
        } else {
            captured.index.clone()
        };
        paths.push(crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::CapturedPath {
            path: captured.path.clone(),
            worktree,
            index,
        });
    }
    if paths.is_empty() {
        return None;
    }
    return Some(crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture {
        commit: capture.commit.clone(),
        reference: capture.reference.clone(),
        paths,
    });
}

/// How many listing entries the capture filter looked up in the test build.
#[cfg(test)]
pub(crate) static CAPTURE_LOOKUPS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);
