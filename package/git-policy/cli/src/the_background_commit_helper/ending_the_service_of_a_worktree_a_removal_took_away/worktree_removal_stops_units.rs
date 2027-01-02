//! What:
//! Ends the commit service of a worktree when the wrapper has removed that worktree:
//! the instance is read from the registration before the removal,
//! and the service is ended after it,
//! once the registration is gone.
//! Why:
//! An instance is named by a hash of its worktree's own Git directory (`service_instance.rs`),
//! so after the removal nothing could say whose the service was,
//! and a service that outlives its worktree kept listening.
//! The name is therefore taken first,
//! and the stop happens only when the Git directory is certainly gone:
//! a removal that Git refused leaves the worktree and its units alone.
//! Both removals the wrapper serves (the subvolume destroy and Git's own removal run as a child)
//! end in `ForwardedRun::Ran(0)`,
//! and a bound slot's removal answers in Git's place with the status a finished removal ends in (`REMOVED_EXIT_CODE`),
//! so one hook covers all three,
//! and `worktree_copy_forward`'s own reading of a removal that ended well decides
//! when it runs;
//! a removal handed to Git with the process replaced (`--force`,
//! `prune`) cannot be looked at afterwards,
//! and `git monochromatic-git-policy-cli service stop-units-of-removed-worktrees` ends those services.
//! The service is ended through the note that names its process and the address that says whether it is gone
//! (`service_units_of_removed_worktrees.rs`),
//! which is what a command can read without a service manager to ask.
//! A failure to end it is logged and never fails the removal the person asked for.
//! The registration is read without asking whether Git would pick this worktree for the name the person typed:
//! a removal the wrapper leaves to Git still deletes that registration when Git performs it,
//! and the stop itself waits until the administrative directory is gone,
//! so a removal Git refuses leaves the units alone and a removal Git performs stops them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const about = beforeRemoval(commonDir, plan); // read the registration
//! await runRemoval();
//! if (about) await endTheServiceAfterRemoval(about, folders);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_files_a_gone_instance_left::forget_stopped_instance;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance::{
    journal_of_the_instance,
    remove_journal_of_a_stopped_instance,
};
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::JournalAfterStop;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::has_units;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::{
    UnitFolders,
    worktree_is_gone_for,
};
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_units_of_removed_worktrees::stop_units;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::try_instance_of;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::snapshot_has_in_flight_push;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeRemovalStopsUnits";

/// The command that clears the journals of removed worktrees,
/// named in every line that keeps one.
const STOP_UNITS_OF_REMOVED_WORKTREES: &str =
    "git monochromatic-git-policy-cli service stop-units-of-removed-worktrees";

/// The worktree a removal is about to remove,
/// as its units know it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorktreeAboutToGo {
    /// The instance name of the worktree.
    pub instance: String,
    /// The canonical administrative directory of the worktree,
    /// which the removal deletes.
    pub git_dir: PathBuf,
    /// The Git common directory of the worktree,
    /// which holds the shadow pool its commits were served from and survives the removal.
    pub common_dir: PathBuf,
}

/// What:
/// Reads the instance of the worktree a removal names,
/// from its registration in the repository the command runs in.
/// Why:
///   The registration is deleted by the removal,
/// and the instance is a hash of its path:
/// this is the last moment the name can be made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const about = beforeRemoval(commonDir, plan); // undefined when Git decides which worktree goes
/// ```
pub fn before_removal(
    common_dir: &Path,
    plan: &RemovePlan,
) -> Option<WorktreeAboutToGo> {
    let registration = match registered_worktree(common_dir, plan.target.as_path()) {
        Ok(found) => found,
        Err(reason) => {
            debug(
                TAG,
                format!(
                    "{} has no registration to name units by ({reason})",
                    plan.target.display()
                )
                .as_str(),
            );
            return None;
        }
    };
    let instance: String = match try_instance_of(registration.admin.as_path()) {
        Ok(name) => name,
        Err(unreachable) => {
            debug(TAG, format!("{unreachable}").as_str());
            return None;
        }
    };
    return Some(WorktreeAboutToGo {
        instance,
        git_dir: registration.admin,
        common_dir: common_dir.to_path_buf(),
    });
}

