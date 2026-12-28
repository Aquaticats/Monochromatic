//! What:
//!  What a coordinated run does before its command and after it:
//!  the watch of the branch a commit-adding command may move,
//!  the marks of the rules text a worktree-moving command may change,
//!  and the status every ending of the run answers with.
//! Why:
//!  A coordinated run is a step of the top level
//!  (`index_writer_forward_step.rs`);
//!  the reads that must happen before the command runs and the work that follows its status
//!  sit beside the step in a file of their own,
//!  because a step that is also the whole of that work is longer than the linter allows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = addsCommits(command) ? watchForward(forward) : undefined;
//! const code = theEndOfTheRun(run, forward, watch, rulesMark);
//! ```

/// Changed rules text is compiled after a command that moves the worktree.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_rules_text_change_warm::RulesTextMark;
/// The command a forwarded action resolved to.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::ResolvedCommand;
/// Ending this process the way Git ended.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::end_as_git_ended;
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::handing_a_push_to_the_commit_service::hand_over_if_ahead;
/// The watch of a branch a command that adds commits may have moved,
/// and the hand-over it makes.
#[cfg(unix)]
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_watched_branch::{
    TipWatch,
    try_watch_tip,
};

/// What became of the command itself,
/// and the forward the run was given.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::{
    CoordinatedForward,
    CoordinatedRun,
    ForwardedRun,
};
/// The failure event rendered for standard error.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::{
    EngineFailureCode,
    render_engine_failure,
};
/// The notice naming what a command overwrote outside the worktree.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_outside_overwritten::outside_watch_notice;
/// The record a decision about a hand-over leaves.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::log_of_push_trigger_decisions::{
    Decision,
    Origin,
    Outcome,
    record_decision,
};
/// Where the worktree and its repository are.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// A settled or plain run of the forwarded command.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::run_forwarded_git;
/// An argument or an environment value as the operating system spells it.
use std::ffi::OsString;
/// Standard error as a writable stream.
use std::io::Write;
/// Native paths:
/// a borrowed `Path` where a function only reads one,
/// and an owned `PathBuf` where this file keeps one.
use std::path::{
    Path,
    PathBuf,
};

/// A watch of a branch where no file system reader can start one.
#[cfg(not(unix))]
struct TipWatch;

/// Without file system readers for this platform,
/// no branch is watched.
#[cfg(not(unix))]
pub(crate) fn watch_forward(_forward: &CoordinatedForward) -> Option<TipWatch> {
    return None;
}

/// Without file system readers for this platform,
/// nothing is handed over.
#[cfg(not(unix))]
fn hand_over_if_ahead(
    _watch: &TipWatch,
    _command: &str,
    _stderr: &mut dyn Write,
) {
}

/// What:
///  Whether a resolved command adds commits to the branch that the owner wants pushed like a commit:
/// a merge,
/// a pull,
/// a cherry-pick,
/// a revert or an applied patch.
/// Why:
///   A rebase is left out,
/// because a rebased branch would need a forced push;
/// the tip check then also leaves out the rebase a pull runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addsCommits(command: ResolvedGitCommand): boolean;
/// ```
pub(crate) fn adds_commits(command: &ResolvedCommand) -> bool {
    return command.is_builtin()
        && matches!(
            command.word(),
            b"merge" | b"pull" | b"cherry-pick" | b"revert" | b"am"
        );
}

/// The command word a trigger record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const word = command.word().toString();
/// ```
pub(crate) fn trigger_command(command: &ResolvedCommand) -> String {
    return String::from_utf8_lossy(command.word()).into_owned();
}

