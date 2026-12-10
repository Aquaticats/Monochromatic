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
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_command_to_run_next::NextCommand;
/// What the run carries from one step to the next.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::CoordinatedForward;
/// Changed rules text is compiled after a command that moves the worktree.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_rules_text_change_warm::{
    RulesTextMark,
    mark_rules_text,
};
/// What became of the command itself,
/// and the run that reads it.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::index_writer_forward::{
    BeforeTheSecondPass,
    run_coordinated_forward,
    swept_after_a_merge,
};
#[cfg(not(unix))]
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::index_writer_forward_after_the_run::TipWatch;
/// What the run reads before its command,
/// the ending a caller hands in,
/// what it does on that command's status,
/// and the two functions that decide it.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::index_writer_forward_after_the_run::{
    ThePersonsEnding,
    adds_commits,
    after_the_run,
    the_end_of_the_run,
    watch_forward,
};
/// How many finishes are entered and have not answered.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_nesting::FinishingDepth;
/// The finish of a stopped operation,
/// its step,
/// and what that step answers with.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_step::{
    FinishAnswer,
    finishing_step,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree::resolve_after;
/// What the second pass answers,
/// and the words a finish that failed adds.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_resolution::{
    Resolution,
    the_words_of_a_failed_finish,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_watch::Watch;
/// The watch of a branch a command that adds commits may have moved.
#[cfg(unix)]
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_watched_branch::TipWatch;
/// The branch as the merge found it,
/// for the sweep after it landed.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::LandedWindow;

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
        unfinished: Box<crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_resolution::UnfinishedOperation>,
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
/// function coordinatedStep(state: CoordinatedForwardStep, answered: number | undefined, finishes, ending): CoordinatedStep
/// ```
pub(crate) fn coordinated_step(
    state: Box<CoordinatedForwardStep>,
    answered: Option<i32>,
    finishes: &mut FinishingDepth,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
    ending: ThePersonsEnding,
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
            let (status, second_pass_watch, landed_window): (
                i32,
                Option<Watch>,
                Option<(GitContext, LandedWindow)>,
            ) = match run_coordinated_forward(&forward, forced_arm) {
                BeforeTheSecondPass::Ended(run) => {
                    return CoordinatedStep::Done(the_end_of_the_run(
                        run,
                        &forward,
                        watch.as_ref(),
                        rules_mark.as_ref(),
                        forced_arm,
                        ending,
                    ));
                }
                BeforeTheSecondPass::Ran {
                    status,
                    watch: second_pass_watch,
                    merge_window: landed_window,
                } => (status, second_pass_watch, landed_window),
            };
            // The second pass reads what the command left, and plans the finish that ends the operation.
            let resolution: Resolution = resolve_after(
                second_pass_watch.as_ref(),
                &forward,
                status,
                &mut std::io::stderr(),
                finishes,
            );
            let unfinished: Box<
                crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_resolution::UnfinishedOperation,
            > = match resolution {
                Resolution::Nothing => {
                    swept_after_a_merge(landed_window.as_ref(), &forward.identity, status);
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
    let crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_resolution::UnfinishedOperation {
        finishing: plan,
        left,
    } = *unfinished;
    return match finishing_step(*plan, answered) {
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
                    unfinished: Box::new(
                        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_resolution::UnfinishedOperation {
                            finishing: resume,
                            left,
                        },
                    ),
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
