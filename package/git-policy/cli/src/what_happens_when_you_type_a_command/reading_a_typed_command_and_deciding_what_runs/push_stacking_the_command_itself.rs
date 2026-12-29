//! What:
//!  The push the person typed,
//!  run as a child with their streams,
//!  and what its ending leaves for an integration.
//! Why:
//!  The wrapper must outlive Git to look at its status,
//!  and the stacking of a failed push is a step of its own
//!  (`the_stacking_of_a_failed_push.rs`);
//!  this file is the one command that step runs itself rather than handing up,
//!  because nothing of the wrapper runs around it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ending = thePushItself(forward);
//! if ('ended' in ending) return ending.ended;
//! ```

/// The settled or plain run of the forwarded command.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// The environment of a Git child.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
/// The check that the upload can start,
/// what the upload sends,
/// and its run.
use crate::the_commit_command::running_the_typed_push_upload_on_the_persons_own_terminal::lfs_interactive::{
    InteractiveUpload,
    upload_first,
};
/// The coordinator's Git and its read-only query runner.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query,
};
/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The destination and object names the push would send.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::PushUpdate;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::run_forwarded_git;
/// The argument builder of the reconcile words.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::argv;
/// Owned OS strings for Git arguments.
/// What:
///  How a failed push is judged by what its destinations hold.
/// Why:
///   A push that is judged outlives its failure as one that is integrated does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type HeldJudgement } from './command_push.ts';
/// ```
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::HeldJudgement;
use std::ffi::OsString;
/// Values of remote-tracking references by full reference name.
use std::collections::BTreeMap;
/// Standard error as a writable stream.
use std::io::Write;

/// Tag used for diagnostics from this module.
const TAG: &str = "monochromatic-git-policy-cli";

/// What:
///  Values of the local remote-tracking references before the push began,
///  by full reference name.
/// Why:
///   A push declined on purpose leaves the remote where it was,
///  so a remote value equal to the noted one is no move this push can answer by repeating.
pub(crate) type NotedRemoteTracking = BTreeMap<String, String>;

/// What:
///  The one local read's format,
///  which the wrapper's in-process `for-each-ref` reader answers without starting Git.
/// Why:
///  The reader accepts exactly this format and no reference operands,
///  so the note costs no program start in a checkout with at most 256 references.
const LISTING_FORMAT: &str = "--format=%(refname)%00%(objectname)%00%(symref)";

/// What:
///  Note the remote-tracking reference values before the push runs.
/// Why:
///   This is the witness that the remote moved during the push:
///  the dry run after a refusal reports where the remote is,
///  and only a value that differs from the noted one can be the other push's advance.
///  A linked worktree or more than 256 references starts one Git process;
///  otherwise the in-process reader answers with no program started.
pub(crate) fn note_remote_tracking_values(git: &PushGit) -> NotedRemoteTracking {
    let mut noted: NotedRemoteTracking = BTreeMap::new();
    let arguments: Vec<OsString> = [
        OsString::from("for-each-ref"),
        OsString::from(LISTING_FORMAT),
    ]
    .to_vec();
    let output = match run_query(git, arguments.as_slice()) {
        Ok(found) => found,
        Err(error) => {
            debug(
                TAG,
                &format!("remote-tracking values could not be read: {error}"),
            );
            return noted;
        }
    };
    if output.code != Some(0) {
        return noted;
    }
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let mut fields = line.split('\0');
        let (Some(name), Some(object), Some(symref)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        if !name.starts_with("refs/remotes/") || !symref.is_empty() || object.is_empty() {
            continue;
        }
        noted.insert(name.to_owned(), object.to_owned());
    }
    return noted;
}