/// What:
///  The branch watch of a coordinated forward,
///  started in the worktree the command runs in.
/// A watch that cannot start leaves a record naming the step,
/// in the common Git directory the wrapper already resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchForward(forward: CoordinatedForward): TipWatch | undefined;
/// ```
#[cfg(unix)]
pub(crate) fn watch_forward(forward: &CoordinatedForward) -> Option<TipWatch> {
    let (root, common): (PathBuf, PathBuf) = match &forward.identity {
        WorktreeIdentity::MainWorktree {
            worktree_root,
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            worktree_root,
            common_dir,
            ..
        } => (worktree_root.clone(), common_dir.clone()),
        WorktreeIdentity::OutsideWorktree
        | WorktreeIdentity::BareRepository {
            ..
        } => return None,
    };
    return match try_watch_tip(
        root.as_path(),
        forward.real_git.as_path(),
        forward.overlay.as_slice(),
        forward.environment.as_slice(),
    ) {
        Ok(watch) => Some(watch),
        Err(declined) => {
            // The watch could not start, so no branch is known; the worktree is.
            let git_dir: PathBuf = match &forward.identity {
                WorktreeIdentity::MainWorktree {
                    git_dir,
                    ..
                }
                | WorktreeIdentity::LinkedWorktree {
                    git_dir,
                    ..
                } => git_dir.clone(),
                WorktreeIdentity::OutsideWorktree
                | WorktreeIdentity::BareRepository {
                    ..
                } => common.clone(),
            };
            record_decision(&Decision {
                common_dir: Some(common.as_path()),
                origin: Some(Origin {
                    worktree: root.as_path(),
                    git_dir: git_dir.as_path(),
                }),
                command: trigger_command(&forward.command).as_str(),
                outcome: Outcome::Declined,
                reason: declined.reason,
                detail: declined.detail.as_str(),
                branch: None,
            });
            None
        }
    };
}

/// What:
///  What runs once the coordinated command has ended:
///  the rules text is compiled again when a worktree-moving command changed it,
///  and a branch a commit-adding command moved is pushed when the policy says so.
/// Why:
///   Both are the wrapper's work after Git,
///  and neither may turn a made command into a failed one,
///  so every answer of them is only printed or recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterTheRun(forward, watch, rulesMark, code): number
/// ```
pub(crate) fn after_the_run(
    forward: &CoordinatedForward,
    watch: Option<&TipWatch>,
    rules_mark: Option<&RulesTextMark>,
    code: i32,
) -> i32 {
    if code == 0
        && let Some(mark) = rules_mark
    {
        let _asked: bool = mark.ask_if_changed();
    }
    if let Some(found) = watch {
        if code == 0 {
            hand_over_if_ahead(
                found,
                trigger_command(&forward.command).as_str(),
                &mut std::io::stderr(),
            );
        } else {
            // The watch holds the branch and its tip from before the command, which a reader needs to tell which merge failed.
            record_decision(&Decision {
                common_dir: Some(found.common_dir()),
                origin: Some(found.origin()),
                command: trigger_command(&forward.command).as_str(),
                outcome: Outcome::Declined,
                reason: "command-failed",
                detail: format!(
                    "Git exited with status {code}; {} was at {} before the command",
                    found.branch_ref(),
                    found.tip_before()
                )
                .as_str(),
                branch: Some(found.branch_ref()),
            });
        }
    }
    return code;
}

/// What:
///  The ending a command takes when nothing of it needed the wrapper around it:
///  the person's own ending,
///  which relays a typed network command and otherwise replaces this process with their Git.
/// Why:
///   The file that knows how to become Git stands in the invocation folder,
///  and this file may not name that folder,
///  so the caller that holds the ending hands it in as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePersonsEnding = (git: string, argv: ReadonlyArray<string>, env: ReadonlyArray<[string, string]>) => number;
/// ```
pub(crate) type ThePersonsEnding = fn(&Path, &[OsString], &[(OsString, OsString)]) -> i32;

