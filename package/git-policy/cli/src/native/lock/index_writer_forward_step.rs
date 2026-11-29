//! What:
//!  A coordinated forwarded index writer as a step:
//!  run the command as a child,
//!  read what it left when it stopped on a conflict,
//!  and hand the commands that end the operation to the top level.
//! Why:
//!  A writer competes for the index only through Git's own `index.lock`,
//! as it does without the wrapper;
//! the one holder that is waited for is the commit service,
//!  whose hold ends by itself.
//!  The wrapper stays alive around Git so that a run the service beat to the lock can be started again,
//!  so that a merge the staged index would make Git refuse can be completed,
//!  and so that a merge,
//!  rebase,
//!  cherry-pick or revert that stopped on a conflict gets the word-level second pass
//!  and is then ended the way a clean run ends.
//!  Only the top level runs a command,
//!  so the commands that end the operation are handed up,
//!  and what runs on the status of each stays in this file
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let state = started(forward, watchOfTheBranch, marksOfTheRulesText);
//! while (true) {
//!   const answer = coordinatedStep(state, lastCode, finishes);
//!   if ('done' in answer) return answer.done;
//!   lastCode = await runTheCommand(answer.command);
//!   state = answer.resume;
//! }
//! ```

/// The command a step hands the top level to run next.
use crate::a_command_to_run_next::NextCommand;
/// The second measurement of an abort or a skip,
/// owed immediately before Git starts.
use crate::abort_recheck::recheck_before_the_command;
/// The status a usage, configuration or wrapper failure ends with.
use crate::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// The watch of a branch a command that adds commits may have moved,
/// and the hand-over it makes.
#[cfg(unix)]
use crate::auto_push_trigger::{
    TipWatch,
    hand_over_if_ahead,
    try_watch_tip,
};
/// Changed rules text is compiled after a command that moves the worktree.
use crate::entry_rules_text_change_warm::{
    RulesTextMark,
    mark_rules_text,
};
/// The command a forwarded action resolved to.
use crate::forwarded_command::ResolvedCommand;
/// Ending this process the way Git ended, and becoming Git.
use crate::forwarding::{
    end_as_git_ended,
    replace_process_with_real_git,
};
/// What became of the command itself,
/// and the run that reads it.
use crate::index_writer_forward::{
    BeforeTheSecondPass,
    CoordinatedForward,
    CoordinatedRun,
    run_coordinated_forward,
    swept_after_a_merge,
};
/// How many finishes are entered and have not answered.
use crate::merge_second_pass_finish_nesting::FinishingDepth;
/// The finish of a stopped operation,
/// its step,
/// and what that step answers with.
use crate::merge_second_pass_finish_step::{
    FinishAnswer,
    finishing_step,
};
/// What the second pass answers,
/// and the words a finish that failed adds.
use crate::merge_second_pass_worktree::{
    Resolution,
    Watch,
    resolve_after,
    the_words_of_a_failed_finish,
};
/// The record a decision about a hand-over leaves.
use crate::push_trigger_log::{
    Decision,
    Origin,
    Outcome,
    record_decision,
};
/// The branch as the merge found it,
/// for the sweep after it landed.
use crate::transaction_git::GitContext;
/// A settled or plain run of the forwarded command.
use crate::worktree_copy_forward::run_forwarded_git;
/// Where the worktree and its repository are.
use crate::worktree_identity::WorktreeIdentity;
use crate::worktree_landed_after_a_merge::LandedWindow;
/// Standard error as a writable stream,
/// and native paths.
use std::io::Write;
use std::path::PathBuf;