/// How the push the person typed ended,
/// and what an integration of its failure needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushOutcome = { ended: number } | { failed: { git: PushGit; prefix: string[]; region: string[]; code: number } };
/// ```
pub(crate) enum PushOutcome {
    /// The stacking is over with this status.
    Ended(i32),
    /// The push failed,
    /// and its integration may apply.
    Failed {
        /// The coordinator's Git,
        /// built from the invocation the push ran in.
        git: PushGit,
        /// The global options before `push`.
        prefix: Vec<OsString>,
        /// The arguments after `push`.
        region: Vec<OsString>,
        /// The status Git exited with.
        code: i32,
        /// Whether a divergence is integrated.
        stack: bool,
        /// How what the destinations hold is judged.
        held: HeldJudgement,
        /// The remote-tracking reference values before the push began.
        noted: NotedRemoteTracking,
    },
}

/// What:
///  Run the push the person typed,
///  and say whether its failure is one this file integrates.
/// Why:
///   The wrapper must outlive Git to look at its status;
/// nothing is buffered,
/// so Git's own output is what the person sees.
///  A push stacking does not take over ends exactly the way native Git's caller sees it:
/// the status it exited with,
/// or the signal that ended it.
///
///  `forcedArm` is carried only so the forwarded run has one on every path,
///  because a push is never a removal of a bound clone and never asks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePushItself(forward, forcedArm): PushOutcome
/// ```
pub(crate) fn the_push_itself(
    forward: &crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::PushForward,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> PushOutcome {
    let (Some(prefix), Some(region)) = (
        forward.arguments.get(..forward.subcommand_index),
        forward.arguments.get(forward.subcommand_index + 1..),
    ) else {
        return PushOutcome::Ended(1);
    };
    // The parent uploads the LFS objects first, as one child of its own; the push, the probe and the merge push below
    //  carry no hook and start from the unchanged arguments.
    if forward.lfs
        && let Some(code) = upload_first(&InteractiveUpload {
            prefix,
            region,
            real_git: forward.real_git.as_path(),
            environment: forward.environment.as_slice(),
            overlay: forward.overlay.as_slice(),
            settings: forward.lfs_settings.as_deref(),
            destination: forward.lfs_destination.as_ref(),
        })
    {
        return PushOutcome::Ended(code);
    }
    // What: The death by a signal is kept beside the status the stacking decision reads.
    // Why:  A push the person's Git was killed in failed, and the stacking decision takes a status, so a shell's 128 +
    //       the signal is what it reads; a push stacking does not take over must still end the way native Git's caller
    //       sees it, so the signal itself is kept for that end
    //       (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`, finding 4 of the round-4 review).
    // What: the remote-tracking values of the references this push sends are noted before Git reads the remote.
    // Why:  the note tells a move during the push from a deliberate decline that left the remote where it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noted = held !== 'leftToGit' ? noteRemoteTrackingValues(git) : new Map();
    // ```
    let cwd: Option<std::path::PathBuf> = forward.start_directory.clone();
    let mut git_before_push: Option<PushGit> = None;
    if let Some(directory) = cwd.as_ref() {
        let overlayed: Vec<(OsString, OsString)> =
            environment_with_overlay(forward.environment.as_slice(), forward.overlay.as_slice());
        let environment: Vec<(OsString, OsString)> = environment_with_overlay(
            overlayed.as_slice(),
            forward.repository_environment.as_slice(),
        );
        git_before_push = Some(PushGit {
            real_git: forward.real_git.clone(),
            cwd: directory.clone(),
            environment,
            lfs: false,
        });
    }
    let noted: NotedRemoteTracking = if forward.held != HeldJudgement::LeftToGit {
        match git_before_push.as_ref() {
            Some(git) => note_remote_tracking_values(git),
            None => NotedRemoteTracking::new(),
        }
    } else {
        NotedRemoteTracking::new()
    };
    let mut signalled: Option<i32> = None;
    let code: i32 = match run_forwarded_git(
        forward.real_git.as_path(),
        forward.arguments.as_slice(),
        forward.overlay.as_slice(),
        forward.copy.as_deref(),
        forced_arm,
    ) {
        ForwardedRun::Ran(0) => return PushOutcome::Ended(0),
        ForwardedRun::Ran(code) => code,
        ForwardedRun::Killed(signal) => {
            signalled = Some(signal);
            crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::SIGNAL_EXIT_BASE + signal
        }
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            // Terminal output error: there is nowhere left to report a failure to write a diagnostic.
            let _written = std::io::stderr().write_all(stderr.as_bytes());
            return PushOutcome::Ended(code);
        }
    };
    // A push stacking does not integrate keeps the death of its Git: the caller's `wait` sees the signal and a shell
    //  reports 128 + the signal, as the plain forward's caller does.
    let ended: i32 = match signalled {
        Some(signal) => crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::end_as_git_ended(signal),
        None => code,
    };
    if !forward.stack && forward.held == HeldJudgement::LeftToGit {
        return PushOutcome::Ended(ended);
    }
    // The directory the command was started in, which the forward carried; nothing to name leaves the status as it is.
    let Some(git) = git_before_push else {
        return PushOutcome::Ended(code);
    };
    return PushOutcome::Failed {
        git,
        prefix: prefix.to_vec(),
        region: region.to_vec(),
        code,
        stack: forward.stack,
        held: forward.held,
        noted,
    };
}

