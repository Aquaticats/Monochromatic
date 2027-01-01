//! What:
//!  What one running command's steps end in,
//!  and what a command becomes when it is run:
//!  the words every step of a run is driven with,
//!  the action an invocation planned carried out,
//!  and the endings a plain forward,
//!  a settled forward and a broken start answer.
//! Why:
//!  The loop that drives a step and the plan that builds the steps both answer in this one vocabulary,
//!  so the shapes and the endings stand in a file below both,
//!  and the files that use them never name each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Ending = { done: number } | { handed: Pending };
//! // runTheAction(action, how, forcedArm); becomeThePersonsCommand(git, argv, env)
//! ```

/// The second measurement of an abort or a skip,
/// owed immediately before Git starts.
/// Import the record written before a typed removal and the ending after it.
/// What:
///     `before_a_typed_removal` and `after_a_typed_removal` stand around one run of real Git.
/// Why:
///     A removal no copy run carries is run here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beforeATypedRemoval, afterATypedRemoval } from './aTypedRemoval';
/// ```
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::a_typed_removal_and_what_git_leaves_of_it::{
    after_a_typed_removal,
    before_a_typed_removal,
};
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::abort_recheck::recheck_before_the_command;
/// The command a step hands the top level to run next.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_command_to_run_next::NextCommand;
/// The seam a removal carrying two forces hands its holders over through,
/// which the crate root builds the arm for and this file carries down.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    REJECTED_EXIT_CODE,
};
/// The endings of a settled or announced command,
/// and the one writer every diagnostic line of this file goes through.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_run_forwarded_actions::{
    finish_forwarded,
    report_git_failure,
    run_announced,
    write_stream,
};
/// The report a command that stops without running its request writes.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::exit_report_written::write_exit;
/// Beginning a real Git as this process.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::replace_process_with_real_git;
/// The coordinated run and its one command,
/// which are steps of their own.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::index_writer_forward_step::{
    CoordinatedForwardStep,
    a_coordinated_run_started,
};
/// How many finishes are entered and have not answered.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_nesting::FinishingDepth;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::typed_push_that_lost_a_race::STACKED_PUSH_MARKER;
/// The end of a settled or plain run of the forwarded command.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// The push of an explicit push that lost a race,
/// which is a step of its own.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_stacking_of_a_failed_push::StackingState;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::run_forwarded_git;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes,
///  and its sibling `String` is the one that must be UTF-8.
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv and process.env, but byte-preserving.
/// ```
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::destroying_the_origin_snapshot_each_worktree_command_finds::origin_cleanup_look::PendingOrigins;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HowItRuns {
    /// As this process runs the command a person typed:
    /// the start's own work first,
    /// and a plain forward replaces this process.
    AsThePersonTyped,
    /// Keeping the wrapper alive:
    /// the command is planned as a person's would be,
    /// its plain forward runs as a child,
    /// and its status comes back to the step that handed it up.
    KeepingTheWrapperAlive,
}

/// What:
///  What one invocation did:
///  end with a status,
///  or hand its work to a step.
/// Why:
///   A coordinated run and a push that may stack are not finished when their command starts,
///  so the action they planned hands back the step that carries them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ending = { done: number } | { handed: Pending };
/// ```
pub(crate) enum Ending {
    /// The invocation ended with this status.
    Done(i32),
    /// The action handed its work to a step.
    Handed(Pending),
}

/// What:
///  The step the loop is driving.
/// Why:
///   Each part of the program that hands commands up has its own state and its own step,
///  and the loop holds one of them at a time,
///  so the answer to all of them is one vocabulary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pending = { stacking: StackingState } | { coordinated: CoordinatedForwardStep };
/// ```
pub(crate) enum Pending {
    /// The push of an explicit push that lost a race.
    Stacking(Box<StackingState>),
    /// A coordinated forwarded index writer and what follows it.
    Coordinated(Box<CoordinatedForwardStep>),
}

/// What:
///  What a step answers when it is asked what to do next.
/// Why:
///   A `Done` ends that step with a status the step below it reads,
///  and a `RunThis` hands up a command with the state to resume from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { done: number } | { runThis: { command: NextCommand; resume: Pending; how: HowItRuns } };
/// ```
pub(crate) enum Answer {
    /// The step ended with this status.
    Done(i32),
    /// Run this command,
    /// then ask the step again with its status.
    RunThis {
        /// The command to run.
        command: NextCommand,
        /// What to go on with once that command answered.
        resume: Box<Pending>,
        /// How the command is run.
        how: HowItRuns,
    },
}