/// What:
///  What the coordinated run is doing,
///  carried from one step to the next.
/// Why:
///   The run is a step because the commands that end a stopped operation are the top level's to run;
///  everything else it keeps is what the work after those commands reads:
///  the forward itself,
///  the watch of the branch a hand-over needs,
///  the marks of the rules text,
///  and the branch as a merge found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CoordinatedForwardStep = { forward: CoordinatedForward; watch?: TipWatch; rulesMark?: RulesTextMark; mergeWindow?: [GitContext, LandedWindow]; stage: Stage };
/// ```
pub(crate) struct CoordinatedForwardStep {
    /// What the command is and where it runs.
    forward: Box<CoordinatedForward>,
    /// The watch of the branch a command that adds commits may have moved.
    watch: Option<TipWatch>,
    /// What the rules text was before a command that moves the worktree.
    rules_mark: Option<RulesTextMark>,
    /// The branch as a merge found it,
    /// and nothing when this command was no merge.
    merge_window: Option<(GitContext, LandedWindow)>,
    /// Where the step stands.
    stage: Stage,
}

/// What the coordinated run is doing now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stage = { kind: 'the command' } | { kind: 'ending'; unfinished: UnfinishedOperation };
/// ```
enum Stage {
    /// The command the person typed has not run.
    TheCommand,
    /// A finish is ending the stopped operation.
    Ending {
        /// The finish,
        /// and what its words read.
        unfinished: Box<crate::merge_second_pass_worktree::UnfinishedOperation>,
    },
}

/// What:
///  What a coordinated run answers the top level with.
/// Why:
///   A `Done` is the status the command ends with,
///  and a `RunThis` is the next command of the ending,
///  with the state to resume from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CoordinatedStep = { done: number } | { runThis: { command: NextCommand; resume: CoordinatedForwardStep } };
/// ```
pub(crate) enum CoordinatedStep {
    /// The run ended with this status.
    Done(i32),
    /// Run this command,
    /// then enter the run again with its status.
    RunThis {
        /// The command to run.
        command: NextCommand,
        /// What the run goes on with once that command answered.
        resume: Box<CoordinatedForwardStep>,
    },
}

