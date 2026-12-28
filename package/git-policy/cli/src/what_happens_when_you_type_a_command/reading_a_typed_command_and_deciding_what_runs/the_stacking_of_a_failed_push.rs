//! What:
//!  The stacking of a failed explicit push as a step:
//!  the push itself runs,
//!  then the integration of the failed push is asked for one thing at a time,
//!  and the merge push it needs is a command the top level runs.
//! Why:
//!  Several sessions push to one branch all day;
//! a push rejected because the remote moved cannot succeed again,
//!  and every caller would fetch,
//! merge or rebase and retry by hand while racing the others.
//!  The merge is pushed through the same push planning,
//! with `STACKED_PUSH_MARKER` set in the planned environment,
//! so the policies that gate any push read the integrated result
//!  and the marker stops that push from stacking again.
//! The wrapper never starts itself for this.
//!  Only the top level runs a command,
//!  so this file answers with the command that pushes the merge and is entered again with its status
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let state = { kind: 'the command itself', forward };
//! while (true) {
//!   const answer = stackingStep(state, lastCode);
//!   if ('done' in answer) return answer.done;
//!   lastCode = await runTheCommand(answer.command);
//!   state = answer.resume;
//! }
//! ```

/// The table-driven read of a push's options.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::stackable_option_tokens;
/// What:
///  How a failed push is judged by what its destinations hold.
/// Why:
///   The judgement says whether to look,
///  and whether the push runs once more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type HeldJudgement } from './command_push.ts';
/// ```
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::HeldJudgement;
/// The command a step hands the top level to run next.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_command_to_run_next::NextCommand;
/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_awaiting::enter_the_runtime;
/// What every line a run adds begins with,
/// which the line about a push that sent nothing repeats.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::run_line_prefix;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::Integrated;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::{
    Reconcile,
    wording_of,
};
/// The reconcile of an integrated push,
/// the step it answers with,
/// and the way into the runtime for one of its steps.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::ReconcileStep;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_run::Reconciling;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::what_a_dry_run_push_would_send::{
    ProbedPush,
    probe_manual_push_and_destination,
};
/// The destination and object names the push would send.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::PushUpdate;
/// The coordinator's Git,
/// its read-only query runner,
/// the attempt a push ended in,
/// and its error type.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};
/// The command that pushes the merge through this process's own gates.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::push_of_a_merge_that_integrated_a_lost_race::gated_merge_push;
/// Owned OS strings for Git arguments.
use std::ffi::OsString;
/// Standard error as a writable stream.
use std::io::Write;

/// Tag used for diagnostics from this module.
const TAG: &str = "monochromatic-git-policy-cli";

/// Controls for the stacking of a failed push,
/// against real repositories and bare remotes.
#[cfg(test)]
#[path = "push_stacking_tests.rs"]
mod tests;

/// What:
///  The stacking loop's state,
///  carried from one step to the next.
/// Why:
///   A step is a function of its state and the status it asked for,
///  so every fact the next step reads travels in this value:
///  the push the person typed until it has run,
///  and the integration of its failure afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StackingState = { kind: 'the command itself'; forward: PushForward } | { kind: 'integrating'; integrating: Integrating };
/// ```
pub(crate) enum StackingState {
    /// The push the person typed has not run.
    TheCommandItself(Box<crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::PushForward>),
    /// It failed and its integration is running.
    Integrating(Box<Integrating>),
}

/// What:
///  The failed push's integration:
///  the words the merge push is built with,
///  the status the push itself ended in,
///  and the reconcile run.
/// Why:
///   The merge push is `git push` with the person's own options,
///  marked so it never stacks again,
///  and the run is the one decision of what to integrate and when to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Integrating = { globalPrefix: string[]; tokens: string[]; ended: number; reconciling: Reconciling };
/// ```
pub(crate) struct Integrating {
    /// The global options before `push`,
    /// which the merge push repeats.
    global_prefix: Vec<OsString>,
    /// The option tokens of the push the person typed,
    /// which the merge push repeats.
    tokens: Vec<OsString>,
    /// The status the push itself ended in,
    /// which stands when the integration changes nothing.
    ended: i32,
    /// The reconcile of the push that lost the race.
    reconciling: Reconciling,
}