/// What:
///  What the loop holds while it drives one run.
/// Why:
///   A step is asked for its next thing with the status of the command it handed up,
///  and a finish is entered and left on the loop's own stack,
///  so the depth every finish is held to is a value here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Driving = { answered?: number; finishes: FinishingDepth };
/// ```
pub(crate) struct Driving {
    /// The status of the command the step about to be asked handed up,
    /// and nothing when that step has not handed one up.
    answered: Option<i32>,
    /// How many finishes are entered and have not answered.
    ///  `pub(crate)` because the loop that asks a step reads it to hand the coordinated step its depth,
    ///  and that loop stands in a file of its own.
    pub(crate) finishes: FinishingDepth,
}

impl Driving {
    /// What:
    ///  A loop about to ask its first step,
    ///  with no command answered yet and no finish entered.
    /// Why:
    ///   Every run starts there,
    ///  and a finish's depth is counted from the moment it is entered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static nothing(): Driving { return { finishes: FinishingDepth.nothing() }; }
    /// ```
    pub(crate) fn nothing() -> Driving {
        return Driving {
            answered: None,
            finishes: FinishingDepth::nothing(),
        };
    }

    /// What:
    ///  The status the command this step handed up answered with,
    ///  taken out so one answer serves one question.
    /// Why:
    ///   A status read twice would be read by a step that never asked for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeTheAnsweredStatus(): number | undefined { const held = this.answered; this.answered = undefined; return held; }
    /// ```
    pub(crate) fn take_the_answered_status(&mut self) -> Option<i32> {
        let held: Option<i32> = self.answered;
        self.answered = None;
        return held;
    }

    /// What:
    ///  The status the step below reads,
    ///  once the step now being asked has answered.
    /// Why:
    ///   The loop hands each step the status of the command it handed up,
    ///  and keeps it until that step is asked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answeredWith(code): void { this.answered = code; }
    /// ```
    pub(crate) fn answered_with(
        &mut self,
        code: i32,
    ) {
        self.answered = Some(code);
    }
}

fn status_of_forwarded(run: ForwardedRun) -> i32 {
    return match run {
        ForwardedRun::Ran(code) => code,
        // A push the person's Git was killed in keeps a status of its own here: what the stacked run needs is whether the
        //  push failed, and a shell's report of the death is 128 + the signal.
        ForwardedRun::Killed(signal) => crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::SIGNAL_EXIT_BASE + signal,
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            code
        }
    };
}

/// The notice naming what a command overwrote outside the worktree.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_outside_overwritten::outside_watch_notice;

/// What:
///  The overlay a command a step handed up runs with:
///  what the planner asked for and the marker of a push of an integrated merge.
/// Why:
///   Git and its hooks must see the marker,
///   as they did when the merge push was a separate process,
///  and the child inherits this process's environment rather than the marked one the planner read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const overlay = [...askedFor, [CLI_GIT_STACKED_PUSH, '1']];
/// ```
fn overlay_with_the_marker(mut overlay: Vec<(OsString, OsString)>) -> Vec<(OsString, OsString)> {
    overlay.push((OsString::from(STACKED_PUSH_MARKER), OsString::from("1")));
    return overlay;
}

