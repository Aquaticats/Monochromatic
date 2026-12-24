//! What:
//!  The startup step of a wrapped,
//! read-only or direct command:
//! settle an isolated merge whose process died,
//! stop on a commit journal of the previous executable's format,
//! and mention commit records an earlier release left behind.
//! Why:
//!  A commit is landed by the resident service,
//! which recovers its own journal,
//! so no commit transaction exists to recover.
//! What stays is state other code still writes (the intent record of an isolated merge) and state an earlier
//!  release wrote (the single-journal directory and the registry of commit transactions):
//! the first is settled before anything reads the checkout,
//! the others are named to the person,
//! because nothing here reads them and an interrupted commit of that release is for the person to look at.
//! An empty registry costs one directory read and no Git process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await settleInterruptedMerges({ identity }); // throws the stop
//! ```

/// A conflicting merge beside staged files that a dead process left part way.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_left_by_a_dead_process::{
    a_stopped_merge_waits,
    finish_a_stopped_merge,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::is_canonical_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_home;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies::any_kept_copy;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// The records a command reads at its start,
/// and the walk over them the merge folder owns.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::{
    merge_intents_to_recover,
    recover_interrupted_merges,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::{
    EngineFailureCode,
    render_engine_failure_with_hint,
};
use crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_link_gate::{
    LinkGate,
    link_gate,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::recovery_path_exists;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// What the recovery did to each record,
/// which says whether its merge is on the branch now.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryOutcome;
#[cfg(unix)]
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    IndexHeldAt,
    MergeRecoveryAction,
};
/// Import the hand-over a merge of this command's own would make,
/// and the watch a finished merge's record stands in for.
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_watched_branch::watch_of_a_finished_merge;
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::handing_a_push_to_the_commit_service::hand_over_if_ahead;
use std::ffi::OsString;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// The directory an earlier release kept its commit transactions in,
/// inside the worktree's Git directory.
pub const REGISTRY_DIRECTORY_NAME: &str = "cli-git-transactions";

/// The directory the previous executable kept one commit journal in,
/// inside the worktree's Git directory.
pub const LEGACY_JOURNAL_DIRECTORY_NAME: &str = "cli-git-transaction";

/// What:
///  How a command may go on after the startup step.
/// Why:
///   Callers continue or stop from this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Gate = { kind: 'clear' } | { kind: 'stop'; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Gate {
    /// The command goes on.
    Clear,
    /// The command stops;
    /// this is its standard error.
    Stop(String),
    /// The command stops because the repository it names is not reachable (the link to the 860 drive dangles,
    /// or is not the recorded one);
    /// this is its standard error,
    /// and the status is Git's fatal status,
    /// where `Stop` ends with the engine failure status.
    RepositoryUnreachable(String),
}

/// What:
///  The message for a commit journal of the previous executable's format.
/// Why:
///   The owner chose to stop with instructions instead of porting that recovery
///  (`doc/planning/cli-git-rust-open-decisions.md`,
/// "Legacy single-journal directory").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: ${directory} holds a commit journal in a format this executable does not recover. ...`
/// ```
pub fn legacy_notice(directory: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: {} holds a commit journal in a format this executable does not recover. \
         Nothing was changed. Run any git command once with the previous monochromatic-git-policy-cli executable to \
         recover it, then run this command again.\n",
        directory.display()
    );
}

/// What:
///  The path as one shell word that a copied command line reads back as exactly that path.
/// Why:
///   The note below gives a command to paste,
/// and a Git directory can sit under a name with spaces,
/// quotes or bytes that are not UTF-8;
/// a word cut by one of them would remove a different path.
///  One function decides how such a word is spelled:
/// `monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote`,
/// whose doc names the four shells it is for and their measured versions.
///  This takes the path's bytes to it,
/// so the word the note prints and the word a sentence prints are the same reading of the same rule,
/// and a person whose shell is fish pastes the one the other prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellWord = (path: string): string => shellQuote(Buffer.from(path));
/// ```
pub fn shell_word(path: &Path) -> String {
    #[cfg(unix)]
    {
        /// The Unix view of a path as raw bytes.
        use std::os::unix::ffi::OsStrExt;
        return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(path.as_os_str().as_bytes());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(path.to_string_lossy().as_bytes());
    }
}