/// What:
///  What the stacking loop answers the top level with.
/// Why:
///   A `Done` ends the loop with the status the command ends in,
///  and a `RunThis` hands up the next command with the state to resume from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StackingStep = { done: number } | { runThis: { command: NextCommand; resume: StackingState } };
/// ```
pub(crate) enum StackingStep {
    /// The stacking is over with this status.
    Done(i32),
    /// Run this command,
    /// then enter the stacking again with its status.
    RunThis {
        /// The command to run.
        command: NextCommand,
        /// What the stacking goes on with once that command answered.
        resume: Box<StackingState>,
    },
}

/// How the push the person typed ended,
/// what an integration of its failure needs,
/// and the run of that push itself.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::push_stacking_the_command_itself::{
    PushOutcome,
    already_holds_its_object,
    the_push_itself,
    the_same_push_again,
};

/// What the integration decides before it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeTheIntegration = { ended: number } | { integrating: Integrating };
/// ```
enum BeforeTheIntegration {
    /// Nothing is integrated,
    /// and the push's own status stands.
    Ended(i32),
    /// The integration runs.
    Integrating(Box<Integrating>),
    /// The destinations hold everything the push sends,
    /// and the push runs once more to record its upstream.
    PushAgain,
    /// The destinations stand behind the push,
    /// and only the references still to send are made again.
    Repeat(Box<crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::push_stacking_a_remote_behind_the_push::RefusedUpdatesRepeat>),
}

/// What:
///  Say on `stderr` that nothing is left to push.
/// Why:
///   Git's refusal stands on the screen,
///  and the person reads why the command ends with success all the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayTheRemoteHoldsIt(stderr): void
/// ```
fn say_the_remote_holds_it(stderr: &mut dyn Write) {
    // Terminal output error: the report is advisory; the exit status already carries the result.
    let _written = writeln!(
        stderr,
        "{}the remote already holds everything this push sends; nothing is left to push, so the push succeeds.",
        run_line_prefix("push")
    );
}

