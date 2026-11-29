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
//!  so this file answers with the command that pushes the merge and is entered
//!  again with its status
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

/// The command a step hands the top level to run next.
use crate::a_command_to_run_next::NextCommand;
/// The reconcile of an integrated push,
/// the step it answers with,
/// and the way into the runtime for one of its steps.
use crate::auto_push_reconcile_awaiting::{
    ReconcileStep,
    Reconciling,
    enter_the_runtime,
};
/// What every line a run adds begins with,
/// which the line about a push that sent nothing repeats.
use crate::auto_push_reconcile_basics_and_limits::run_line_prefix;
/// What one reconcile run integrates,
/// how it ended,
/// and the words it prints.
pub(crate) use crate::auto_push_reconcile_plan::Integrated;
use crate::auto_push_reconcile_plan::{
    Reconcile,
    wording_of,
};
/// The coordinator's Git,
/// its read-only query runner,
/// the attempt a push ended in,
/// and its error type.
use crate::auto_push_single_flight::{
    PushAttempt,
    PushGit,
    SingleFlightError,
    run_query,
};
/// The environment of a Git child.
use crate::child_environment::environment_with_overlay;
/// The table-driven read of a push's options.
use crate::command_push::stackable_option_tokens;
/// The diagnostic log of the wrapper.
use crate::diagnostic_log::debug;
/// The check that the upload can start,
/// what the upload sends,
/// and its run.
use crate::lfs_interactive::{
    InteractiveUpload,
    upload_first,
};
/// The destination and object names the push would send.
use crate::manual_push_probe::{
    PushUpdate,
    probe_manual_push_updates,
};
/// The command that pushes the merge through this process's own gates.
use crate::stacked_merge_push::gated_merge_push;
/// The settled or plain run of the forwarded command.
use crate::worktree_copy_forward::{
    ForwardedRun,
    run_forwarded_git,
};
/// Owned OS strings for Git arguments.
use std::ffi::OsString;
/// Standard error as a writable stream.
use std::io::Write;