/// What:
///  Whether a resolved command adds commits to the branch that the owner wants pushed like a commit:
/// a merge,
/// a pull,
/// a
///  cherry-pick,
/// a revert or an applied patch.
/// Why:
///   A rebase is left out,
/// because a rebased branch would need a forced push;
/// the tip check then also leaves out the
///  rebase a pull runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addsCommits(command: ResolvedGitCommand): boolean;
/// ```
fn adds_commits(command: &ResolvedCommand) -> bool {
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
fn trigger_command(command: &ResolvedCommand) -> String {
    return String::from_utf8_lossy(command.word()).into_owned();
}

/// Without file system readers for this platform,
/// no branch is watched.
#[cfg(not(unix))]
struct TipWatch;

/// Without file system readers for this platform,
/// no branch is watched.
#[cfg(not(unix))]
fn watch_forward(_forward: &CoordinatedForward) -> Option<TipWatch> {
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
fn watch_forward(forward: &CoordinatedForward) -> Option<TipWatch> {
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
fn after_the_run(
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
/// function theEndOfTheRun(run, forward, watch, rulesMark): number
/// ```
fn the_end_of_the_run(
    run: CoordinatedRun,
    forward: &CoordinatedForward,
    watch: Option<&TipWatch>,
    rules_mark: Option<&RulesTextMark>,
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
                crate::invocation::entry_run_forwarded_actions::finish_forwarded(
                    run_forwarded_git(
                        forward.real_git.as_path(),
                        forward.arguments.as_slice(),
                        forward.overlay.as_slice(),
                        None,
                    ),
                ),
            );
        }
        CoordinatedRun::NotCoordinated => {
            // The same second measurement the plain forward makes, immediately before the process becomes Git.
            let refusal: Option<String> = recheck_before_the_command();
            if let Some(text) = refusal.as_deref() {
                // Terminal output error: the refusal's own words are what the person reads.
                let _said = std::io::stderr().write_all(text.as_bytes());
                return crate::action::REJECTED_EXIT_CODE;
            }
            // What: A typed network command whose remote ssh carries relays Git's error stream here too; the
            //       coordination is not what decides it, so the relay asks before the process becomes Git.
            // Why:  A `pull` outside the coordination's reach is still one of the four commands the decision covers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const relayed = relayWhenSshCarries(git, argv, env, 'person'); if (relayed?.ran !== undefined) return relayed.ran;
            // ```
            #[cfg(unix)]
            match crate::typed_network_command_relay::relay_when_ssh_carries(
                forward.real_git.as_path(),
                forward.arguments.as_slice(),
                forward.overlay.as_slice(),
                crate::hooks_off::StartOwner::Person,
            ) {
                Some(Ok(ending)) => return ending.exit_code(),
                Some(Err(error)) => {
                    // Terminal output error: the status carries the result.
                    let _said = std::io::stderr().write_all(
                        format!(
                            "monochromatic-git-policy-cli: cannot start {}: {error}\n",
                            forward.real_git.display()
                        )
                        .as_bytes(),
                    );
                    return ENGINE_FAILURE_EXIT_CODE;
                }
                None => {}
            }
            let error: std::io::Error = replace_process_with_real_git(
                forward.real_git.as_path(),
                forward.arguments.as_slice(),
                forward.overlay.as_slice(),
            );
            // Terminal output error: the status carries the result; the process could not become Git.
            let _said = std::io::stderr().write_all(
                format!(
                    "monochromatic-git-policy-cli: cannot start {}: {error}\n",
                    forward.real_git.display()
                )
                .as_bytes(),
            );
            ENGINE_FAILURE_EXIT_CODE
        }
    };
    return after_the_run(forward, watch, rules_mark, code);
}

/// What:
///  A coordinated forward begun:
///  the two reads that must happen before the command are taken,
///  and the state that runs the command and everything after it is made.
/// Why:
///   The tip watch and the rules mark must be read before the command runs,
///  so a command that moved the branch or the worktree is answered afterwards;
///  and the command itself is the first thing the state is asked for,
///  so a caller only has to hand the state to the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCoordinatedRunStarted(forward: CoordinatedForward): CoordinatedForwardStep
/// ```
pub(crate) fn a_coordinated_run_started(
    forward: Box<CoordinatedForward>
) -> Box<CoordinatedForwardStep> {
    // A command that adds commits keeps the wrapper alive around Git, so the push can be handed over once it succeeded.
    let watch: Option<TipWatch> = if adds_commits(&forward.command) {
        watch_forward(&forward)
    } else {
        None
    };
    // The rules text is read before and after only for the commands that move the worktree to other files.
    let rules_mark: Option<RulesTextMark> = mark_rules_text(&forward.command, &forward.identity);
    let step: CoordinatedForwardStep = CoordinatedForwardStep {
        forward,
        watch,
        rules_mark,
        merge_window: None,
        stage: Stage::TheCommand,
    };
    return Box::new(step);
}

/// What:
///  The run asked for its next thing:
///  run the command the person typed,
///  read what it left,
///  or hand up the next command of the finish that ends the operation.
/// Why:
///   The second pass reads the index once the command stopped,
///   a finish hands up each of its commands in turn,
///   and the sweep and the two after-run steps wait for that finish to answer,
///  so nothing is read after a command that has not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coordinatedStep(state: CoordinatedForwardStep, answered?: number, finishes): CoordinatedStep
/// ```
pub(crate) fn coordinated_step(
    state: Box<CoordinatedForwardStep>,
    answered: Option<i32>,
    finishes: &mut FinishingDepth,
) -> CoordinatedStep {
    let CoordinatedForwardStep {
        forward,
        watch,
        rules_mark,
        merge_window,
        stage,
    } = *state;
    match stage {
        Stage::TheCommand => {
            let (status, second_pass_watch, merge_window): (
                i32,
                Option<Watch>,
                Option<(GitContext, LandedWindow)>,
            ) = match run_coordinated_forward(&forward) {
                BeforeTheSecondPass::Ended(run) => {
                    return CoordinatedStep::Done(the_end_of_the_run(
                        run,
                        &forward,
                        watch.as_ref(),
                        rules_mark.as_ref(),
                    ));
                }
                BeforeTheSecondPass::Ran {
                    status,
                    watch: second_pass_watch,
                    merge_window,
                } => (status, second_pass_watch, merge_window),
            };
            // The second pass reads what the command left, and plans the finish that ends the operation.
            let resolution: Resolution = resolve_after(
                second_pass_watch.as_ref(),
                &forward,
                status,
                &mut std::io::stderr(),
                finishes,
            );
            let unfinished: Box<crate::merge_second_pass_worktree::UnfinishedOperation> =
                match resolution {
                    Resolution::Nothing => {
                        swept_after_a_merge(merge_window.as_ref(), &forward.identity, status);
                        return CoordinatedStep::Done(after_the_run(
                            &forward,
                            watch.as_ref(),
                            rules_mark.as_ref(),
                            status,
                        ));
                    }
                    Resolution::Handed(unfinished) => unfinished,
                };
            // A finish is entered, and its first command is what runs next.
            finishes.entered();
            let step: CoordinatedForwardStep = CoordinatedForwardStep {
                forward,
                watch,
                rules_mark,
                merge_window,
                stage: Stage::Ending {
                    unfinished,
                },
            };
            return hand_up_the_finish(Box::new(step), None, finishes);
        }
        Stage::Ending {
            unfinished,
        } => {
            let step: CoordinatedForwardStep = CoordinatedForwardStep {
                forward,
                watch,
                rules_mark,
                merge_window,
                stage: Stage::Ending {
                    unfinished,
                },
            };
            return hand_up_the_finish(Box::new(step), answered, finishes);
        }
    }
}

/// What:
///  Ask the finish for its next command,
///  or end it and run what follows in order:
///  the words of a finish that failed,
///  the sweep after a merge landed,
///  and the two after-run steps.
/// Why:
///   The order is the one a reader of a stopped merge expects:
///   what the index holds now,
///   then the worktrees the merge landed,
///   then the branch's hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handUpTheFinish(state, answered?, finishes): CoordinatedStep
/// ```
fn hand_up_the_finish(
    state: Box<CoordinatedForwardStep>,
    answered: Option<i32>,
    finishes: &mut FinishingDepth,
) -> CoordinatedStep {
    let CoordinatedForwardStep {
        forward,
        watch,
        rules_mark,
        merge_window,
        stage,
    } = *state;
    let Stage::Ending {
        unfinished,
    } = stage
    else {
        // What: a state that is not ending has no finish to ask.
        // Why:  A branch that carried on would run a finish that does not exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('no finish is ending here');
        // ```
        std::unreachable!("a coordinated run that is not ending has no finish to ask");
    };
    let crate::merge_second_pass_worktree::UnfinishedOperation {
        finishing: plan,
        left,
    } = *unfinished;
    return match finishing_step(plan, answered) {
        FinishAnswer::RunThis {
            command,
            resume,
        } => {
            let step: CoordinatedForwardStep = CoordinatedForwardStep {
                forward,
                watch,
                rules_mark,
                merge_window,
                stage: Stage::Ending {
                    unfinished: Box::new(crate::merge_second_pass_worktree::UnfinishedOperation {
                        finishing: resume,
                        left,
                    }),
                },
            };
            CoordinatedStep::RunThis {
                command,
                resume: Box::new(step),
            }
        }
        FinishAnswer::Done(ended) => {
            // What: the finish answered, so no finish is entered any more.
            // Why:  The depth the budget is compared with must be what it was before this finish was entered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // finishes.left();
            // ```
            finishes.left();
            // The finish's own words come first, then the sweep, then the hand-over the branch watch makes.
            the_words_of_a_failed_finish(&left, ended, &mut std::io::stderr());
            swept_after_a_merge(merge_window.as_ref(), &forward.identity, ended);
            CoordinatedStep::Done(after_the_run(
                &forward,
                watch.as_ref(),
                rules_mark.as_ref(),
                ended,
            ))
        }
    };
}