/// What:
///  Decide whether the failed push delivered everything already,
///  or can be integrated,
///  and build the run that does it.
/// Why:
///   A push whose destinations already hold every object it sends ends `0` with one line saying so,
///  because another push of the same commits delivered them,
///  the commit service's above all;
///  only what the destinations are seen to hold decides,
///  never the words of the failure.
///   Only one update of one branch that is behind its destination is integrated;
///  every other failure prints nothing,
///  so the person sees only Git's own report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeTheIntegration(failed): BeforeTheIntegration
/// ```
fn before_the_integration(
    failed: PushOutcome,
    stderr: &mut dyn Write,
) -> BeforeTheIntegration {
    let PushOutcome::Failed {
        git,
        prefix,
        region,
        code,
        stack,
        held,
        noted,
    } = failed
    else {
        // What: an outcome that is not a failure is `Ended` already, so this state cannot be reached.
        // Why:  A branch that silently continued here would integrate a push that succeeded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('a push that did not fail has no integration');
        // ```
        std::unreachable!("a push that did not fail has no integration");
    };
    let probed: ProbedPush =
        match probe_manual_push_and_destination(&git, prefix.as_slice(), region.as_slice()) {
            Ok(found) => found,
            Err(error) => {
                debug(
                    TAG,
                    &format!(
                        "the failed push's updates could not be read: {}",
                        error.message
                    ),
                );
                return BeforeTheIntegration::Ended(code);
            }
        };
    // What: `targets` lists every reference the dry run reported, and `updates` leaves out those Git called up to date.
    // Why:  The commit service publishes the same branch while a typed push is on its way, so the destination can refuse
    //       that push for an expectation only the service outran (`cannot lock ref ...: is at X but expected Y`).  A
    //       reference that is up to date, or whose destination now holds the object the push sends, leaves nothing to
    //       publish; a report that names no reference shows nothing the destination holds, and `.all` answers `true` for
    //       no updates at all, so `targets` is asked first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held !== 'leftToGit' && probed.targets.length > 0 && probed.updates.every(alreadyHoldsItsObject)) {
    // ```
    let updates: Vec<PushUpdate> = probed.updates;
    if held != HeldJudgement::LeftToGit
        && !probed.targets.is_empty()
        && updates.iter().all(already_holds_its_object)
    {
        debug(
            TAG,
            "every destination of the failed push already holds the object it sends, so nothing is left to push",
        );
        if held == HeldJudgement::JudgedThenPushedAgain {
            return BeforeTheIntegration::PushAgain;
        }
        say_the_remote_holds_it(stderr);
        return BeforeTheIntegration::Ended(0);
    }
    // What: when every reference still to send stands behind the push on the remote, only those references are sent again.
    // Why:  a remote value that is an ancestor of what the push sends leaves nobody else's commit in the way, and a value
    //       that is no ancestor keeps the answer this push already gave, without force.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repeat = repeatOfRefusedUpdates(git, prefix, region, updates, code);
    // if (repeat) return { repeat };
    // ```
    if held != HeldJudgement::LeftToGit
        && let Some(repeat) =
            crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::push_stacking_a_remote_behind_the_push::repeat_of_refused_updates(
                git.clone(),
                prefix.clone(),
                region.as_slice(),
                updates.as_slice(),
                &noted,
                code,
            )
    {
        return BeforeTheIntegration::Repeat(Box::new(repeat));
    }
    if !stack {
        return BeforeTheIntegration::Ended(code);
    }
    let Some(tokens): Option<Vec<OsString>> = stackable_option_tokens(region.as_slice()) else {
        return BeforeTheIntegration::Ended(code);
    };
    let [update]: &[PushUpdate] = updates.as_slice() else {
        return BeforeTheIntegration::Ended(code);
    };
    let Some(local) = update.local_oid.clone() else {
        return BeforeTheIntegration::Ended(code);
    };
    if update.remote_oid.is_none() || !update.remote_ref.starts_with("refs/heads/") {
        return BeforeTheIntegration::Ended(code);
    }
    // What: the branch the merge is into and the branch that follows it, which is the branch the person pushed.
    // Why:  the remote ref an update names is the branch this push publishes to, so the merge's subject and body name it,
    //       and no other branch is ever moved: the branch this worktree has checked out is not what a push of another one publishes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const branchRef = update.remoteRef; // `refs/heads/feat/topic`, the branch the push updates
    // ```
    let branch_ref: Option<String> = Some(update.remote_ref.clone());
    let plan = Reconcile {
        destination: crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::Destination {
            remote: update.remote_name.clone(),
            merge_ref: update.remote_ref.clone(),
        },
        local,
        branch_ref,
        label: String::from("push"),
        explicit: true,
    };
    // What: the rejected attempt the run starts from says only that the push failed, with Git's text already shown.
    // Why:  an explicit push printed its own refusal, so the run keeps quiet about a failure it does not integrate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rejected = { exitCode: code, signal: null, output: '' };
    // ```
    let rejected = PushAttempt {
        exit_code: i64::from(code),
        signal: None,
        output: String::new(),
    };
    return BeforeTheIntegration::Integrating(Box::new(Integrating {
        global_prefix: prefix,
        tokens,
        ended: code,
        reconciling: Reconciling::start(
            git,
            plan,
            rejected,
            crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery::settle_failed_merge_on_a_task,
        ),
    }));
}

/// What:
///  Ask the integration what it does next,
///  and turn its answer into the loop's answer.
/// Why:
///   The status of the merge push arrives here,
/// so a published merge is reported and a stale refusal makes another attempt;
/// every other answer ends the stacking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continueTheIntegration(integrating, answered): StackingStep
/// ```
fn continue_the_integration(
    mut integrating: Box<Integrating>,
    answered: Option<i32>,
    stderr: &mut dyn Write,
) -> StackingStep {
    let stepped: Result<ReconcileStep, SingleFlightError> = match answered {
        Some(code) => enter_the_runtime(integrating.reconciling.answer(PushAttempt {
            exit_code: i64::from(code),
            signal: None,
            output: String::new(),
        })),
        None => enter_the_runtime(integrating.reconciling.step()),
    };
    let next: ReconcileStep = match stepped {
        Ok(step) => step,
        Err(error) => {
            return StackingStep::Done(the_words_of_a_stopped_integration(
                &integrating,
                error,
                stderr,
            ));
        }
    };
    return match next {
        ReconcileStep::Done(integrated) => StackingStep::Done(the_words_of_an_integration(
            &integrating,
            integrated,
            stderr,
        )),
        ReconcileStep::PushMerge {
            destination,
            merge_oid,
        } => {
            let command: NextCommand = gated_merge_push(
                &integrating.reconciling.git,
                integrating.global_prefix.as_slice(),
                integrating.tokens.as_slice(),
                &destination,
                merge_oid.as_str(),
            );
            return StackingStep::RunThis {
                command,
                resume: Box::new(StackingState::Integrating(integrating)),
            };
        }
    };
}

