//! What:
//!  What the word-level second pass watches:
//!  the paths an operation had already left unmerged when it started,
//!  and the conflicts the index now holds for the paths that operation created.
//! Why:
//!  Only a conflict its own command created is the pass's to resolve,
//!  so the pass reads the index before the command runs and again after it,
//!  and an index the readers cannot take in process leaves the pass off for that run:
//!  it never guesses.
//!  The index is a plain file read to a bound,
//!  never a path checked and then opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = watchBefore(forward); // { unmergedBefore: Set<string> } | undefined
//! const created = conflictedPaths(entriesAfter).filter((path) => !watch.unmergedBefore.has(path));
//! const conflicts = conflictsOfIndex(entriesAfter, created); // [{ path, base, ours, theirs }]
//! ```

use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::operation_in_progress::conflicted_paths;
/// What a coordinated forward carries,
/// which the watch reads.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::CoordinatedForward;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::{
    Conflict,
    Stage,
};
/// The bound every index read here takes,
///  and the windowed read that answers the one question this file asks of a named index,
///  whose own file carries the value's reason and the measurement behind it.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_watch_index::{
    INDEX_LIMIT_BYTES,
    index_holds_conflict_stages,
};
/// The sentence a command with an index of its own is told.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_words::an_index_of_its_own_words;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::{
    IndexEntry,
    parse_index,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::{
    RepoLayout,
    read_layout_after_success_for,
};
/// The start directory of a command line whose global options may name the repository.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::disk_and_directory_facts::start_directory_after_every_option;
/// The layout of a repository whose places Git already answered.
use crate::running_the_real_git_program::building_the_layout_from_the_places_git_answered::repo_read_layout_from_identity::layout_from_identity;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::to_hex;
use std::collections::BTreeSet;
/// Owned operating-system text (sibling `&OsStr` borrows it).
use std::ffi::OsString;
/// `PathBuf` is an owned filesystem path (sibling `&Path` borrows one).
use std::path::PathBuf;

/// The commands whose conflicts get the pass;
/// a pull's own merge or rebase stops in the same state the command would.
const OPERATIONS: [&[u8]; 5] = [b"merge", b"rebase", b"cherry-pick", b"revert", b"pull"];

/// What an operation had left unmerged before it ran.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Watch {
    /// Every path that had conflict stages in the index.
    pub(crate) unmerged_before: BTreeSet<Vec<u8>>,
}

/// The layout of the repository the command runs in,
/// when the in-process readers can describe it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layoutOf(forward): RepoLayout | undefined;
/// ```
pub(crate) fn layout_of(forward: &CoordinatedForward) -> Option<RepoLayout> {
    if environment_value(forward.environment.as_slice(), "GIT_INDEX_FILE").is_some() {
        return None;
    }
    let prefix: &[OsString] = &forward.command.arguments[..forward.command.subcommand_index];
    // What: the layout the walk-up reader answers, or the one the location Git gave describes.
    // Why:  the pass runs for a command line that names its repository too (`--git-dir`, `--work-tree`, `-c`,
    //       `GIT_DIR`, `GIT_WORK_TREE`), and the walk-up reader declines every one of those; the identity the
    //       invocation already located was resolved by Git from this very command line, so it names the same repository.
    if let Some(layout) = read_layout_after_success_for(prefix, forward.overlay.as_slice()) {
        return Some(layout);
    }
    return layout_from_identity(&forward.identity, prefix, forward.overlay.as_slice());
}

/// What:
///  The words a person is owed when the pass is off for an index of the command's own,
///  and that index holds conflict stages,
///  or nothing when there is nothing to say.
/// Why:
///   The pass reads the conflicts from the worktree's own index,
///  so `GIT_INDEX_FILE` leaves it off,
///  and a person who saw only Git's markers would look for lines that cannot come.
///  A command that failed for any other reason leaves a person Git's own words alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyNoSecondPass(forward): string | undefined;
/// ```
pub(super) fn why_no_second_pass(forward: &CoordinatedForward) -> Option<String> {
    if !the_named_index_holds_conflicts(forward) {
        return None;
    }
    let operation: String = String::from_utf8_lossy(forward.command.word()).into_owned();
    return Some(an_index_of_its_own_words(operation.as_str()));
}

