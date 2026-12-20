//! What:
//!  The words one commit command says when it stops:
//!  a message,
//!  a refused form,
//!  or a finding with its exit status,
//!  each handed to the thread that writes standard error.
//! Why:
//!  The exit status already carries the result,
//!  and a note of the commit is a line a person can live without,
//!  so a reader that stopped draining costs the command the hand-over's bound and no more
//!  (`standard_error_off_the_calling_thread.rs`,
//!  issue 6421).
//!  A refusal Git printed is bytes,
//!  and a path or a message the person typed may hold a byte that is not UTF-8,
//!  so decoding it would change what they see.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.stderr.write(text); // handed to the thread that writes it, waited for at most one bound
//! ```

/// How the command ended,
///  which a stop names the route of.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_command_input::CommitEnding;
/// Why the commit did not land,
/// by the route that stopped it.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_stop_reason::reason_of_stop;
/// The record of where the commit spent its time,
///  which a stop states its reason in.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_timing::CommitTiming;
/// What a transaction stopped with.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop;
/// Standard error as a stream whose whole lines a thread of their own writes,
/// and the writer that counts the time they took.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::{
    StandardErrorHand,
    StandardErrorOffTheCallingThread,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::time_spent_outside_the_phases::MeasuredStandardError;
/// The sentences a refused request is rendered with.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::{EngineFailureHint, PolicyEvent};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::events_of_a_policy_pass::render_policy_events;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::BLOCKED_EXIT_CODE;
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// `Write` is the trait whose `write_all` and `flush` the counted stream answers.
use std::io::Write;

/// What:
///  Write text to standard error,
/// ignoring a closed stream,
///  and counting the wait for the thread that writes it.
/// Why:
///   The exit status already carries the result,
///  and a note of the commit is a line a person can live without,
///  so a reader that stopped draining costs the command the hand-over's bound and no more
///  (`standard_error_off_the_calling_thread.rs`,
///  issue 6421).
///  The write is still the one place a slow reader becomes time the commit spends,
///  which the timing record states as `stderrMs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text); // handed to the thread that writes it, waited for at most one bound
/// ```
pub(crate) fn write_stderr(text: &str) {
    let mut stream: MeasuredStandardError<StandardErrorOffTheCallingThread<StandardErrorHand>> =
        MeasuredStandardError::over(StandardErrorOffTheCallingThread::new());
    let _ = stream.write_all(text.as_bytes());
    let _ = stream.flush();
}

/// What:
///  Write bytes to standard error,
/// ignoring a closed stream.
/// Why:
///   A refusal Git printed is bytes,
///  and a path or a message the person typed may hold a byte that is not UTF-8;
///  decoding it would change what they see.
///  The bytes go to the thread that writes standard error,
///  so a reader that stopped draining holds nothing of this command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(bytes); // handed to the thread that writes it
/// ```
pub(crate) fn write_stderr_bytes(bytes: &[u8]) {
    let mut stream: MeasuredStandardError<StandardErrorOffTheCallingThread<StandardErrorHand>> =
        MeasuredStandardError::over(StandardErrorOffTheCallingThread::new());
    let _ = stream.write_all(bytes);
    let _ = stream.flush();
}

/// What:
///  Print what the transaction stopped with and name the exit status.
/// Why:
///   Each stop ends differently:
/// Git's own status with nothing printed,
/// a message with status 1,
/// or a finding with status 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// catch (error) { ... process.exitCode = ... }
/// ```
pub(crate) fn report_stop(
    stop: TransactionStop,
    timing: &mut CommitTiming,
) -> CommitEnding {
    // Why the command stopped is written down here, before the process is told how it ended, so a record of a commit that
    //  did not land names the route that stopped it and not only the status it returned (`commit_stop_reason.rs`).
    timing.stop = Some(reason_of_stop(
        &stop,
        crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::git_step_failure::drain_failed_step(),
    ));
    match stop {
        TransactionStop::NativeExit(code) => {
            return CommitEnding {
                code,
                signal: None,
            };
        }
        TransactionStop::Message(message) => {
            write_stderr(format!("{message}\n").as_str());
            return CommitEnding {
                code: 1,
                signal: None,
            };
        }
        TransactionStop::CoreFinding {
            core_id,
            code,
            message,
        } => {
            let event: PolicyEvent = PolicyEvent::CoreFinding {
                core_id,
                code,
                message,
            };
            write_stderr(render_policy_events(0, std::slice::from_ref(&event)).as_str());
            return CommitEnding {
                code: BLOCKED_EXIT_CODE,
                signal: None,
            };
        }
        // A stop the command decided itself: the words the failure renders are what the person reads, and the failure is what
        //  the record named (`commit_stop_reason.rs`), so both ends of the command carry the same cause.
        TransactionStop::Client(failure) => {
            write_stderr(format!("{}\n", render(&failure)).as_str());
            return CommitEnding {
                code: 1,
                signal: None,
            };
        }
        // The person stopped this command with a signal, and the commit it waited for is not made: the words say so, and the
        //  command ends as that signal ends a program, which is what a shell reports for an interrupted native Git (`128 + the
        //  signal`). The returned status is reached only when the signal cannot end this process.
        // What: The person is told in one line, and the command ends by that signal once the record is written.
        // Why:  The record is the only account of a stopped commit that outlives the terminal;
        //       a raise here ended the process before `run_commit_command` wrote it, so an interrupted commit left none.
        TransactionStop::EndedBySignal {
            signal,
            message,
            ..
        } => {
            write_stderr(format!("{message}\n").as_str());
            return CommitEnding {
                code: crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::SIGNAL_EXIT_BASE + signal,
                signal: Some(signal),
            };
        }
        TransactionStop::Failed {
            code,
            message,
        } => {
            let event: PolicyEvent = PolicyEvent::EngineFailure {
                code,
                hint: EngineFailureHint::OfCode,
                message,
                trigger: Some(Trigger::PreForward),
                policy: None,
                path: None,
            };
            write_stderr(render_policy_events(0, std::slice::from_ref(&event)).as_str());
            return CommitEnding {
                code: 2,
                signal: None,
            };
        }
    }
}
