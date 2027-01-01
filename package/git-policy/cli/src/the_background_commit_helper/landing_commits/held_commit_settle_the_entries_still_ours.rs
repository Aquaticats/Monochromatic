//! What:
//!  The batch's index entries narrowed to the paths whose index entry still holds what the commit was made from.
//! Why:
//!   A settlement installs entries under the index lock,
//!  but another command may have staged during the time the reference lock stood,
//!  so the entries the person staged stay as the person has them
//!  and only the paths untouched since the old tree are set to the new commit
//!  (`owed_index_settle_before_a_command.rs`,
//!  the repair's own rule).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { intent, skipped } = narrowToUnchanged(git, intent); // reset only paths still at the old tree entry
//! ```

use crate::what_a_landed_commit_owes_the_index::owed_index_entries::{
    Entry,
    index_entries,
    is_unmerged,
    tree_entries,
};
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset_paths::derived_names;
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset::clears_unmerged_entries;
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::names_with_unmerged;
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::unmerged_paths_of_index_file;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::collections::BTreeMap;

/// The paths the batch names,
/// derived from the two commits when the intent carries no list.
fn names_of(
    git: &GitContext,
    intent: &Intent,
    clears_unmerged: bool,
) -> Result<Vec<Vec<u8>>, FailureCode> {
    if !intent.derived {
        return Ok(intent.paths.clone());
    }
    let names: Vec<u8> = derived_names(
        git,
        intent.repository.as_path(),
        intent.old.as_str(),
        intent.new.as_str(),
    )?;
    let mut found: Vec<Vec<u8>> = Vec::new();
    for name in names.split(|byte| return *byte == 0) {
        if !name.is_empty() {
            found.push(name.to_vec());
        }
    }
    if clears_unmerged {
        let format: ObjectFormat = if intent.new.len() == 64 {
            ObjectFormat::Sha256
        } else {
            ObjectFormat::Sha1
        };
        if let Some(unmerged) = unmerged_paths_of_index_file(intent.index.as_path(), format) {
            found = names_with_unmerged(found, unmerged);
        }
    }
    return Ok(found);
}

/// What:
///  Narrows the intent's index update to the paths whose live index entry still equals the old tree's entry,
///  and names the paths it leaves alone.
/// Why:
///   An index entry another program staged since the commit was made is not the commit's to replace,
///  which is the rule the owed-index repair already keeps
///  (`owed_index_settle_before_a_command.rs`,
///  `settle_one`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [kept, skipped] = narrowToUnchanged(git, intent); // kept: intent with paths whose entry === old entry
/// ```
pub(crate) fn narrow_to_unchanged(
    git: &GitContext,
    intent: &Intent,
) -> Result<(Intent, Vec<Vec<u8>>), FailureCode> {
    let clears_unmerged: bool =
        clears_unmerged_entries(intent.cleanup.is_some(), intent.git_dir.as_path());
    let names: Vec<Vec<u8>> = names_of(git, intent, clears_unmerged)?;
    let old_entries: BTreeMap<Vec<u8>, Entry> = tree_entries(
        git,
        intent.repository.as_path(),
        intent.old.as_str(),
        names.as_slice(),
    )?;
    let live_entries: BTreeMap<Vec<u8>, Entry> = index_entries(
        git,
        intent.repository.as_path(),
        intent.index.as_path(),
        names.as_slice(),
    )?;
    let mut kept: Vec<Vec<u8>> = Vec::new();
    let mut skipped: Vec<Vec<u8>> = Vec::new();
    for name in &names {
        if live_entries.get(name) == old_entries.get(name)
            || (clears_unmerged && is_unmerged(live_entries.get(name)))
        {
            kept.push(name.clone());
        } else {
            skipped.push(name.clone());
        }
    }
    let mut narrowed: Intent = intent.clone();
    narrowed.paths = kept;
    narrowed.derived = false;
    return Ok((narrowed, skipped));
}

/// The skipped paths joined for one log line,
/// as text with replacement characters for bytes that are not text.
pub(crate) fn paths_named(paths: &[Vec<u8>]) -> String {
    let mut named: Vec<String> = Vec::new();
    for path in paths {
        named.push(String::from_utf8_lossy(path.as_slice()).into_owned());
    }
    return named.join(", ");
}