/// What:
///  Whether the index `GIT_INDEX_FILE` names holds a path with conflict stages.
/// Why:
///   The pass is off for such a command line,
///  because it reads the conflicts from the worktree's own index,
///  and that is the one condition under which a person is owed the words for it;
/// a command that failed for any other reason leaves a person Git's own words alone.
///  The file is read in a window and never held whole (`merge_second_pass_worktree_watch_index.rs`),
///  because the question is one yes or no and the file may be as large as the bound the read takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNamedIndexHoldsConflicts(forward): boolean;
/// ```
pub(super) fn the_named_index_holds_conflicts(forward: &CoordinatedForward) -> bool {
    let Some(named) = environment_value(forward.environment.as_slice(), "GIT_INDEX_FILE") else {
        return false;
    };
    let prefix: &[OsString] = &forward.command.arguments[..forward.command.subcommand_index];
    let Some(layout) = layout_from_identity(&forward.identity, prefix, forward.overlay.as_slice())
    else {
        return false;
    };
    // Git reads this variable as a path, relative to the directory its command starts in.
    let mut index: PathBuf = PathBuf::from(named);
    if index.is_relative()
        && let Some(start) = start_directory_after_every_option(prefix)
    {
        index = start.join(index);
    }
    return index_holds_conflict_stages(index.as_path(), layout.object_format, INDEX_LIMIT_BYTES);
}

/// The index entries of the layout's worktree,
/// or nothing when the in-process reader declines the file.
pub(crate) fn index_entries(layout: &RepoLayout) -> Option<Vec<IndexEntry>> {
    let bytes: Vec<u8> =
        read_regular_file(layout.git_dir.join("index").as_path(), INDEX_LIMIT_BYTES).ok()?;
    return parse_index(bytes.as_slice(), layout.object_format);
}

/// What:
///  The conflicts of `entries` for the paths in `only`,
/// with their stages as object names.
/// Why:
///   The index lists the three stages of a path one after the other;
/// a missing stage stays `None`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function conflictsOfIndex(entries: IndexEntry[], only: Set<string>): Conflict[];
/// ```
pub fn conflicts_of_index(
    entries: &[IndexEntry],
    only: &BTreeSet<Vec<u8>>,
) -> Vec<Conflict> {
    let mut conflicts: Vec<Conflict> = Vec::new();
    for entry in entries {
        if !(entry.stage != 0 && only.contains(&entry.path)) {
            continue;
        }
        let starts_new: bool = match conflicts.last() {
            Some(last) => last.path != entry.path,
            None => true,
        };
        if starts_new {
            conflicts.push(Conflict {
                path: entry.path.clone(),
                base: None,
                ours: None,
                theirs: None,
            });
        }
        let Some(conflict) = conflicts.last_mut() else {
            continue;
        };
        let side: Option<Stage> = Some(Stage {
            mode: entry.mode,
            oid: to_hex(entry.id.as_slice()),
        });
        match entry.stage {
            1 => conflict.base = side,
            2 => conflict.ours = side,
            3 => conflict.theirs = side,
            _ => {}
        }
    }
    return conflicts;
}

/// What:
///  Note which paths are unmerged before the command runs,
/// when the command is one the pass serves.
/// Why:
///   Only a conflict this command creates is the pass's to resolve.
/// When the index cannot be read in process the pass is off
///  for this run:
/// it never guesses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchBefore(forward: CoordinatedForward): Watch | undefined;
/// ```
pub fn watch_before(forward: &CoordinatedForward) -> Option<Watch> {
    if !forward.command.is_builtin() || !OPERATIONS.contains(&forward.command.word()) {
        return None;
    }
    let layout: RepoLayout = layout_of(forward)?;
    let entries: Vec<IndexEntry> = index_entries(&layout)?;
    return Some(Watch {
        unmerged_before: conflicted_paths(entries.as_slice()),
    });
}

/// What:
///  The controls of the read this file makes of the index `GIT_INDEX_FILE` names:
///  the answer it gives and the peak it holds to give it.
/// Why:
///  The read is one of the two the pass takes of an index,
///  and it is the one a person's own environment decides the file of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // merge/merge_second_pass_worktree_watch_tests.ts
/// ```
#[cfg(test)]
#[path = "merge_second_pass_worktree_watch_tests.rs"]
mod tests;