/// What:
///  Run the command the person typed as this process:
///  the second measurement of an abort,
///  the relay a typed network command gets,
///  and the process replacement.
/// Why:
///   A plain forward is what a person's command has always been,
///  and the coordinated run's own fallback is that same ending,
///  so both ask this one function rather than repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function becomeThePersonsCommand(git, argv, env): number
/// ```
pub(crate) fn become_the_persons_command(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> i32 {
    // The second measurement of an abort or a skip, immediately before the command the person typed:
    //  work that appeared after the policy pass stops the command here, and nothing was changed.
    let refusal: Option<String> = recheck_before_the_command();
    if let Some(text) = refusal.as_deref() {
        write_stream(&mut std::io::stderr(), text);
        return REJECTED_EXIT_CODE;
    }
    // What: A typed network command whose remote ssh carries relays Git's error stream and names the next step
    //       after a refusal; every other command keeps the process replacement it has today.
    // Why:  Only a command ssh carries is relayed
    //       (`doc/decision/cli-git-typed-network-command-relays-at-a-new-host-key.md`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relayed = relayWhenSshCarries(git, argv, env, 'person');
    // if (relayed?.ran !== undefined) return relayed.ran; if (relayed?.error) return reportCannotStart(relayed.error);
    // ```
    #[cfg(unix)]
    match crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::relay_when_a_transport_carries(
        real_git,
        arguments,
        overlay,
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner::Person,
    ) {
        Some(Ok(ending)) => return ending.exit_code(),
        Some(Err(error)) => return report_git_failure(real_git, &error),
        None => {}
    }
    return become_git(real_git, arguments, overlay);
}

/// What:
///  Become real Git,
///  or report why this process could not.
/// Why:
///   A plain forward is the process replacement a person's command has always been,
///  and a Git that cannot be started is one report in every arm that starts one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function becomeGit(realGit, arguments, overlay): number { try { exec(realGit, arguments, overlay); } catch (e) { report(e); } return ENGINE_FAILURE_EXIT_CODE; }
/// ```
fn become_git(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> i32 {
    let error = replace_process_with_real_git(real_git, arguments, overlay);
    return report_git_failure(real_git, &error);
}

/// What:
///  Perform the action one invocation planned,
///  and say whether it ended or handed a step up.
/// Why:
///   Every arm is the one a person's own command takes,
///  and the only difference the loop's two ways of running a command make is in a plain forward:
///  keeping the wrapper alive means running it as a child and answering its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheAction(action: Action, how: HowItRuns, forcedArm: TheHoldersAForceEnds): Ending
/// ```
pub(crate) fn run_the_action(
    action: Action,
    how: HowItRuns,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> Ending {
    return match action {
        Action::Forward {
            real_git,
            arguments,
            overlay,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            if how == HowItRuns::KeepingTheWrapperAlive {
                return Ending::Done(status_of_forwarded(run_forwarded_git(
                    real_git.as_path(),
                    arguments.as_slice(),
                    overlay_with_the_marker(overlay).as_slice(),
                    None,
                    forced_arm,
                )));
            }
            Ending::Done(become_the_persons_command(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
            ))
        }
        Action::ForwardCoordinated {
            forward,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            // What: the coordinated run is a step, so what follows its command waits for the top level to run each command.
            // Why:  A finish of a stopped operation makes commands only the top level runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { handed: { coordinated: aCoordinatedRunStarted(forward) } };
            // ```
            Ending::Handed(Pending::Coordinated(a_coordinated_run_started(forward)))
        }
        Action::ForwardAnnounced {
            real_git,
            arguments,
            overlay,
            announcement,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            Ending::Done(run_announced(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
                announcement.as_str(),
            ))
        }
        // A removal is run as a child, never in place of this process, so that what Git leaves can be deleted after it.
        Action::ForwardRemoval {
            real_git,
            arguments,
            overlay,
            common_dir,
            target,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            let keeping_alive: bool = how == HowItRuns::KeepingTheWrapperAlive;
            let effective = if keeping_alive {
                overlay_with_the_marker(overlay)
            } else {
                overlay
            };
            // The record of the folder is written before Git starts, and what Git left is deleted after it.
            let removal =
                before_a_typed_removal(Some(common_dir.as_path()), Some(target.as_path()));
            let ran: ForwardedRun = run_forwarded_git(
                real_git.as_path(),
                arguments.as_slice(),
                effective.as_slice(),
                None,
                forced_arm,
            );
            let run: ForwardedRun = after_a_typed_removal(removal, ran);
            if matches!(run, ForwardedRun::Ran(0)) {
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_forgets_the_folder::forget_the_removed_folder(
                    target.as_path(),
                    common_dir.as_path(),
                );
            }
            if keeping_alive {
                return Ending::Done(status_of_forwarded(run));
            }
            Ending::Done(finish_forwarded(run))
        }
        Action::ForwardSettled {
            real_git,
            arguments,
            overlay,
            copy,
            origins,
            outside_watch,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            let prior_origins = origins.as_deref().and_then(PendingOrigins::before_command);
            let keeping_alive: bool = how == HowItRuns::KeepingTheWrapperAlive;
            let effective = if keeping_alive {
                overlay_with_the_marker(overlay)
            } else {
                overlay
            };
            let run: ForwardedRun = run_forwarded_git(
                real_git.as_path(),
                arguments.as_slice(),
                effective.as_slice(),
                copy.as_deref(),
                forced_arm,
            );
            if let Some(standing) = outside_watch.as_deref()
                && let Some(notice) = outside_watch_notice(standing)
            {
                write_stream(&mut std::io::stderr(), notice.as_str());
            }
            if matches!(&run, ForwardedRun::Ran(0))
                && let Some(pending) = prior_origins
            {
                for line in pending.after_success().lines {
                    write_stream(&mut std::io::stderr(), format!("{line}\n").as_str());
                }
            }
            if keeping_alive {
                return Ending::Done(status_of_forwarded(run));
            }
            Ending::Done(finish_forwarded(run))
        }
        Action::ForwardPush {
            forward,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            Ending::Handed(Pending::Stacking(Box::new(
                StackingState::TheCommandItself(forward),
            )))
        }
        Action::Exit {
            code,
            stdout,
            stderr,
        } => Ending::Done(write_exit(code, stdout.as_bytes(), stderr.as_bytes())),
        Action::ExitBytes {
            code,
            stdout,
            stderr,
        } => Ending::Done(write_exit(code, stdout.as_slice(), stderr.as_slice())),
    };
}
