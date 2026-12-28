//! What:
//!  The merge base a held commit uses for the paths it names when it was held behind earlier held commits of its branch.
//! Why:
//!  A pathspec commit records the worktree files as they stand,
//!  so a second held commit read after the earlier one already holds its change on every path it names.
//!  Carrying it from the branch tip before both makes both sides change those lines and conflicts for ever.
//!  For each path it names that no earlier commit of the same batch changed,
//!  the latest earlier held commit read before this one and whose tree differs from the old branch there is the base.
//!  A path whose bytes equal the old branch appears in no difference,
//!  so the exact names the command asked the commit to record are passed in beside the difference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const base = mergeBaseFor(held, base, prepared, namedPaths, memberPaths, capture, scratch); // tree id
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::empty_tree::{
    SHA1_EMPTY_TREE,
    SHA256_EMPTY_TREE,
};
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::is_zero_object;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::{
    Entry,
    names_in,
    tree_entries,
};
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset_paths::derived_names;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::ffi::OsString;
use std::path::Path;

/// What:
///  The name to compare and merge from for a branch value:
///  the value itself,
///  or the empty tree for a branch that had no commit.
/// Why:
///  Git compares and merges trees and knows none by the all-zero name,
///  and the branch as it is now is no base for a commit made before it had one:
///  every file that commit does not name would look like a file it removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treeOrEmpty = (value: string): string => isZero(value) ? EMPTY_TREE[value.length === 64 ? 'sha256' : 'sha1'] : value;
/// ```
fn the_tree_or_the_empty_one(value: &str) -> &str {
    if !is_zero_object(value) {
        return value;
    }
    if value.len() == SHA256_EMPTY_TREE.len() {
        return SHA256_EMPTY_TREE;
    }
    return SHA1_EMPTY_TREE;
}