/// What:
///  The note about commit records an earlier release left in a registry directory,
/// or nothing when it holds no transaction.
/// Why:
///   A transaction directory there is a commit that release did not finish.
/// This release does not read it or use the directory for anything,
/// so the person is told where it is,
/// how to see whether the commit was made,
/// and the exact command
///  that removes the directory;
/// lock directories and staging names carry nothing to look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(registry)).some(isTransactionId) ? note(registry) : undefined
/// ```
pub fn registry_note(registry: &Path) -> Option<String> {
    let entries: std::fs::ReadDir = std::fs::read_dir(registry).ok()?;
    // The first leftover record decides it; an entry that cannot be read is skipped by `flatten`.
    let mut left: bool = false;
    for entry in entries.flatten() {
        if is_canonical_uuid(entry.file_name().to_string_lossy().as_ref()) {
            left = true;
            break;
        }
    }
    if !left {
        return None;
    }
    return Some(format!(
        "monochromatic-git-policy-cli: {} holds commit records an earlier release left unfinished. This release no longer uses that directory and \
         does not read it. Run `git log -1` and `git status` to see whether that commit was made. Once you have, remove the \
         directory with: rm --recursive --force -- {}\n",
        registry.display(),
        shell_word(registry)
    ));
}

/// What:
///  The Git directory of the worktree an identity names,
/// or nothing outside a worktree and in a bare repository.
/// Why:
///   Only worktrees hold merge records and commit records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// identity.kind === 'outside-worktree' || identity.kind === 'bare-repository' ? undefined : [identity.gitDir, identity.commonDir, identity.worktreeRoot]
/// ```
fn worktree_directories(identity: &WorktreeIdentity) -> Option<(&Path, &Path, &Path)> {
    match identity {
        WorktreeIdentity::OutsideWorktree
        | WorktreeIdentity::BareRepository {
            ..
        } => return None,
        WorktreeIdentity::MainWorktree {
            worktree_root,
            git_dir,
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            worktree_root,
            git_dir,
            common_dir,
            ..
        } => {
            return Some((git_dir.as_path(), common_dir.as_path(), worktree_root.as_path()));
        }
    }
}

/// What:
///  Settle the isolated merges of the worktree whose process died.
/// Why:
///   A merge killed between Git's checkout update and the branch move leaves the checkout half done,
/// and the next command would read it as another session's staged work.
/// A record of a merge that still runs is left alone.
///   A merge this settle puts on its branch is one no command has handed over,
///  so its push is handed over here as the merge itself would have handed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (await mergeIntentsToRecover(gitDir)) await recoverInterruptedMerges({ place, gitDir, stderr });
/// ```
fn settle_merges(
    context: &GitContext,
    worktree_root: &Path,
    environment: &[(OsString, OsString)],
    git_dir: &Path,
    common_dir: &Path,
    out: &mut dyn Write,
) -> Result<(), RecoveryError> {
    // A conflicting merge a dead process made beside staged files is finished first: its index must be in place before
    //  any command reads it. A failure leaves it for a later command and stops nothing.
    if a_stopped_merge_waits(git_dir)
        && let Err(reason) = finish_a_stopped_merge(context, git_dir, out)
    {
        let _noted = writeln!(
            out,
            "monochromatic-git-policy-cli: a conflicting merge that was stopped part way could not be finished yet ({reason}); a later command tries again."
        );
    }
    // A copy a merge kept beside a path is decided here too: it is the one thing a worktree with no merge record still has to
    //  look at, and a copy no later merge touches would otherwise be a file no command ever ends.
    if !merge_intents_to_recover(git_dir)? && !any_kept_copy(git_dir) {
        return Ok(());
    }
    let place: RecoveryPlace = RecoveryPlace {
        git: context.clone(),
        cwd: PathBuf::from("."),
        common_dir: common_dir.to_path_buf(),
        git_dir: git_dir.to_path_buf(),
    };
    // The notices of what recovery did go to the command's standard error, so a person who ran a read-only command
    //  learns that it finished a merge (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`, finding 1).
    let outcomes = recover_interrupted_merges(&place, git_dir, out)?;
    if !outcomes.is_empty() {
        debug(
            "startupGate",
            format!("isolated merge recovery outcomes: {outcomes:?}").as_str(),
        );
    }
    hand_over_the_finished_merges(context, worktree_root, environment, outcomes.as_slice(), out);
    return Ok(());
}

