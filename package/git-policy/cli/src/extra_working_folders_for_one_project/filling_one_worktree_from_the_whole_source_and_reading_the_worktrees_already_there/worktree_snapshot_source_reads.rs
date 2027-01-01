//! What:
//!  The reads the source's checks make,
//! each timed as the work the add timing record names:
//! the Git configuration of the source and the reasons it rules the source out,
//! and the cleanliness of its files.
//! Why:
//!  The read of the configuration writes nothing,
//! so it runs beside the cleanliness check,
//! and the record sums the checks' work by name;
//! the reasons the configuration gives are words the caller refuses with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const config = readConfigurationTimed({ context, root });
//! const checked = cleanCheckOfSource({ context, root, gitDir, commonDir });
//! ```

use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::{
    ConfigEntry,
    ConfigSnapshot,
    read_config_snapshot,
    read_config_snapshot_awaiting,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::{
    begin_work,
    end_work,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean::{
    CleanParts,
    check_clean_parts_in_turn,
};
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_ignore_rule::{
    trash_location_is_ignored,
    trash_location_is_ignored_awaiting,
};
use std::path::Path;

/// The tag of the lines the trash question writes for debugging.
const TAG: &str = "worktreeSnapshotSource";

/// The configuration key that turns a sparse checkout on;
/// Git copies the patterns into a new worktree,
/// a snapshot cannot.
const SPARSE_KEY: &str = "core.sparsecheckout";

/// What:
///  The reason the configuration rules the source out,
/// or nothing.
/// Why:
///   Git copies the filtered worktree configuration and the sparse-checkout patterns into a new worktree,
/// and conversion settings that live only in a worktree would disagree between the two worktrees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationRefusal(entries: ConfigEntry[]): string | undefined;
/// ```
pub(crate) fn configuration_refusal(entries: &[ConfigEntry]) -> Option<String> {
    for entry in entries {
        if entry.key == SPARSE_KEY {
            return Some(String::from("core.sparseCheckout is set"));
        }
        if entry.scope == "worktree" {
            return Some(format!(
                "the worktree-specific configuration sets {}",
                entry.key
            ));
        }
    }
    return None;
}

/// What:
///  The Git configuration of the source,
/// timed as the work `readConfig`.
/// Why:
///   The read writes nothing,
/// so it runs beside the cleanliness check;
/// the add timing record sums the work of the checks by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = beginWork(); const read = readConfigSnapshot(context, root); endWork('readConfig', began);
/// ```
pub(crate) fn read_configuration_timed(
    (context, root): (&GitContext, &Path)
) -> Option<ConfigSnapshot> {
    let began: std::time::Instant = begin_work();
    let read: Option<ConfigSnapshot> = read_config_snapshot(context, root);
    end_work("readConfig", began);
    return read;
}

/// What:
///  `read_configuration_timed` with the Git child awaited on the runtime.
/// Why:
///   The read is one of the three the source check makes on a task of the runtime,
/// which starts no child through the synchronous face;
/// the run's bound and quiet window are the synchronous face's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = beginWork(); const read = await readConfigSnapshotAwaiting(context, root); endWork('readConfig', began);
/// ```
pub(crate) async fn read_configuration_timed_awaiting(
    (context, root): (&GitContext, &Path)
) -> Option<ConfigSnapshot> {
    let began: std::time::Instant = begin_work();
    let read: Option<ConfigSnapshot> = read_config_snapshot_awaiting(context, root).await;
    end_work("readConfig", began);
    return read;
}

/// The two parts of the cleanliness check of the source,
/// asked in turn beside the two reads.
pub(crate) fn clean_parts_of_source(
    (context, root, git_dir, common_dir): (&GitContext, &Path, &Path, &Path)
) -> CleanParts {
    return check_clean_parts_in_turn((context, root, git_dir, common_dir));
}

/// What:
///  Whether the place left-out directories are set aside is ignored in this source,
/// for every kind of source,
///  timed as the work `trashIgnored`.
/// Why:
///   The answer decides whether another command's stage container is renamed into a trash in one step
/// or removed in the foreground,
/// and a linked worktree has the same ignore rules as the checkout it was made from.
/// The repository's own exclude line is written before the question is asked,
/// so the answer does not depend on what the target commit ignores:
/// an add whose target commit ignores nothing under `.claude/` still gets a trash it can set aside at once,
/// and the standing trash is still unstageable (`worktree_trash_exclude_line.rs`).
/// A line that cannot be written leaves the question to the ignore rules the repository already has,
/// and a `false` answer removes the directories in the foreground,
/// which is the safe shape the person already had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = beginWork(); ensureTrashIsExcluded(commonDir); const ignored = trashLocationIsIgnored(context, root); endWork('trashIgnored', began);
/// ```
pub(crate) fn trash_location_ignored_timed(
    (context, root, _git_dir, common_dir): (&GitContext, &Path, &Path, &Path)
) -> bool {
    let began: std::time::Instant = begin_work();
    let ignored: bool = ignore_line_written(common_dir) && trash_location_is_ignored(context, root);
    end_work("trashIgnored", began);
    return ignored;
}

/// What:
///  Write the repository's exclude line for the trash place,
/// and say whether it is there.
/// Why:
///   The question that follows decides whether a trash is made at all,
/// so a repository whose exclude file cannot be written
///  keeps the foreground removal rather than a trash nothing keeps out of the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignoreLineWritten = (commonDir) => { try { ensureTrashIsExcluded(commonDir); return true; } catch (reason) { debug(reason); return false; } };
/// ```
fn ignore_line_written(common_dir: &Path) -> bool {
    return match crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_exclude_line::ensure_trash_is_excluded(common_dir)
    {
        Ok(_added) => true,
        Err(reason) => {
            debug(TAG, reason.as_str());
            false
        }
    };
}

/// What:
///  `trash_location_ignored_timed` with the Git child awaited on the runtime.
/// Why:
///   The question is one of the three the source check asks on a task of the runtime,
/// beside the configuration read and the cleanliness check;
/// the run's bound and quiet window are the synchronous face's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = beginWork(); const ignored = await trashLocationIsIgnoredAwaiting(context, root); endWork('trashIgnored', began);
/// ```
pub(crate) async fn trash_location_ignored_timed_awaiting(
    (context, root, _git_dir, common_dir): (&GitContext, &Path, &Path, &Path)
) -> bool {
    let began: std::time::Instant = begin_work();
    // The write is a few bytes of one file, small enough to do on this task rather than as a job of the pool, and the
    //  question below must not be asked before it.
    let ignored: bool =
        ignore_line_written(common_dir) && trash_location_is_ignored_awaiting(context, root).await;
    end_work("trashIgnored", began);
    return ignored;
}