/// Tag used for diagnostics from this module.
const TAG: &str = "monochromatic-git-policy-cli";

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
    TheCommandItself(Box<crate::action::PushForward>),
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
/// and what an integration of its failure needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushOutcome = { ended: number } | { failed: { git: PushGit; prefix: string[]; region: string[]; code: number } };
/// ```
enum PushOutcome {
    /// The stacking is over with this status.
    Ended(i32),
    /// The push failed, and its integration may apply.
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

/// What the integration decides before it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeTheIntegration = { ended: number } | { integrating: Integrating };
/// ```
enum BeforeTheIntegration {
    /// Nothing is integrated, and the push's own status stands.
    Ended(i32),
    /// The integration runs.
    Integrating(Box<Integrating>),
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
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePushItself(forward): PushOutcome
/// ```
fn the_push_itself(forward: &crate::action::PushForward) -> PushOutcome {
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
fn already_holds_its_object(update: &PushUpdate) -> bool {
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
fn checked_out_branch(git: &PushGit) -> Option<String> {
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

/// What:
///  Decide whether the failed push can be integrated,
/// and build the run that does it.
/// Why:
///   Only one update of one branch that is behind its destination is integrated;
/// every other failure returns nothing and prints nothing,
///  so the person sees only Git's own report,
/// except a failure of a push whose destinations already hold every object it sends,
///  which ends `0`
/// with one line saying so,
/// because another push of the same commits delivered them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeTheIntegration(failed): BeforeTheIntegration
/// ```
fn before_the_integration(failed: PushOutcome) -> BeforeTheIntegration {
    let PushOutcome::Failed {
        git,
        prefix,
        region,
        code,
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
    let Some(tokens): Option<Vec<OsString>> = stackable_option_tokens(region.as_slice()) else {
        return BeforeTheIntegration::Ended(code);
    };
    let updates = match probe_manual_push_updates(&git, prefix.as_slice(), region.as_slice()) {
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
    // What: a push whose destinations now hold exactly the objects it sends has delivered everything it was asked to.
    // Why:  the commit's own auto-push publishes the same branch while a typed push is on its way, so the origin can refuse
    //       that push for an expectation only the auto-push outran (`cannot lock ref ...: is at X but expected Y`); native
    //       Git answers "Everything up-to-date" with status zero for the same state, so this push ends that way and says why.
    if updates.iter().all(already_holds_its_object) {
        debug(
            TAG,
            "every destination of the failed push already holds the object it sends, so nothing is left to push",
        );
        // Terminal output error: the report is advisory; the exit status already carries the result.
        let _written = writeln!(
            std::io::stderr(),
            "{}the remote already holds everything this push sends; nothing is left to push, so the push succeeds.",
            run_line_prefix("push")
        );
        return BeforeTheIntegration::Ended(0);
    }
    let [update]: &[PushUpdate] = updates.as_slice() else {
        return BeforeTheIntegration::Ended(code);
    };
    let Some(local) = update.local_oid.clone() else {
        return BeforeTheIntegration::Ended(code);
    };
    if update.remote_oid.is_none() || !update.remote_ref.starts_with("refs/heads/") {
        return BeforeTheIntegration::Ended(code);
    }
    let branch_ref: Option<String> = checked_out_branch(&git);
    let plan = Reconcile {
        destination: crate::auto_push_destination::Destination {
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
        reconciling: Reconciling::start(git, plan, rejected),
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
) -> StackingStep {
    let next: Result<ReconcileStep, SingleFlightError> = match answered {
        Some(code) => enter_the_runtime(integrating.reconciling.answer(PushAttempt {
            exit_code: i64::from(code),
            signal: None,
            output: String::new(),
        })),
        None => enter_the_runtime(integrating.reconciling.step()),
    };
    let next: ReconcileStep = match next {
        Ok(step) => step,
        Err(error) => {
            return StackingStep::Done(the_words_of_a_stopped_integration(&integrating, error));
        }
    };
    return match next {
        ReconcileStep::Done(integrated) => {
            StackingStep::Done(the_words_of_an_integration(&integrating, integrated))
        }
        ReconcileStep::PushMerge {
            destination,
            merge_oid,
        } => {
            let command: NextCommand = gated_merge_push(
                integrating.reconciling.git(),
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
/// function theWordsOfAnIntegration(integrating, integrated): number
/// ```
fn the_words_of_an_integration(
    integrating: &Integrating,
    integrated: Result<Integrated, SingleFlightError>,
) -> i32 {
    let integrated: Integrated = match integrated {
        Ok(integrated) => integrated,
        Err(error) => return the_words_of_a_stopped_integration(integrating, error),
    };
    return match integrated {
        Integrated::NotDivergent(_) => integrating.ended,
        Integrated::Finished(attempt) => {
            let text: &str = attempt.output.trim();
            if !text.is_empty() {
                // Terminal output error: the report is advisory; the exit status already carries the result.
                let _written = writeln!(std::io::stderr(), "{text}");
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
) -> i32 {
    debug(TAG, &format!("stacking the failed push stopped: {error}"));
    let plan: &Reconcile = integrating.reconciling.plan();
    let wording = wording_of(plan);
    let remote: &str = plan.destination.remote.as_str();
    let kept: &str = plan.local.as_str();
    // Terminal output error: the report is advisory; the exit status already carries the result.
    let _written = writeln!(
        std::io::stderr(),
        "{}the integration of {remote}/{} into {} did not finish, so {remote}/{} may or may not have taken the merge; \
         {kept} is kept in this repository either way. What stopped it:\n{error}",
        wording.line_prefix,
        wording.short,
        wording.merged_into,
        wording.short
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
/// function stackingStep(state: StackingState, answered?: number): StackingStep
/// ```
pub(crate) fn stacking_step(
    state: StackingState,
    answered: Option<i32>,
) -> StackingStep {
    return match state {
        StackingState::TheCommandItself(forward) => {
            let ending: PushOutcome = the_push_itself(&forward);
            match ending {
                PushOutcome::Ended(code) => StackingStep::Done(code),
                PushOutcome::Failed {
                    ..
                } => match before_the_integration(ending) {
                    BeforeTheIntegration::Ended(code) => StackingStep::Done(code),
                    BeforeTheIntegration::Integrating(integrating) => {
                        continue_the_integration(integrating, None)
                    }
                },
            }
        }
        StackingState::Integrating(integrating) => continue_the_integration(integrating, answered),
    };
}