/// What:
///  The status a coordinated run ends with when nothing more follows:
///  a status passes through,
///  a signal ends this process the way it ended Git,
///  a failed run prints what it explains,
///  and a run that needed no coordination either runs as a child or becomes Git itself.
/// Why:
///   Everything the command itself decided is answered here,
///  before the second pass is asked and before a finish is entered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEndOfTheRun(run, forward, watch, rulesMark, ending): number
/// ```
pub(crate) fn the_end_of_the_run(
    run: CoordinatedRun,
    forward: &CoordinatedForward,
    watch: Option<&TipWatch>,
    rules_mark: Option<&RulesTextMark>,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
    ending: ThePersonsEnding,
) -> i32 {
    let code: i32 = match run {
        CoordinatedRun::Ran(code) => code,
        CoordinatedRun::Killed(signal) => end_as_git_ended(signal),
        CoordinatedRun::Failed {
            stderr,
            code,
        } => {
            // Terminal output error: the words of the failure are advisory; the status carries the result.
            let _said = std::io::stderr().write_all(stderr.as_bytes());
            code
        }
        CoordinatedRun::NotCoordinated if watch.is_some() => {
            return after_the_run(
                forward,
                watch,
                rules_mark,
                crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_run_forwarded_actions::finish_forwarded(
                    run_forwarded_git(
                        forward.real_git.as_path(),
                        forward.arguments.as_slice(),
                        forward.overlay.as_slice(),
                        None,
                        forced_arm,
                    ),
                ),
            );
        }
        CoordinatedRun::NotCoordinated => {
            // What: nothing of this command needed the wrapper around it, so the person's own ending is asked for it.
            // Why:  The relay a typed network command gets and the process replacement are the program's one ending,
            //       which the caller hands in because this file may not name the folder that holds it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return afterTheRun(forward, watch, rulesMark, ending(forward.realGit, forward.arguments, forward.overlay));
            // ```
            return after_the_run(
                forward,
                watch,
                rules_mark,
                ending(
                    forward.real_git.as_path(),
                    forward.arguments.as_slice(),
                    forward.overlay.as_slice(),
                ),
            );
        }
    };
    return after_the_run(forward, watch, rules_mark, code);
}

/// What:
///  Write the notice naming the files and links a command overwrote outside the worktree,
///  after Git has run.
/// Why:
///  The pre-run look recorded what stood there;
///  comparing the records now names only what Git replaced and says nothing when it failed before writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeOutsideWatchNotice(forward.outsideWatch);
/// ```
pub(crate) fn write_outside_watch_notice(
    standing: Option<&[crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry]>
) {
    if let Some(files) = standing
        && let Some(notice) = outside_watch_notice(files)
    {
        let _written = std::io::stderr().write_all(notice.as_bytes());
    }
}

/// What:
///  The coordinated run that a forwarded run stands for.
/// Why:
///   Both report the same two endings,
/// so the status and the failure text pass through unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the same exit status or the same failure text
/// ```
pub(crate) fn from_forwarded(run: ForwardedRun) -> CoordinatedRun {
    // `match` on the ending: a status, or a failure with its own text.
    match run {
        ForwardedRun::Ran(code) => return CoordinatedRun::Ran(code),
        // What: A Git that a signal ended stays a death by that signal.
        // Why:  This run kept a process around Git, so it cannot simply be Git's own process; the caller ends itself
        //       by the same signal once the run has returned (`end_as_git_ended`). Reporting 128 + the signal here made a
        //       caller see a normal exit with that status, where native Git's caller sees `WIFSIGNALED`
        //       (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`, finding 4 of the round-1 review).
        ForwardedRun::Killed(signal) => return CoordinatedRun::Killed(signal),
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            return CoordinatedRun::Failed {
                stderr,
                code,
            };
        }
    }
}

/// What:
///  The engine failure a command that could not start reports.
/// Why:
///   A location or version that could not be read stops the command with the engine failure's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renderPolicyEvents([createEngineFailureEvent({ code, message })])
/// ```
pub(crate) fn failed_with(
    code: EngineFailureCode,
    message: &str,
) -> CoordinatedRun {
    return CoordinatedRun::Failed {
        stderr: render_engine_failure(0, code, message),
        code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
    };
}