/// What:
///  The status the stacking ends in when the integration answered.
/// Why:
///   A merge that was published ends `0`,
/// a run that integrated nothing keeps the push's own status,
/// and a run that published nothing prints what it found,
///  so the person's report is what Git said plus what the wrapper added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfAnIntegration(integrating, integratedAnswer): number
/// ```
fn the_words_of_an_integration(
    integrating: &Integrating,
    integrated_answer: Result<Integrated, SingleFlightError>,
    stderr: &mut dyn Write,
) -> i32 {
    let integrated: Integrated = match integrated_answer {
        Ok(integrated) => integrated,
        Err(error) => {
            return the_words_of_a_stopped_integration(integrating, error, stderr);
        }
    };
    return match integrated {
        Integrated::NotDivergent(_) => integrating.ended,
        Integrated::Finished(attempt) => {
            let text: &str = attempt.output.trim();
            if !text.is_empty() {
                // Terminal output error: the report is advisory; the exit status already carries the result.
                let _written = writeln!(stderr, "{text}");
            }
            return i32::try_from(attempt.exit_code).unwrap_or(1);
        }
    };
}

/// What:
///  The status the stacking ends in when the integration stopped on a failure of its own,
///  and the line that says so.
/// Why:
///   The loop stopped on a command that failed,
/// and its own report cannot say so,
///  nor can the exit status,
/// which stays Git's rejection of the push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfAStoppedIntegration(integrating, error): number
/// ```
fn the_words_of_a_stopped_integration(
    integrating: &Integrating,
    error: SingleFlightError,
    stderr: &mut dyn Write,
) -> i32 {
    debug(TAG, &format!("stacking the failed push stopped: {error}"));
    let plan: &Reconcile = &integrating.reconciling.plan;
    let wording = wording_of(plan);
    let remote: &str = plan.destination.remote.as_str();
    let kept: &str = plan.local.as_str();
    // Terminal output error: the report is advisory; the exit status already carries the result.
    let _written = writeln!(
        stderr,
        "{}the integration of {remote}/{} into {} did not finish, so {remote}/{} may or may not have taken the merge; \
         {kept} is kept in this repository either way. What stopped it:\n{error}",
        wording.line_prefix, wording.short, wording.merged_into, wording.short
    );
    return integrating.ended;
}

/// What:
///  Ask the stacking for what it does next:
///  run the person's push,
///  or answer with the command that pushes the merge.
/// Why:
///   The top level runs every command,
///  so the only thing this file cannot do itself is the merge push,
///  which is handed up with the state to resume from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stackingStep(state: StackingState, answered?: number, stderr): StackingStep
/// ```
pub(crate) fn stacking_step(
    state: StackingState,
    answered: Option<i32>,
    stderr: &mut dyn Write,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> StackingStep {
    return match state {
        StackingState::TheCommandItself(forward) => {
            let ending: PushOutcome = the_push_itself(&forward, forced_arm);
            match ending {
                PushOutcome::Ended(code) => StackingStep::Done(code),
                PushOutcome::Failed {
                    ..
                } => match before_the_integration(ending, stderr) {
                    BeforeTheIntegration::Ended(code) => StackingStep::Done(code),
                    BeforeTheIntegration::PushAgain => {
                        // What: `&forward` lends the plan of the push to the second run.
                        // Why:  The second run has the same words, streams and settlement as the first.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const again = theSamePushAgain(forward, forcedArm);
                        // ```
                        let again: i32 = the_same_push_again(&forward, forced_arm);
                        if again == 0 {
                            say_the_remote_holds_it(stderr);
                        }
                        StackingStep::Done(again)
                    }
                    BeforeTheIntegration::Repeat(repeat) => {
                        let code: i32 =
                            crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::push_stacking_a_remote_behind_the_push::repeat_refused_updates(
                                &forward,
                                *repeat,
                                forced_arm,
                            );
                        StackingStep::Done(code)
                    }
                    BeforeTheIntegration::Integrating(integrating) => {
                        continue_the_integration(integrating, None, stderr)
                    }
                },
            }
        }
        StackingState::Integrating(integrating) => {
            continue_the_integration(integrating, answered, stderr)
        }
    };
}