/// What:
///  The tree to merge a held commit from on the paths it names,
///  or `base` when its own tree is the base.
/// Why:
///  Selecting the earlier held commit per path keeps the later commit's own change from looking like a change to the lines
///  an earlier commit made,
///  and reading only earlier commits whose capture time is older than this one keeps a commit that
///  was read before the earlier one from taking that earlier change back in silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = await mergeBaseFor(git, held, base, prepared, memberPaths, capture, scratch)
/// ```
pub(crate) fn merge_base_for(
    git: &GitContext,
    held: &Held,
    base: &str,
    prepared: &str,
    named_paths: &[Vec<u8>],
    member_paths: &mut BTreeSet<Vec<u8>>,
    capture: u64,
    scratch: &Path,
) -> Result<String, String> {
    let base_tree: &str = the_tree_or_the_empty_one(base);
    let old_tree: &str = the_tree_or_the_empty_one(held.old.as_str());
    let names: Vec<u8> = match derived_names(git, held.repository.as_path(), base_tree, prepared) {
        Ok(found) => found,
        Err(code) => {
            return Err(format!(
                "the paths the held commit {prepared} changes cannot be read ({code:?})"
            ));
        }
    };
    let all_changed: Vec<Vec<u8>> = names_in(names.as_slice());
    let mut target: Vec<Vec<u8>> = Vec::new();
    let mut seen: BTreeSet<Vec<u8>> = BTreeSet::new();
    for path in &all_changed {
        if !member_paths.contains(path) && seen.insert(path.clone()) {
            target.push(path.clone());
        }
    }
    // A path the command asked its commit to record is part of the base even when its tree equals the old branch there:
    //  a take-back of an earlier held commit's change has no difference from the old branch to name it.
    for path in named_paths {
        if !member_paths.contains(path) && seen.insert(path.clone()) {
            target.push(path.clone());
        }
    }
    for path in &all_changed {
        member_paths.insert(path.clone());
    }
    for path in named_paths {
        member_paths.insert(path.clone());
    }
    if target.is_empty() || held.behind.is_empty() || capture == 0 {
        return Ok(base_tree.to_string());
    }
    let old_entries: BTreeMap<Vec<u8>, Entry> =
        match tree_entries(git, held.repository.as_path(), old_tree, target.as_slice()) {
            Ok(found) => found,
            Err(code) => {
                return Err(format!(
                    "the old tree of the held commit {prepared} cannot be read ({code:?})"
                ));
            }
        };
    let mut chosen: BTreeMap<Vec<u8>, Option<Entry>> = BTreeMap::new();
    for path in &target {
        chosen.insert(path.clone(), old_entries.get(path).cloned());
    }
    for (position, earlier) in held.behind.iter().enumerate() {
        let earlier_capture: u64 = held.behind_captures.get(position).copied().unwrap_or(0);
        if earlier_capture == 0 || capture <= earlier_capture {
            continue;
        }
        let entries: BTreeMap<Vec<u8>, Entry> = match tree_entries(
            git,
            held.repository.as_path(),
            earlier.as_str(),
            target.as_slice(),
        ) {
            Ok(found) => found,
            Err(code) => {
                return Err(format!(
                    "the tree of the earlier held commit {earlier} cannot be read ({code:?})"
                ));
            }
        };
        for path in &target {
            if entries.get(path) != old_entries.get(path) {
                chosen.insert(path.clone(), entries.get(path).cloned());
            }
        }
    }
    let width: usize = if base.len() == 64 || held.old.len() == 64 {
        64
    } else {
        40
    };
    let zero: String = "0".repeat(width);
    let mut records: Vec<u8> = Vec::new();
    for path in &target {
        let old: Option<&Entry> = old_entries.get(path);
        let picked: Option<&Entry> = chosen.get(path).and_then(Option::as_ref);
        if picked == old {
            continue;
        }
        match picked {
            Some((mode, object)) => {
                records.extend_from_slice(format!("{mode} {object}\t").as_bytes());
            }
            None => {
                records.extend_from_slice(format!("0 {zero}\t").as_bytes());
            }
        }
        records.extend_from_slice(path.as_slice());
        records.push(0);
    }
    if records.is_empty() {
        return Ok(base_tree.to_string());
    }
    let index: std::path::PathBuf = scratch.join("behind-base-index");
    let read_words: Vec<OsString> = if is_zero_object(base) {
        vec![OsString::from("read-tree"), OsString::from("--empty")]
    } else {
        vec![OsString::from("read-tree"), OsString::from(base)]
    };
    let mut read: GitRequest = GitRequest::new(held.repository.as_path(), read_words.as_slice());
    read.index = Some(index.clone());
    let read_output = match run_git(git, &read) {
        Ok(answer) => answer,
        Err(error) => return Err(git_did_not_start(error)),
    };
    if !read_output.succeeded() {
        return Err(format!(
            "the base tree of the held commit {prepared} cannot be read: {}",
            String::from_utf8_lossy(read_output.stderr.as_slice()).trim()
        ));
    }
    let mut update: GitRequest = GitRequest::new(
        held.repository.as_path(),
        &["update-index", "--add", "-z", "--index-info"],
    );
    update.index = Some(index.clone());
    update.input = Some(records);
    let update_output = match run_git(git, &update) {
        Ok(answer) => answer,
        Err(error) => return Err(git_did_not_start(error)),
    };
    if !update_output.succeeded() {
        return Err(format!(
            "the base of the held commit {prepared} cannot be written: {}",
            String::from_utf8_lossy(update_output.stderr.as_slice()).trim()
        ));
    }
    let mut write: GitRequest = GitRequest::new(held.repository.as_path(), &["write-tree"]);
    write.index = Some(index);
    let output = match run_git(git, &write) {
        Ok(answer) => answer,
        Err(error) => return Err(git_did_not_start(error)),
    };
    if !output.succeeded() {
        return Err(format!(
            "the base tree of the held commit {prepared} cannot be written: {}",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    return Ok(String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string());
}

/// One sentence saying Git could not be started,
/// for a failed child.
fn git_did_not_start(error: std::io::Error) -> String {
    return format!("Git could not be started ({error})");
}
