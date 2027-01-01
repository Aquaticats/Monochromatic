//! What:
//! `git monochromatic-git-policy-cli service stop-units-of-removed-worktrees`:
//! ends,
//! when the person asks,
//! the commit service of every worktree that no longer exists,
//! and the note `doctor` adds about them.
//! Why:
//! Removing a worktree used to leave its service listening
//! (`service_units_of_removed_worktrees.rs`);
//! the wrapper's own removals now end it,
//! and this command ends what an earlier release,
//! a removal Git ran with the wrapper replaced (`--force`,
//! `prune`),
//! or a plain `rm` left.
//! It follows `service settle-earlier-batches`:
//! a command the person runs,
//! never something a commit waits for,
//! and `doctor` only reports a count and names this command.
//! It ends a service only for a worktree whose Git directory is missing while the repository that held it is there,
//! never for an instance that maps to nothing,
//! and through the note that names the service's process and the address that says whether it is gone,
//! which is what a command reads without a service manager to ask.
//! A stopped instance's journal goes with its note and its socket file when it holds nothing but the records of the
//! batches that landed,
//! the repository its service remembered for its rules warm,
//! and the claim watch notes of repositories whose work directory is gone;
//! a journal that holds work is kept and named,
//! never discarded.
//! It reads the journals as well as the socket files and the notes,
//! so a journal that a removal kept,
//! and the note of which went with that removal,
//! is looked at again and cleared once nothing keeps it.
//! A journal that maps to nothing and has no socket file and no note beside it is named with the folder it is in,
//! because no service of it can exist and only a person can clear it.
//! Standard output names every journal the run kept as it names one it removed,
//! so a run that kept a journal never says that no unit or journal belongs to a removed worktree.
//! Nothing here starts a service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await endTheServicesOfRemovedWorktrees({ runtimeDir, stateDir })
//! ```

