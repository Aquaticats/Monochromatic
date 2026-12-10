//! What:
//!  The facts the runs of this folder share,
//!  and the one start they all report:
//!  the words a stopped step is named with,
//!  the repository directories every query of this route reads,
//!  and the plain start of real Git that reports how the run ended.
//! Why:
//!  Each of these is a fact the runs of this folder share,
//!  so every one of them is written once at the bottom of the route,
//!  and no two files of it say the same thing twice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function commonDirectory(identity: WorktreeIdentity): string | undefined
//! function queryDirectory(identity: WorktreeIdentity): string
//! function wordsOf(arguments: string[]): string
//! function runPlainOf(owner: StartOwner, realGit: string, arguments: string[], overlay: [string, string][]): ForwardedRun
//! ```

use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::run_real_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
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
pub(crate) fn common_directory(identity: &WorktreeIdentity) -> Option<&Path> {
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
pub(crate) fn words_of(arguments: &[OsString]) -> String {
    let mut text: String = String::new();
    for (index, word) in arguments.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        text.push_str(monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(word.as_bytes()).as_str());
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
    match crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::relay_when_ssh_carries(
        real_git, arguments, overlay, owner,
    ) {
        Some(Ok(ending)) => {
            return match ending {
                crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::TypedNetworkCommandEnding::Ran(code) => {
                    ForwardedRun::Ran(code)
                }
                crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::TypedNetworkCommandEnding::Signalled(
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
                code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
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
                code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
            };
        }
    }
}