/// What:
///  Hand the push over for every settled merge that is on its branch now.
/// Why:
///   A merge saved or parked for a later command leaves its own command with a branch that did not move,
///  and a killed one leaves it with nobody to hand anything over,
///  so the command that finishes it is the one that can.
///   The trigger judges the branch as after a merge of this command:
///  grown from the commit the record names,
///  and ahead of its upstream or without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const done of outcomes.filter(isOnItsBranch)) await watchOfAFinishedMerge(done).handOverIfAhead('merge', stderr);
/// ```
#[cfg(unix)]
fn hand_over_the_finished_merges(
    context: &GitContext,
    worktree_root: &Path,
    environment: &[(OsString, OsString)],
    outcomes: &[MergeRecoveryOutcome],
    out: &mut dyn Write,
) {
    for outcome in outcomes {
        let on_its_branch: bool = matches!(
            outcome.action,
            MergeRecoveryAction::Completed
                | MergeRecoveryAction::AlreadyLanded
                | MergeRecoveryAction::MergedAgain
                | MergeRecoveryAction::IndexHeld(IndexHeldAt {
                    branch_moved: true,
                    ..
                })
        );
        if !on_its_branch {
            continue;
        }
        let Some(branch) = outcome.target_ref.as_deref() else {
            continue;
        };
        match watch_of_a_finished_merge(
            worktree_root,
            context.real_git.as_path(),
            context.overlay.as_slice(),
            environment,
            branch,
            outcome.old_oid.as_str(),
        ) {
            Ok(watch) => hand_over_if_ahead(&watch, "merge", out),
            Err(refusal) => debug(
                "startupGate",
                format!("the finished merge of {branch} hands nothing over: {}", refusal.detail)
                    .as_str(),
            ),
        }
    }
}

/// Without file system readers for this platform,
/// nothing is handed over.
#[cfg(not(unix))]
fn hand_over_the_finished_merges(
    _context: &GitContext,
    _worktree_root: &Path,
    _environment: &[(OsString, OsString)],
    _outcomes: &[MergeRecoveryOutcome],
    _out: &mut dyn Write,
) {
}

/// What:
///  The startup step for the invocation's worktree,
/// and how the command may go on.
/// Why:
///   Shared by wrapped commands,
/// read-only commands and direct commands.
/// The home the link gate reads is the one this invocation's environment names,
/// never this process's,
/// so the entry gate and this step judge the same command by the same identity file.
/// A recovery failure stops the command with exit 2,
///  as the incumbent's `content-unavailable` engine failure does;
/// the note about an earlier release's records goes to standard error and does not stop it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function recoverForCommand({ gitPath, identity, environment }): Promise<Gate>;
/// ```
pub fn recover_for_command(
    context: &GitContext,
    identity: &WorktreeIdentity,
    environment: &[(OsString, OsString)],
) -> Gate {
    let home: Option<PathBuf> = environment_home(environment);
    return recover_for_command_with_home(context, identity, environment, home.as_deref());
}

/// What:
///  The startup step with the home directory that holds the repository link identity file named.
/// Why:
///  The link gate runs first and costs one failed open when the file is absent;
/// tests give a disposable home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recoverForCommand({ context, identity, environment, home })
/// ```
pub fn recover_for_command_with_home(
    context: &GitContext,
    identity: &WorktreeIdentity,
    environment: &[(OsString, OsString)],
    home: Option<&Path>,
) -> Gate {
    let Some((git_dir, common_dir, worktree_root)) = worktree_directories(identity) else {
        return Gate::Clear;
    };
    // The paths the layout resolved (a worktree `.git` file may name the repository through the link while the command runs elsewhere).
    let resolved: [PathBuf; 2] = [git_dir.to_path_buf(), common_dir.to_path_buf()];
    if let LinkGate::Stop(stderr) = link_gate(home, &resolved) {
        return Gate::RepositoryUnreachable(stderr);
    }
    let legacy: PathBuf = git_dir.join(LEGACY_JOURNAL_DIRECTORY_NAME);
    match recovery_path_exists(legacy.as_path()) {
        Ok(true) => return Gate::Stop(legacy_notice(legacy.as_path())),
        Ok(false) => {}
        Err(error) => return stopped(&error),
    }
    if let Err(error) = settle_merges(
        context,
        worktree_root,
        environment,
        git_dir,
        common_dir,
        &mut std::io::stderr(),
    ) {
        return stopped(&error);
    }
    if let Some(note) = registry_note(git_dir.join(REGISTRY_DIRECTORY_NAME).as_path()) {
        let _noted = std::io::stderr().write_all(note.as_bytes());
    }
    return Gate::Clear;
}

/// What:
///  The stop for a failed read or recovery.
/// Why:
///   The code stays `content-unavailable` (state that could not be read),
/// but the generic hint for that code tells the person to fetch history,
/// which does not apply:
/// the message itself names the file or directory and the ways out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renderEngineFailure({ code: 'content-unavailable', message, hint: undefined })
/// ```
fn stopped(error: &RecoveryError) -> Gate {
    return Gate::Stop(render_engine_failure_with_hint(
        0,
        EngineFailureCode::ContentUnavailable,
        error.0.as_str(),
        None,
    ));
}

/// Startup step controls stay out of the release executable.
#[cfg(test)]
#[path = "first_step_of_a_command_tests.rs"]
mod tests;
