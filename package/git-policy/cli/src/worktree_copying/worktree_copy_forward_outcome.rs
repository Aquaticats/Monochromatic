//! What:
//!  How one forwarded run ended,
//!  the words a stopped step is named with,
//!  the repository directories every query of this route reads,
//!  and the plain start of real Git that reports that ending.
//! Why:
//!  Each of these is a fact the runs of this folder share,
//!  so every one of them is written once at the bottom of the route.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ForwardedRun = { kind: 'ran'; code: number } | { kind: 'killed'; signal: number } | { kind: 'failed'; stderr: string; code: number };
//! ```

use crate::foundation::a_finished_command::ForwardedRun;
use crate::invocation::forwarding::run_real_git;
use crate::invocation::hooks_off::StartOwner;
use crate::process::child_awaited_until_it_exits_the_stop_or_the_ceiling::ChildOutcome;
use crate::worktree::worktree_identity::WorktreeIdentity;
use crate::worktree_copying::worktree_copy::GitStatus;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The repository's common Git directory,
///  which owns the registrations a sweep reads and the record of a worktree this program made.
/// Why:
///   Both jobs write beside the registrations,
///  and a bare repository has a common directory too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// identity.commonDir
/// ```
#[cfg(unix)]
pub(super) fn common_directory(identity: &WorktreeIdentity) -> Option<&Path> {
    // `match` on the repository shape: only a place outside a repository has none.
    match identity {
        WorktreeIdentity::MainWorktree {
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            common_dir,
            ..
        }
        | WorktreeIdentity::BareRepository {
            common_dir,
            ..
        } => return Some(common_dir.as_path()),
        WorktreeIdentity::OutsideWorktree => return None,
    }
}

/// What:
///  The directory the repository queries of the copy run in.
/// Why:
///   Every query names absolute paths,
/// so any directory of the repository works;
/// the worktree root exists whenever
///  the identity has a worktree,
/// and a bare repository's common directory is itself a repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// identity.effectiveCwd
/// ```
#[cfg(unix)]
pub(super) fn query_directory(identity: &WorktreeIdentity) -> PathBuf {
    // `match` on the repository shape: a worktree root, or the bare repository's directory.
    match identity {
        WorktreeIdentity::MainWorktree {
            worktree_root,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            worktree_root,
            ..
        } => return worktree_root.clone(),
        WorktreeIdentity::BareRepository {
            common_dir,
            ..
        } => return common_dir.clone(),
        WorktreeIdentity::OutsideWorktree => return PathBuf::new(),
    }
}

/// What:
///  The words of a step as one line for a message,
/// each quoted the way a shell reads it.
/// Why:
///   A stopped step is named by the command it ran,
/// so a person can run it again,
/// and a word holding
///  a space,
/// a `$` or a quote has to reach their shell as one word and no expansion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// arguments.map((word) => shellQuote(word)).join(' ')
/// ```
pub(super) fn words_of(arguments: &[OsString]) -> String {
    let mut text: String = String::new();
    for (index, word) in arguments.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        text.push_str(crate::worktree::shell_quote::shell_quote(word.as_bytes()).as_str());
    }
    return text;
}

/// What:
///  Runs real Git as a child with the given variables and reports how it ended,
/// for `owner`.
/// Why:
///   One start for the plain and the settled runs,
/// so both report an unstartable Git the same way,
/// and the caller names whose Git it runs
///  instead of choosing the options here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await nanoSpawn(gitPath, args, { env, stdio: 'inherit' });
/// ```
pub(super) fn run_plain_of(
    owner: StartOwner,
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> ForwardedRun {
    // What: A typed network command whose remote ssh carries relays Git's error stream and names the next step after a refusal.
    // Why:  Every child this route starts reaches Git here, the fetch a merging `pull` runs for the wrapper's own work included,
    //       and a command ssh does not carry keeps the inherited streams it always had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relayed = relayWhenSshCarries(git, argv, env, owner); if (relayed?.value) return forwardedRun(relayed.value);
    // ```
    #[cfg(unix)]
    match crate::invocation::typed_network_command_relay::relay_when_ssh_carries(
        real_git, arguments, overlay, owner,
    ) {
        Some(Ok(ending)) => {
            return match ending {
                crate::invocation::typed_network_command_relay::TypedNetworkCommandEnding::Ran(code) => {
                    ForwardedRun::Ran(code)
                }
                crate::invocation::typed_network_command_relay::TypedNetworkCommandEnding::Signalled(
                    signal,
                ) => ForwardedRun::Killed(signal),
            };
        }
        Some(Err(error)) => {
            return ForwardedRun::Failed {
                stderr: format!(
                    "monochromatic-git-policy-cli: cannot start {}: {error}\n",
                    real_git.display()
                ),
                code: crate::foundation::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
            };
        }
        None => {}
    }
    // `match` on the start result: the status is Git's, the death by a signal is Git's own too, and an unstartable Git
    //  is an engine failure.
    match run_real_git(real_git, arguments, overlay, owner) {
        Ok(ChildOutcome::Exited(code)) => return ForwardedRun::Ran(code),
        // What: A Git that a signal ended stays a death by that signal.
        // Why:  This route keeps a process around Git, so the death comes back as a value; flattening it into 128 + the
        //       signal made the caller see a normal exit where native Git's caller sees `WIFSIGNALED`
        //       (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`, finding 3 of the round-2 review).
        Ok(ChildOutcome::Signaled(signal)) => return ForwardedRun::Killed(signal),
        Err(error) => {
            return ForwardedRun::Failed {
                stderr: format!(
                    "monochromatic-git-policy-cli: cannot start {}: {error}\n",
                    real_git.display()
                ),
                code: crate::foundation::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
            };
        }
    }
}

/// What:
///  A Git step's ending as the copy route's own record of its status.
///       `GitStatus` holds an `Option<i32>` (sibling of a plain `i32`),
///  absent when a signal ended Git.
/// Why:
///   The clone route's runner hands its caller a status and not an ending,
///  and this is the one place that turns the second into the first,
///  so a run a signal ended stays a run with no code,
///  rather than becoming `128 + signal`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statusOf = (ending: ChildOutcome): GitStatus => ('exited' in ending ? { code: ending.exited } : { code: null });
/// ```
pub(crate) fn status_of(ending: ChildOutcome) -> GitStatus {
    // What: `match` picks the variant of the ending and binds the number it carries.
    // Why:  A child killed by a signal has no exit code, and a status that wrote one would read as an ordinary run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'exited' in ending ? { code: ending.exited } : { code: null };
    // ```
    match ending {
        // What: `Some(code)` is the present variant of `Option`, carrying the exit code.
        // Why:  Git called `exit` with this code, so the status states it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { code: ending.exited };
        // ```
        ChildOutcome::Exited(code) => {
            return GitStatus {
                code: Some(code),
            };
        }
        // What: `None` is the absent variant of `Option`, which states that there is no code at all.
        // Why:  A signal ended Git, and a code the wrapper invented here would hide that from the step's reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { code: null };
        // ```
        ChildOutcome::Signaled(_signal) => {
            return GitStatus {
                code: None,
            };
        }
    }
}
