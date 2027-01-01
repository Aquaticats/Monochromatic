//! What:
//!  The exact path names an explicit-path selection asked this commit to record,
//!  as paths Git records from the top of the repository.
//! Why:
//!  A path the person named whose bytes equal the base appears in no change list,
//!  yet a held replay needs its name to apply a take-back of an earlier held commit's change there.
//!  The name must be what Git records whatever the person typed,
//!  an absolute path,
//!  a path climbing with `..`,
//!  or a path reached through a linked folder,
//!  and a name that cannot be brought into that form travels not at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const namedPathsOfSelection = (context, cwd, selection) => selection.mode === 'explicit-path' ? exactNamedPaths(items) : [];
//! ```

/// The commit selection's own shape.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
/// The same spelling check the preparation's staging uses.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_element_words::{
    excludes_paths,
    names_one_file,
    pattern_characters_are_literal,
};
/// The selection's elements,
/// from the command line or a pathspec file.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_selection::{
    Selected,
    selection_items,
};
/// The repository layout and the directory the command's pathspecs are read from.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_entries_at_named_paths::layout_and_base;
/// The commit selection mode.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
/// The plain-path check and the request's path-count ceiling.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    MAX_CHANGES,
    is_plain_path,
};
/// The Git context a preparation runs in.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// `Path` and `PathBuf` are borrowed and owned file-system paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The exact path names an explicit-path selection asked this commit to record,
///  at repository-relative paths.
/// Why:
///  A path the person named whose bytes equal the base appears in no change list,
///  yet a held replay needs its name to apply a take-back of an earlier held commit's change there.
///  Only exact file names are returned:
///  a directory or pattern stays Git's to resolve and keeps today's behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedPathsOfSelection = (context, cwd, selection) => selection.mode === 'explicit-path' ? exactNamedPaths(items) : [];
/// ```
pub(crate) fn named_paths_of_selection(
    context: &GitContext,
    cwd: &Path,
    selection: &IndexSelection<'_>,
) -> Vec<Vec<u8>> {
    if selection.mode != TransactionMode::ExplicitPath {
        return Vec::new();
    }
    let Selected::Items(items) = selection_items(selection) else {
        return Vec::new();
    };
    for item in &items {
        if excludes_paths(item.as_os_str()) {
            return Vec::new();
        }
    }
    let Some((layout, base)) = layout_and_base(context, cwd) else {
        return Vec::new();
    };
    let Ok(root) = std::fs::canonicalize(layout.worktree_root.as_path()) else {
        return Vec::new();
    };
    let literal: bool = pattern_characters_are_literal(context);
    let mut named: Vec<Vec<u8>> = Vec::new();
    for item in &items {
        if !names_one_file(base.as_path(), item.as_os_str(), literal) {
            continue;
        }
        let target: PathBuf = base.join(item);
        let Some(parent) = target.parent() else {
            continue;
        };
        let Some(name) = target.file_name() else {
            continue;
        };
        let Ok(real_parent) = std::fs::canonicalize(parent) else {
            continue;
        };
        let Ok(relative_parent) = real_parent.strip_prefix(root.as_path()) else {
            continue;
        };
        let relative: PathBuf = relative_parent.join(name);
        if !is_plain_path(relative.as_path()) {
            continue;
        }
        let bytes: Vec<u8> = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(relative.as_path()).to_vec();
        if !named.contains(&bytes) {
            named.push(bytes);
        }
    }
    if named.len() > MAX_CHANGES {
        return Vec::new();
    }
    return named;
}
