//! What:
//!  The sentence for a source that cannot be shown unchanged:
//!  Git's status could not be read,
//!  another Git command is running there,
//!  an operation is unfinished,
//!  an entry no reset can undo is there,
//!  or the source really has uncommitted changes.
//! Why:
//!  This is the one cause that has to read Git's own status to tell a real change from a record of file times that is
//!  out of date,
//!  so it is the one place that asks Git,
//!  and every line it builds names the source and what makes the next add quick.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const route = explainUnclean({ context, root, subject, kind, reason });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_slow_route_words::{
    LEAD,
    SlowRoute,
    THEN_QUICK,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::{
    ChangedPaths,
    changed_paths,
    plain,
};
use std::path::Path;

/// What:
///  The sentence for a source whose Git status could not be read,
/// with the run that failed and what the person can do.
/// Why:
///   The status is what tells a real change from a record of file times that is out of date;
/// without it neither cause can be
///  named,
/// and the person can read Git's own error by running the same command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const route = statusFailed({ subject, root, reason });
/// ```
pub(crate) fn status_failed(
    subject: &str,
    root: &Path,
    reason: &str,
) -> SlowRoute {
    return SlowRoute {
        lead: LEAD,
        word: "status-failed",
        detail: reason.to_string(),
        sentence: format!(
            "Git could not list the uncommitted changes of {subject} ({}). Run `git -C {} status` to read its error and fix what it names, or wait if another Git command is running there, {THEN_QUICK}.",
            plain(reason),
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(
                root.as_os_str().as_encoded_bytes()
            )
        ),
    };
}

/// What:
///  The cause and the sentence for an unclean source,
/// chosen by the kind of the refusal.
/// Why:
///   A running command and an unfinished operation are told as such;
/// an entry no reset can undo is told as that;
/// otherwise
///  Git's own status decides between a real change and a record of file times that is out of date.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const route = explainUnclean({ context, root, subject, kind, reason });
/// ```
pub(crate) fn explain_unclean(
    context: &GitContext,
    root: &Path,
    subject: &str,
    kind: CleanRefusalKind,
    reason: &str,
) -> SlowRoute {
    match kind {
        CleanRefusalKind::OperationInProgress("index.lock") => {
            return SlowRoute {
                lead: LEAD,
                word: "git-running",
                detail: reason.to_string(),
                sentence: format!(
                    "another Git command is running in {subject} (its index.lock exists). Add again when it has finished, {THEN_QUICK}."
                ),
            };
        }
        CleanRefusalKind::OperationInProgress(name) => {
            return SlowRoute {
                lead: LEAD,
                word: "operation-unfinished",
                detail: reason.to_string(),
                sentence: format!(
                    "{subject} is in the middle of an operation ({name} exists in its Git directory). Finish or abort it, {THEN_QUICK}."
                ),
            };
        }
        CleanRefusalKind::Unmerged
        | CleanRefusalKind::IntentToAdd
        | CleanRefusalKind::SkipWorktree
        | CleanRefusalKind::AssumeUnchanged
        | CleanRefusalKind::Submodule
        | CleanRefusalKind::NotPlain => {
            return SlowRoute {
                lead: LEAD,
                word: "not-restorable",
                detail: reason.to_string(),
                sentence: format!(
                    "{subject} has an index entry that no reset can undo, a skip-worktree, assume-unchanged, intent-to-add, unmerged or submodule entry ({}).",
                    plain(reason)
                ),
            };
        }
        // A `modules` folder is no index entry, and Git refuses a worktree that holds one, so the sentence names the
        // folder rather than an entry the person would look for in the index and not find.
        CleanRefusalKind::SubmoduleRepository => {
            return SlowRoute {
                lead: LEAD,
                word: "not-restorable",
                detail: reason.to_string(),
                sentence: format!(
                    "{subject} keeps a `modules` folder beside its own Git directory, where a submodule's own repository stands ({}). Copy whatever that repository holds out, remove the folder, {THEN_QUICK}.",
                    plain(reason)
                ),
            };
        }
        CleanRefusalKind::Unreadable => {
            return SlowRoute {
                lead: LEAD,
                word: "unproven",
                detail: reason.to_string(),
                sentence: format!(
                    "{subject} could not be read to prove it unchanged ({}).",
                    plain(reason)
                ),
            };
        }
        CleanRefusalKind::StagedChange
        | CleanRefusalKind::FileChanged
        | CleanRefusalKind::ContentUnproven
        | CleanRefusalKind::StatStale
        | CleanRefusalKind::Racy
        | CleanRefusalKind::Untracked => {}
    }
    let listed: ChangedPaths = match changed_paths(context, root) {
        Ok(found) => found,
        Err(failure) => return status_failed(subject, root, failure.as_str()),
    };
    if let ChangedPaths {
        count,
        first: Some(first),
        ..
    } = listed
    {
        let paths: &str = if count == 1 { "path" } else { "paths" };
        return SlowRoute {
            lead: LEAD,
            word: "uncommitted-changes",
            detail: reason.to_string(),
            sentence: format!(
                "{subject} has uncommitted changes in {count} {paths} (for example {first}). Commit or stash them, {THEN_QUICK}."
            ),
        };
    }
    if matches!(kind, CleanRefusalKind::Racy | CleanRefusalKind::StatStale) {
        return SlowRoute {
            lead: LEAD,
            word: "stale-index",
            detail: reason.to_string(),
            sentence: format!(
                "Git's record of file times in {subject} is out of date. Run `git status` there once, {THEN_QUICK}."
            ),
        };
    }
    return SlowRoute {
        lead: LEAD,
        word: "unproven",
        detail: reason.to_string(),
        sentence: format!(
            "{subject} could not be proven unchanged ({}).",
            plain(reason)
        ),
    };
}
