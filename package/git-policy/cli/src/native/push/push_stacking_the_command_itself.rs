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

/// The coordinator's Git,
/// and its read-only query runner.
use crate::auto_push_single_flight::{
    PushGit,
    run_query,
};
/// The environment of a Git child.
use crate::child_environment::environment_with_overlay;
/// The check that the upload can start,
/// what the upload sends,
/// and its run.
use crate::lfs_interactive::{
    InteractiveUpload,
    upload_first,
};
/// The destination and object names the push would send.
use crate::manual_push_probe::PushUpdate;
/// The settled or plain run of the forwarded command.
use crate::worktree_copy_forward::{
    ForwardedRun,
    run_forwarded_git,
};
/// Owned OS strings for Git arguments.
use std::ffi::OsString;
/// Standard error as a writable stream.
use std::io::Write;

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
    forward: &crate::action::PushForward,
    forced_arm: &dyn crate::foundation::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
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
            crate::forwarding::SIGNAL_EXIT_BASE + signal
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
        Some(signal) => crate::forwarding::end_as_git_ended(signal),
        None => code,
    };
    if !forward.stack {
        return PushOutcome::Ended(ended);
    }
    // The directory the command was started in, which the forward carried; nothing to name leaves the status as it is.
    let Some(cwd) = forward.start_directory.clone() else {
        return PushOutcome::Ended(code);
    };
    let git = PushGit {
        real_git: forward.real_git.clone(),
        cwd,
        environment: environment_with_overlay(
            forward.environment.as_slice(),
            forward.overlay.as_slice(),
        ),
        lfs: false,
    };
    return PushOutcome::Failed {
        git,
        prefix: prefix.to_vec(),
        region: region.to_vec(),
        code,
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
///  The branch HEAD names,
/// or nothing for a detached HEAD.
/// Why:
///   The branch follows the published merge when it can;
/// a detached HEAD stays where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await git(['symbolic-ref', '--quiet', 'HEAD'])).stdout.trim() || undefined
/// ```
pub(crate) fn checked_out_branch(git: &PushGit) -> Option<String> {
    let arguments: Vec<OsString> = ["symbolic-ref", "--quiet", "HEAD"]
        .iter()
        .map(OsString::from)
        .collect();
    let output = run_query(git, &arguments).ok()?;
    if output.code != Some(0) {
        return None;
    }
    let name = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if name.is_empty() {
        return None;
    }
    return Some(name);
}
