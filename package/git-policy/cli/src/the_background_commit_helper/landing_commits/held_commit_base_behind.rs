//! What:
//!  The merge base a held commit uses for the paths it names when it was held behind earlier held commits of its branch.
//! Why:
//!  A pathspec commit records the worktree files as they stand,
//!  so a second held commit already holds the changes of the held commits before it on every path it names.
//!  Carrying it from the branch tip before both makes both sides change those lines and conflicts for ever.
//!  For each path it names,
//!  the latest earlier held commit whose tree differs from the old branch there is the base.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const base = baseTreeBehind(held, prepared, scratch); // tree id, or undefined when nothing moved
//! ```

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
    specs_of,
    tree_entries,
};
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset_paths::derived_names;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

/// What:
///  The tree to merge a held commit from on the paths it names,
///  or nothing when its old tip is the base.
/// Why:
///  Selecting the earlier held commit per path keeps the second commit's own change from looking like a change to the lines the first commit made,
///  while paths no earlier held commit touched keep the old tip as their base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = await baseTreeBehind(git, held, prepared, scratch) // string | undefined | throw
/// ```
pub(crate) fn merge_base_for(
    git: &GitContext,
    held: &Held,
    base: &str,
    prepared: &str,
    scratch: &Path,
) -> Result<String, String> {
    if base != held.old || held.behind.is_empty() {
        return Ok(base.to_string());
    }
    let names: Vec<u8> =
        match derived_names(git, held.repository.as_path(), held.old.as_str(), prepared) {
            Ok(found) => found,
            Err(code) => {
                return Err(format!(
                    "the paths the held commit {prepared} changes cannot be read ({code:?})"
                ));
            }
        };
    let changed: Vec<Vec<u8>> = names_in(names.as_slice());
    if changed.is_empty() {
        return Ok(base.to_string());
    }
    let old_entries: BTreeMap<Vec<u8>, Entry> = match tree_entries(
        git,
        held.repository.as_path(),
        held.old.as_str(),
        changed.as_slice(),
    ) {
        Ok(found) => found,
        Err(code) => {
            return Err(format!(
                "the old tree of the held commit {prepared} cannot be read ({code:?})"
            ));
        }
    };
    let mut chosen: BTreeMap<Vec<u8>, Option<Entry>> = BTreeMap::new();
    for path in &changed {
        chosen.insert(path.clone(), old_entries.get(path).cloned());
    }
    for earlier in &held.behind {
        let entries: BTreeMap<Vec<u8>, Entry> = match tree_entries(
            git,
            held.repository.as_path(),
            earlier.as_str(),
            changed.as_slice(),
        ) {
            Ok(found) => found,
            Err(code) => {
                return Err(format!(
                    "the tree of the earlier held commit {earlier} cannot be read ({code:?})"
                ));
            }
        };
        for path in &changed {
            if entries.get(path) != old_entries.get(path) {
                chosen.insert(path.clone(), entries.get(path).cloned());
            }
        }
    }
    let mut records: Vec<u8> = Vec::new();
    let mut removals: Vec<Vec<u8>> = Vec::new();
    for path in &changed {
        let old: Option<&Entry> = old_entries.get(path);
        let picked: Option<&Entry> = chosen.get(path).and_then(Option::as_ref);
        if picked == old {
            continue;
        }
        if let Some((mode, object)) = picked {
            records.extend_from_slice(format!("{mode} {object}\t").as_bytes());
            records.extend_from_slice(path.as_slice());
            records.push(0);
        } else {
            removals.push(path.clone());
        }
    }
    if records.is_empty() && removals.is_empty() {
        return Ok(base.to_string());
    }
    let index: std::path::PathBuf = scratch.join("behind-base-index");
    let read_words: Vec<OsString> = if is_zero_object(held.old.as_str()) {
        vec![OsString::from("read-tree"), OsString::from("--empty")]
    } else {
        vec![
            OsString::from("read-tree"),
            OsString::from(held.old.as_str()),
        ]
    };
    let mut read: GitRequest = GitRequest::new(held.repository.as_path(), read_words.as_slice());
    read.index = Some(index.clone());
    let read_output = match run_git(git, &read) {
        Ok(answer) => answer,
        Err(error) => return Err(git_did_not_start(error)),
    };
    if !read_output.succeeded() {
        return Err(format!(
            "the old tree of the held commit {prepared} cannot be read: {}",
            String::from_utf8_lossy(read_output.stderr.as_slice()).trim()
        ));
    }
    if !records.is_empty() {
        let mut update: GitRequest = GitRequest::new(
            held.repository.as_path(),
            &["update-index", "--add", "-z", "--index-info"],
        );
        update.index = Some(index.clone());
        update.input = Some(records);
        let output = match run_git(git, &update) {
            Ok(answer) => answer,
            Err(error) => return Err(git_did_not_start(error)),
        };
        if !output.succeeded() {
            return Err(format!(
                "the base of the held commit {prepared} cannot be written: {}",
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            ));
        }
    }
    if !removals.is_empty() {
        let specs: Vec<OsString> = specs_of(removals.as_slice());
        let mut words: Vec<&std::ffi::OsStr> = vec![
            std::ffi::OsStr::new("update-index"),
            std::ffi::OsStr::new("--force-remove"),
            std::ffi::OsStr::new("-z"),
            std::ffi::OsStr::new("--"),
        ];
        words.extend(specs.iter().map(OsString::as_os_str));
        let mut remove: GitRequest =
            GitRequest::new(held.repository.as_path(), words.as_slice()).own_pathspecs();
        remove.index = Some(index.clone());
        let output = match run_git(git, &remove) {
            Ok(answer) => answer,
            Err(error) => return Err(git_did_not_start(error)),
        };
        if !output.succeeded() {
            return Err(format!(
                "the base of the held commit {prepared} cannot be written: {}",
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            ));
        }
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