/// What:
/// Ends the service of the worktree after a removal,
/// when its Git directory is gone and it had files that name a service,
/// and removes the note,
/// the socket file and the journal of an instance nothing serves again.
/// Whether a service was ended.
/// Why:
///   A removal that Git refused leaves the Git directory,
/// and the worktree's service is then still its own.
/// A journal kept for a client that may still read it,
/// or for a service that is still there,
/// keeps the note and the socket file too,
/// and the next sweep finishes when both are over.
/// A journal kept for work a person may want is named with what kept it,
/// and the command that removes it once that work is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endTheServiceAfterRemoval(about, folders) // false: nothing to end
/// ```
pub fn stop_units_after_removal(
    about: &WorktreeAboutToGo,
    folders: &UnitFolders<'_>,
) -> Result<bool, String> {
    if !worktree_is_gone_for(folders, about.instance.as_str(), about.git_dir.as_path()) {
        debug(
            TAG,
            format!("{} is still there; its units stay", about.git_dir.display()).as_str(),
        );
        return Ok(false);
    }
    if !has_units(folders, about.instance.as_str()) {
        return Ok(false);
    }
    // What: A push still in flight in the worktree's service keeps that service alive after the worktree is gone.
    // Why:  Ending the service cuts the Git LFS upload and the Git push that follows it, so the commit never reaches the remote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (snapshotHasInFlightPush(commonDir, instance)) return false;
    // ```
    if snapshot_has_in_flight_push(about.common_dir.as_path(), about.instance.as_str()) {
        debug(
            TAG,
            format!(
                "{} is gone, but a push of it is still running, so its service stays until that push ends",
                about.git_dir.display()
            )
            .as_str(),
        );
        return Ok(false);
    }
    stop_units(folders, about.instance.as_str())?;
    // The ending is a signal the process has not acted on yet, so one question more says the service is gone,
    //  and only then may the journal it writes be removed.
    let quiet: bool = crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_is_gone_after_a_stop::service_is_gone(
        folders.runtime_dir,
        about.instance.as_str(),
    );
    match remove_journal_of_a_stopped_instance(folders.state_dir, about.instance.as_str(), quiet) {
        Some(JournalAfterStop::HoldsWork(kept)) => {
            forget_stopped_instance(folders.runtime_dir, about.instance.as_str());
            warn(
                TAG,
                format!(
                    "the journal of the removed worktree {} is kept at {}, because it holds {}, {}; nothing in it was removed: look at it and remove it by hand if nothing in it is wanted, and `{STOP_UNITS_OF_REMOVED_WORKTREES}` removes it once it holds nothing a person may still want",
                    about.git_dir.display(),
                    kept.journal.display(),
                    kept.entry,
                    kept.reason
                )
                .as_str(),
            );
        }
        // A client whose answer was lost may still read the journal, or its service is still going:
        //  the note and the socket file stay, so a later sweep finishes the removal.
        Some(JournalAfterStop::StillRead(kept)) => debug(
            TAG,
            format!(
                "the journal of the removed worktree {} is kept at {} for now, because it holds {}, {}",
                about.git_dir.display(),
                kept.journal.display(),
                kept.entry,
                kept.reason
            )
            .as_str(),
        ),
        Some(JournalAfterStop::Removed) => {
            let journal: String = match journal_of_the_instance(folders.state_dir, about.instance.as_str()) {
                Some(path) => path.display().to_string(),
                None => String::from("a folder this command was given no state directory for"),
            };
            forget_stopped_instance(folders.runtime_dir, about.instance.as_str());
            debug(
                TAG,
                format!(
                    "removed the service journal of the removed worktree {} at {journal}; it held no work a person may still want, so nothing of it is left to remove",
                    about.git_dir.display()
                )
                .as_str(),
            );
        }
        None => forget_stopped_instance(folders.runtime_dir, about.instance.as_str()),
    }
    return Ok(true);
}

/// What:
/// Ends the service of a removed worktree,
/// and only logs a failure.
/// Why:
///   The removal the person asked for has already happened,
/// and a service that cannot be ended is not a reason to fail it;
/// the next sweep tries again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endTheServiceOfARemovedWorktree(about, env); // never throws
/// ```
pub fn stop_units_of_removed_worktree(about: &WorktreeAboutToGo) {
    // What:     the runtime directory this session names, read in the one place this crate reads it.
    // Why:      a build made for tests answers only a runtime directory a control handed in, so a test process
    //           reads and stops no unit of this account's (issue 6586).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = session.runtimeDirectory(); if (!runtime) return;
    // ```
    let Some(runtime_dir) =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory_of_this_session()
    else {
        return;
    };
    // The journal's state directory, which the units' `StateDirectory=` names and the sweep reads back: without it a
    // removed worktree's journal outlives its units.
    let state_dir: Option<PathBuf> = state_dir_of_the_user();
    let folders: UnitFolders<'_> = UnitFolders {
        runtime_dir: runtime_dir.as_path(),
        state_dir: state_dir.as_deref(),
    };
    if !worktree_is_gone_for(&folders, about.instance.as_str(), about.git_dir.as_path())
        || !has_units(&folders, about.instance.as_str())
    {
        return;
    }
    match stop_units_after_removal(about, &folders) {
        Ok(true) => debug(TAG, format!("ended the service of the removed worktree {}", about.git_dir.display()).as_str()),
        Ok(false) => {}
        Err(reason) => warn(TAG, format!("the service of the removed worktree {} was not ended ({reason}); a later sweep tries again", about.git_dir.display()).as_str()),
    }
}

/// The text of an environment variable,
/// nothing when it is unset or empty.
fn non_empty_variable(name: &str) -> Option<String> {
    return match std::env::var(name) {
        Ok(text) if !text.is_empty() => Some(text),
        _ => None,
    };
}

/// What:
/// The state directory of this user,
/// whose `monochromatic-git-policy-cli/service/<instance>` folders hold the service journals.
/// Why:
///   The unit's `StateDirectory=` puts the journal under `$XDG_STATE_HOME`,
/// else under `$HOME/.local/state` (`systemd.exec(5)`),
/// and the removal hook runs as the same user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stateDirOfTheUser() // $XDG_STATE_HOME, else $HOME/.local/state
/// ```
fn state_dir_of_the_user() -> Option<PathBuf> {
    if let Some(named) = non_empty_variable("XDG_STATE_HOME") {
        return Some(PathBuf::from(named));
    }
    return non_empty_variable("HOME").map(state_dir_under_home);
}

/// The state directory of a user whose home is `home`,
/// as `systemd` places it.
fn state_dir_under_home(home: String) -> PathBuf {
    return PathBuf::from(home).join(".local").join("state");
}

/// Removal hook controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_stops_units_tests.rs"]
mod tests;