use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::Action;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_settle_earlier_batches::state_dir_of;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::survey;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_own_worktree_gone_and_the_stop_of_its_socket::journals_folder_in_words;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::{
    UnitFolders,
    UnitWorktree,
    worktree_of,
};
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_units_of_removed_worktrees::{
    SweepOutcome,
    stop_units_of_gone_worktrees,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The command as a person types it,
/// named in every message about it.
const COMMAND: &str = "git monochromatic-git-policy-cli service stop-units-of-removed-worktrees";

/// The worktree an instance belongs to,
/// as a path for a line of output.
fn path_of(
    folders: &UnitFolders<'_>,
    instance: &str,
) -> String {
    return match worktree_of(folders, instance) {
        UnitWorktree::Known(git_dir) => git_dir.display().to_string(),
        UnitWorktree::Unmapped => String::from(UNKNOWN_WORKTREE),
    };
}

/// What a line says about a worktree whose service could not be named.
const UNKNOWN_WORKTREE: &str = "an unknown worktree";

/// The count with its noun,
/// as "1 removed worktree" or "3 removed worktrees".
fn worktrees(count: usize) -> String {
    return format!(
        "{count} removed {}",
        if count == 1 { "worktree" } else { "worktrees" }
    );
}

/// What:
/// The note `doctor` adds:
/// how many removed worktrees still have a commit service or a journal,
/// how many instances cannot be told,
/// how many journals are all that is left of an instance,
/// and the command that stops the first and clears the second.
/// Empty when there is nothing to say,
/// or when no runtime directory is known.
/// Why:
///   The person learns about a leftover service without listing them.
/// The count reads files only and changes none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unitsNote(environment) // '' or one line
/// ```
pub(crate) fn units_note(environment: &[(OsString, OsString)]) -> String {
    let Some(runtime_dir) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory_of_an_environment(environment) else {
        return String::new();
    };
    let state: Option<PathBuf> = state_dir_of(environment);
    let found = survey(&UnitFolders {
        runtime_dir: runtime_dir.as_path(),
        state_dir: state.as_deref(),
    });
    return note_of(
        found.gone.len(),
        found.unmapped.len(),
        found.journals_without_units.len(),
    );
}

/// The note for the counts,
/// empty when the worktrees' services are all in order.
fn note_of(
    gone: usize,
    unmapped: usize,
    journals_without_units: usize,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    if gone > 0 {
        parts.push(format!(
            "the commit service or journal of {} is still there; `{COMMAND}` ends the service and removes a journal nothing reads again",
            worktrees(gone)
        ));
    }
    if unmapped > 0 {
        parts.push(format!(
            "{unmapped} commit service {} cannot be matched to a worktree, so none is touched",
            if unmapped == 1 {
                "instance"
            } else {
                "instances"
            }
        ));
    }
    if journals_without_units > 0 {
        parts.push(journals_without_units_note(journals_without_units));
    }
    if parts.is_empty() {
        return String::new();
    }
    return format!(
        "git monochromatic-git-policy-cli doctor: {}; nothing was changed.\n",
        parts.join(", and ")
    );
}

/// What:
///  The note about journals that name no worktree and have no unit beside them,
///  in the words the count needs.
/// Why:
///   No unit can exist for one of those journals,
/// so no command of the wrapper stops anything for it;
///  what is left is a folder a person can look at and remove,
///  and the note says so instead of counting an instance that nothing could match
///  (M1 of the alpha.46 commit,
/// push and LFS release pass).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// journalsWithoutUnitsNote(1) // '1 commit service journal names no worktree ... so it can be removed by hand after looking'
/// ```
fn journals_without_units_note(count: usize) -> String {
    return if count == 1 {
        String::from(
            "1 commit service journal names no worktree and has no unit beside it, so it can be removed by hand after looking",
        )
    } else {
        format!(
            "{count} commit service journals name no worktree and have no unit beside them, so they can be removed by hand after looking"
        )
    };
}

/// An exit that stopped nothing,
/// with the reason on standard error.
fn refused(reason: &str) -> Action {
    return Action::Exit {
        code: 1,
        stdout: String::new(),
        stderr: format!("{COMMAND}: {reason}\n"),
    };
}

/// What:
///  The line about journals that name no worktree and that no socket file and no note stands beside,
///  in the words the count needs.
/// Why:
///   Such a journal is not a unit that could not be matched:
/// no unit of it can exist,
///  so the command touches nothing and its only way forward is a person looking at the folder,
///  which the line names
///  (M1 of the alpha.46 commit,
/// push and LFS release pass).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// journalsWithoutUnitsLine(1, stateDir) // '<command>: 1 commit service journal names no worktree ... look in <folder> and remove it by hand'
/// ```
fn journals_without_units_line(
    count: usize,
    state_dir: Option<&Path>,
) -> String {
    let folder: String = journals_folder_in_words(state_dir);
    return if count == 1 {
        format!(
            "{COMMAND}: 1 commit service journal names no worktree and has no unit beside it, so nothing of it was touched: look in {folder} and remove it by hand if nothing in it is wanted\n"
        )
    } else {
        format!(
            "{COMMAND}: {count} commit service journals name no worktree and have no unit beside them, so nothing of them was touched: look in {folder} and remove one by hand if nothing in it is wanted\n"
        )
    };
}

/// What:
/// Ends the service of every removed worktree,
/// clears the journal of each one that holds nothing a person may still want,
/// and says what was ended,
/// what was cleared,
/// what was refused,
/// and what could not be matched.
/// Why:
///   Status 0 means every service of a gone worktree was ended or there was none;
/// a service the note does not let a command end is status 1 with its reason,
/// and the instances it did end stay ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopUnitsAction(folders) // { code, stdout, stderr }
/// ```
pub(crate) fn stop_units_action(folders: &UnitFolders<'_>) -> Action {
    // Named before the stop, which removes a note the name may come from.
    let mut named: Vec<(String, String)> = Vec::new();
    for instance in survey(folders).gone {
        let path: String = path_of(folders, instance.as_str());
        named.push((instance, path));
    }
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(folders);
    let mut stdout: String = String::new();
    for instance in &outcome.stopped {
        let mut path: &str = UNKNOWN_WORKTREE;
        for (known, known_path) in &named {
            if known == instance {
                path = known_path.as_str();
            }
        }
        stdout.push_str(
            format!(
                "ended the commit service of the removed worktree {path} (instance {instance})\n"
            )
            .as_str(),
        );
    }
    if outcome.stopped.is_empty()
        && outcome.failed.is_empty()
        && outcome.journals_removed.is_empty()
        && outcome.journals_kept.is_empty()
    {
        stdout.push_str("no commit service or journal belongs to a removed worktree\n");
    }
    // A journal that went with its service is named where it was: the person ran this to clear what an earlier
    //  removal kept, and a line that says what was removed is what tells them the folder is gone.
    for (instance, journal) in &outcome.journals_removed {
        let mut path: &str = UNKNOWN_WORKTREE;
        for (known, known_path) in &named {
            if known == instance {
                path = known_path.as_str();
            }
        }
        stdout.push_str(
            format!(
                "removed the commit service journal of the removed worktree {path} (instance {instance}) at {}, which held no work a person may still want: the records of its landed batches, the repository its service remembered for its rules warm, and the claim watch notes of repositories that are gone\n",
                journal.display()
            )
            .as_str(),
        );
    }
    // A journal kept for work is named here as a removed one is: the person ran this to hear what the removal left,
    //  and standard output that said nothing about it would contradict the reason printed below.
    for (instance, kept) in &outcome.journals_kept {
        let mut path: &str = UNKNOWN_WORKTREE;
        for (known, known_path) in &named {
            if known == instance {
                path = known_path.as_str();
            }
        }
        stdout.push_str(
            format!(
                "kept the commit service journal of the removed worktree {path} (instance {instance}) at {}, because it holds work a person may still want\n",
                kept.journal.display()
            )
            .as_str(),
        );
    }
    let mut stderr: String = String::new();
    for (instance, reason) in &outcome.failed {
        stderr.push_str(format!("{COMMAND}: the service of instance {instance} was not ended: {reason}; run the command again\n").as_str());
    }
    if !outcome.survey.unmapped.is_empty() {
        stderr.push_str(
            format!(
                "{COMMAND}: {} commit service {} cannot be matched to a worktree, and nothing of {} was touched\n",
                outcome.survey.unmapped.len(),
                if outcome.survey.unmapped.len() == 1 { "instance" } else { "instances" },
                if outcome.survey.unmapped.len() == 1 { "it" } else { "them" }
            )
            .as_str(),
        );
    }
    // A journal that no socket file and no note stands beside names no worktree and has no unit:
    //  the folder is all that is left, and only a person can decide to remove it.
    if !outcome.survey.journals_without_units.is_empty() {
        stderr.push_str(
            journals_without_units_line(
                outcome.survey.journals_without_units.len(),
                folders.state_dir,
            )
            .as_str(),
        );
    }
    // A journal that holds work is kept and named with where it is and what kept it, never discarded, and the command's
    // own status stays 0: the services it was asked about were ended.
    for (instance, kept) in &outcome.journals_kept {
        stderr.push_str(
            format!(
                "{COMMAND}: the journal of instance {instance} is kept at {}, because it holds {}, {}; nothing in it was removed: look at it and remove it by hand if nothing in it is wanted, and `{COMMAND}` removes it once it holds nothing a person may still want\n",
                kept.journal.display(),
                kept.entry,
                kept.reason
            )
            .as_str(),
        );
    }
    return Action::Exit {
        code: i32::from(!outcome.failed.is_empty()),
        stdout,
        stderr,
    };
}

/// What:
/// Plans the command from this session's runtime directory:
/// ends the service of every removed worktree.
/// Why:
///   The files that name a service live under the user's runtime directory,
/// so a missing one is a refusal with its remedy,
/// and nothing is ended by any other means.
///   The variable this command acts under comes through `what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs`
/// and not from the environment the entry handed in:
/// a build made for tests answers it only from what a control handed in,
/// so no control reaches this account's runtime directory by handing this process's whole environment
/// (issue 6586's shape;
/// the alpha.49 behaviour read's Low 3).
///   The note `doctor` adds still counts the files of the runtime directory its caller names,
/// which is that environment,
/// and asks no manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// planStopUnitsOfRemovedWorktrees(environment) // the state folder and home from the environment, the variable from the one file
/// ```
pub(crate) fn plan_stop_units_of_removed_worktrees(environment: &[(OsString, OsString)]) -> Action {
    let named: Option<PathBuf> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::runtime_directory();
    let home: Option<PathBuf> = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::home_of_an_environment(environment);
    // The folder the commit path listens in: the variable, else the account's standard folder, else below the home.
    let Some(runtime_dir) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory(named.as_deref(), home.as_deref()) else {
        return refused(
            "XDG_RUNTIME_DIR is not set and this account has no standard runtime folder and no home, so there is nowhere whose services could be looked at; run it from a login session",
        );
    };
    let state: Option<PathBuf> = state_dir_of(environment);
    let folders: UnitFolders<'_> = UnitFolders {
        runtime_dir: runtime_dir.as_path(),
        state_dir: state.as_deref(),
    };
    return stop_units_action(&folders);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "management_service_stop_units_of_removed_worktrees_tests.rs"]
mod tests;
