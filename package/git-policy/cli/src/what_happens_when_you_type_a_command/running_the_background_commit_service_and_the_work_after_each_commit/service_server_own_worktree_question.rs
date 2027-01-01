//! What:
//!  The question the serving loop asks about the worktree whose units are its own:
//! is it still there.
//! Why:
//!   A removal Git ran with the wrapper replaced and a worktree deleted without Git leave the socket unit listening,
//! and the service that serves it is already running,
//! so no start happens for a gone worktree and nothing would ever ask.
//! The answer is the same rule the sweep and `doctor` use (`worktree_is_gone`),
//! so an unmounted device and an instance nothing names keep the service serving.
//! It sits in a file of its own because the serving loop is one of the package's longest files,
//! and this question is the one thing in it that is about removal and not about serving.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (ownWorktreeGoneNow(settings, untilIdle)) stopOwnUnitsAndEnd();
//! ```

use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_serve_settings::ServeSettings;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::FilesystemInstance;
use std::time::Duration;

/// What:
///  Whether this service should stop serving because the worktree whose units are its own is gone.
/// Why:
///   Every wake of a service whose worktree is known asks this:
/// the removal that takes a worktree while its service runs is what leaves a socket listening for a directory that is gone.
/// The answer is the same rule the sweep and `doctor` use (`worktree_is_gone`),
/// so an unmounted device and an instance nothing names keep the service serving.
/// The question is asked before the busy count and before the idle bound:
/// after-commit work that counts itself busy,
/// and a service that has served nothing for hours,
/// both answer it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (ownWorktreeGoneNow(settings, untilIdle)) stopOwnUnitsAndEnd();
/// ```
pub fn own_worktree_gone_now(
    settings: &ServeSettings,
    until_idle: Duration,
) -> bool {
    return own_worktree_gone_now_with_place(settings, None, until_idle);
}

/// What:
///  The same question with the filesystem instance the service saw when it started.
/// Why:
///   The service remembers the device and mount number at its start,
///  so a repository deleted from an empty folder on
///  that same filesystem instance is proven gone,
///  while an unmounted drive or remounted filesystem keeps waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ownWorktreeGoneNowWithPlace(settings, placeAtStart, untilIdle);
/// ```
pub(crate) fn own_worktree_gone_now_with_place(
    settings: &ServeSettings,
    place: Option<&FilesystemInstance>,
    until_idle: Duration,
) -> bool {
    if settings.own_git_dir.is_none() || until_idle <= settings.own_worktree_check {
        return false;
    }
    let Some(git_dir) = settings.own_git_dir.as_deref() else {
        return false;
    };
    // What: A push in flight keeps the service serving after its worktree is gone, until the push ends.
    // Why:  The LFS upload and the Git push after it are two children of one push, and ending here would cut between them.
    //       A push is asked for alone: the service counts its note's removal and its looks as unfinished work for its shutdown,
    //       which never ends while the service runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pushesInFlight() > 0) return false;
    // ```
    if crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_pushes::pushes_in_flight()
        > 0
    {
        return false;
    }
    return crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::worktree_is_gone_with_place(
        git_dir,
        place,
    );
}