/// What:
///  Run the typed push once more,
///  with the same words and streams,
///  and answer with its status.
/// Why:
///   Git records no upstream for a reference the destination refused,
///  and does record it for one it finds up to date;
///  the LFS objects went up before the first run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSamePushAgain(forward, forcedArm): number
/// ```
pub(crate) fn the_same_push_again(
    forward: &crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::PushForward,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> i32 {
    return the_push_again_with_arguments(forward, forward.arguments.as_slice(), forced_arm);
}

/// What:
///  Run the person's push again with the same streams and the arguments given.
/// Why:
///   A push that repeats only its refused references keeps the settlement,
///  the environment and the streams of the push it repeats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePushAgainWithArguments(forward, arguments, forcedArm): number
/// ```
pub(crate) fn the_push_again_with_arguments(
    forward: &crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::PushForward,
    arguments: &[OsString],
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> i32 {
    // What: `match` picks by which way the run ended and binds what that way carries.
    // Why:  A status, a signal and a start that failed each end this command differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = runForwardedGit(forward, arguments);
    // ```
    return match run_forwarded_git(
        forward.real_git.as_path(),
        arguments,
        forward.overlay.as_slice(),
        forward.copy.as_deref(),
        forced_arm,
    ) {
        ForwardedRun::Ran(code) => code,
        ForwardedRun::Killed(signal) => crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::end_as_git_ended(signal),
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            // Terminal output error: there is nowhere left to report a failure to write a diagnostic.
            let _written = std::io::stderr().write_all(stderr.as_bytes());
            code
        }
    };
}

/// What:
///  Whether one update of a re-probed push finds its destination already holding the object it sends.
/// Why:
///   A destination that holds the value an update sends leaves nothing to publish,
/// so a failed push whose every update is like that delivered everything it was asked to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const alreadyHoldsItsObject = (update) => update.remoteOid === update.localOid;
/// ```
pub(crate) fn already_holds_its_object(update: &PushUpdate) -> bool {
    return update.remote_oid == update.local_oid;
}

/// What:
///  The local branch ref a failed push sent from,
///  or nothing for a detached `HEAD` or a source that names no branch.
/// Why:
///   The branch that follows the published merge and the conflict advice name the pushed branch,
///  never the destination ref a `HEAD:main` push spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceBranchRef(git, localRef): string | undefined;
/// ```
pub(crate) fn source_branch_ref(
    git: &PushGit,
    local_ref: &str,
) -> Option<String> {
    let arguments: Vec<OsString> = argv(&["rev-parse", "--symbolic-full-name", local_ref]);
    return match run_query(git, arguments.as_slice()) {
        Ok(answer) if answer.code == Some(0) => {
            let printed: String = String::from_utf8_lossy(&answer.stdout).trim().to_owned();
            if printed.starts_with("refs/heads/") {
                Some(printed)
            } else {
                None
            }
        }
        Ok(_) => None,
        Err(error) => {
            debug(
                TAG,
                &format!("the source branch of the failed push could not be read: {error}"),
            );
            None
        }
    };
}
