//! What:
//!  Run the auto-push's real `git push` (and its fetch and Git LFS upload) until it ends,
//! or stops showing any sign of work with no connection to a remote open.
//! Why:
//!  A push that shows nothing and holds no connection would otherwise hold the service's push of that branch forever,
//!  and every later push of the repository would wait behind it.
//!  Such a push is stopped when its stall window passes,
//!  the commit stays saved locally,
//!  and the failure is reported like any other failed push.
//!  A stopped push is reported as what is known and no more:
//! that it was stopped,
//! that the remote may or may not have taken it,
//! and whether a retry is planned.
//! The file also holds the note of the child a watched run starts,
//!  which the run writes into this program's record of the children it started.
//! Nothing here asks the remote what it holds:
//! the wrapper cannot know
//!  which object Git really sent,
//! which of a remote's push URLs went first or what configuration shaped the attempt,
//! and a claim of delivery a person acts on has to hold for all of them.
//! The retry settles the question instead,
//! because a push of something the remote already has succeeds and clears the record (`SPEC.md`,
//! "A local remote's hooks run in the push's tree").
//!  A push whose connection to the remote is open is never stopped for time (owner,
//! 2026-11-03:
//! "Wait while connected
//!  (Recommended)";
//! pick 5 of `doc/planning/cli-git-shipped-limits-audit.md`,
//! the coordinator's under the owner's delegation and open to the owner's veto):
//! it has no ceiling,
//! and the wrapper sets no low-speed abort for it.
//!  The output a run keeps sits in `bounded_push_output.rs`,
//!  which this file names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { exitCode, output } = await nanoSpawn(gitPath, pushArgs, { cwd, signal: AbortSignal.timeout(deadlineMs) });
//! ```

/// Import the record of a program that sends a push.
/// What:
///     `push_program_starting` writes down that such a program is about to run.
/// Why:
///     A service that takes over from a killed one reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushProgramStarting } from './claimant_record_and_its_push_programs';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::push_program_starting;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Starts that ride out a short shortage of processes.
/// The anonymous output file of the push,
/// made in the per-user scratch directory.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::scratch_file;
/// The diagnostic log of the wrapper.
/// The names the scratch places are made under,
///  which this program states and the library spells none of.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::note_child_started;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::locks_a_stopped_git_may_leave::LockLedger;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
/// The lock files a stopped push leaves,
/// and the ledger that finds them.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
    StopArm,
    Unfinished,
    begin_unfinished_work,
};
/// The attempt record a finished or stopped push produces.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};
/// How to allow a push longer,
/// in the words of the program that runs it.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_deadline_advice::extend_clause;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::connected_window;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_minimum_rate::PUSH_MINIMUM_RATE_VARIABLE;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_minimum_rate::push_minimum_rate_bytes;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Patience;
/// The clock that stops a push on a stall,
/// and the wait it lets pass instead.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::push_progress_meter::WaitReport;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_server_naming::ServerNaming;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_server_naming::first_word;
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::stop_of_a_push_and_sweep_of_its_locks::stop_push;
/// Owned OS strings of the child environment.
use std::ffi::OsString;
/// `File` is the shared anonymous output file of the run.
use std::fs::File;
/// `Child` is a push handed to the sweeper;
/// `Command` describes it;
/// `Stdio` connects its streams.
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
/// Time spans and the monotonic clock.
use std::time::Duration;

/// Tag used for diagnostics from this module.
const TAG: &str = "monochromatic-git-policy-cli";
/// The words this program's own notices begin with,
///  which the library that builds them takes from here.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::MESSAGE_PREFIX;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::PUSH_QUEUED_LINE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::STOPPED_EXIT_CODE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::StopCause;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::{
    PushStopWords,
    stalled_reason,
};

/// What:
///  The program's record of the children this process started,
///  as the value a watched run writes its note through.
/// Why:
///   A lock file a Git that was killed left behind is explained by that record,
///  and the run alone knows the number of the child it started;
///  a value the caller hands in writes the note without the run naming the record,
///  so the watcher library still stands alone
///  and the note keeps its place before the child's number can reach a client that ends it.
///  It stands in the file that runs a program the wrapper started until it ends,
///  beside the lock ledger that file already names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheNoteOfAStartedChild implements NoteTheChildStarted { noteTheChildStarted(pid: number) { noteChildStarted(pid); } }
/// ```
pub(crate) struct TheNoteOfAStartedChild;

/// What:
///  The note a watched run writes for the child it started.
/// Why:
///   The record explains a lock a killed Git left behind,
///  and the run alone knows the number that record names.
impl monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::NoteTheChildStarted
    for TheNoteOfAStartedChild
{
    /// Add the line for `pid` to the remembered repository's record of what this process started.
    fn note_the_child_started(
        &self,
        pid: u32,
    ) {
        note_child_started(pid);
    }
}

/// The output a run keeps,
/// read back through whole lines,
/// and the line that says only the head of it is kept.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_push_output::{
    kept_output_text,
    read_output,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_wait_until_done::MAX_PUSH_OUTPUT;
/// The words of a wait line,
/// which the attempt's own line adds once.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_wait_until_done::wait_line_words;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_wait_until_done::wait_until_done_noting;

/// What:
///  The name a run goes by in the lines about it:
/// the program's file name and its first word that is not an option,
/// as in `git push`,
/// `git fetch` or `git-lfs push`.
/// Why:
///   The wait line must say which of the wrapper's network runs is waiting,
/// and the command is the only thing that knows.
/// The values of Git's `-c` and `-C` options are skipped with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [program, ...args] = command; return [basename(program), args.find((word) => !word.startsWith('-'))].join(' ');
/// ```
pub fn command_label(command: &Command) -> String {
    let program: String = command
        .get_program()
        .to_string_lossy()
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_owned();
    let mut arguments = command.get_args();
    return match first_word(&mut arguments) {
        Some(word) => format!("{program} {word}"),
        None => program,
    };
}

/// What:
///  The attempt a push that ended leaves:
///  its own status,
///  the signal beside the code when one ended it,
/// and the output it kept.
/// Why:
///   A run that ended is never a stopped push,
///  so no limit's code replaces the status the program chose;
///  `outcome_of` maps the status the way the wrapper's exit and its notices read it,
///  a death by a signal included,
///  because `128 + N` alone cannot tell that from a status the program chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endedAttempt(status, kept) => ({ exitCode: codeOf(status), signal: signalOf(status), output: kept })
/// ```
fn ended_attempt(
    status: ExitStatus,
    kept: String,
) -> PushAttempt {
    let outcome: monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome =
        monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::outcome_of(status);
    return PushAttempt {
        exit_code: i64::from(crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::exit_code(outcome)),
        signal: match outcome {
            monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome::Signaled(signal) => Some(signal),
            monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome::Exited(_) => None,
        },
        output: kept,
    };
}

/// What:
///  The line that names a run's wait for its remote.
/// Why:
///   The attempt's output and the journal name the program once already,
///  so the line adds the words only,
///  and the diagnostic of the moment carries the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: ${waitLineWords(label, report)}`
/// ```
fn wait_line(
    label: &str,
    report: &WaitReport,
) -> String {
    return format!("{TAG}: {}", wait_line_words(label, report));
}

/// What:
///  Run a push command to its end or its deadline and capture its interleaved output.
/// Why:
///   Both streams share one anonymous file so lines keep the order Git wrote them,
///  and a file needs no reader thread that a stuck helper could keep alive.
///  A stopped push becomes an attempt that says so,
///  so the commit stays saved and the report is recorded for later invocations;
/// an attempt whose references the remote already holds says that instead,
/// so a published branch is never reported as a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBoundedPush({ command, deadlineMs, graceMs }): Promise<PushAttempt>;
/// ```
pub fn run_bounded_push_once(
    command: Command,
    patience: Patience,
    grace: Duration,
    environment: &[(OsString, OsString)],
) -> Result<PushAttempt, SingleFlightError> {
    return run_bounded_push_once_naming(command, patience, grace, environment, None);
}

/// What:
///  The same run,
/// with the server a stop names when the caller already knows it.
/// Why:
///   The synchronous face enters the runtime for the same awaited run,
///  so the name travels exactly as it does on the awaited face.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runOnRuntime(runBoundedPushAwaitingNamed({ command, server }))
/// ```
pub fn run_bounded_push_once_naming(
    command: Command,
    patience: Patience,
    grace: Duration,
    environment: &[(OsString, OsString)],
    server: Option<&str>,
) -> Result<PushAttempt, SingleFlightError> {
    return match run_on_runtime(run_bounded_push_awaiting_naming(
        command,
        patience,
        grace,
        environment,
        server,
    )) {
        Ok(attempt) => attempt,
        Err(refusal) => Err(SingleFlightError::Start(std::io::Error::other(
            refusal.to_string(),
        ))),
    };
}

/// What:
///  `run_bounded_push_once` as a task of the runtime:
/// every wait in it is awaited,
/// and no worker is held while the push runs.
/// Why:
///   The synchronous face enters the runtime until the callers are asynchronous themselves;
/// from inside the runtime that face refuses,
/// and this one is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = await runBoundedPushAwaiting({ command, patience, graceMs, environment });
/// ```
pub async fn run_bounded_push_awaiting(
    command: Command,
    patience: Patience,
    grace: Duration,
    environment: &[(OsString, OsString)],
) -> Result<PushAttempt, SingleFlightError> {
    return run_bounded_push_awaiting_naming(command, patience, grace, environment, None).await;
}

/// What:
///  The same run,
/// with the server a stop names when the caller already knows it.
/// Why:
///   An upload's server is its LFS endpoint,
///  which the upload plan read from the configuration,
///  and the destination a push names is not it:
///  a stop of an upload that asks the destination would name a server the upload never contacted.
///  Every other run names none here and keeps the destination's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = await runBoundedPushAwaitingNamed({ command, patience, graceMs, environment, server });
/// ```
pub async fn run_bounded_push_awaiting_naming(
    mut command: Command,
    patience: Patience,
    grace: Duration,
    environment: &[(OsString, OsString)],
    server: Option<&str>,
) -> Result<PushAttempt, SingleFlightError> {
    // The service's shutdown waits for this push and ends it when the service is stopped; a push that would begin after the stop is not
    //  started, and is queued for the next service as every stopped push is.
    let mut unfinished: Unfinished = match begin_unfinished_work(false, "git push") {
        Ok(counted) => counted,
        Err(refusal) => {
            return Ok(PushAttempt {
                exit_code: STOPPED_EXIT_CODE,
                signal: None,
                output: format!("monochromatic-git-policy-cli: {refusal}. {PUSH_QUEUED_LINE}"),
            });
        }
    };
    let stop: Option<StopArm> = unfinished.take_arm();
    let mut output: File =
        scratch_file(environment, SCRATCH_PLACES).map_err(SingleFlightError::Start)?;
    let for_stdout: File = output.try_clone().map_err(SingleFlightError::Start)?;
    let for_stderr: File = output.try_clone().map_err(SingleFlightError::Start)?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(for_stdout))
        .stderr(Stdio::from(for_stderr));
    let label: String = command_label(&command);
    // How a stop names the server, read from the command before it is given to the child; asked for only if a stop needs it,
    //  so a push that lands pays nothing for it.
    let mut naming: ServerNaming<'_> = ServerNaming::of(&command, environment);
    naming.named_by_the_caller(server);
    // Taken before the push starts, so a lock born earlier is never taken for the push's.
    let locks: LockLedger = LockLedger::before_start(&command);
    // What: `push_program_starting()` records that a program sending a push is about to run; the record goes when the
    //       value is dropped, at the end of this function.
    // Why:  A killed service leaves this Git running, and the next one must not push beside it.
    let program = push_program_starting();
    let started: Child = spawn_retrying_without_blocking(&mut command)
        .await
        .map_err(SingleFlightError::Start)?;
    // What: `.id()` is the child's process number.
    // Why:  A later service watches that number end.
    program.started(started.id());
    drop(command);
    let mut child: OwnedChild = adopt(started);
    let mut waits: Vec<WaitReport> = Vec::new();
    let ended: Result<ExitStatus, StopCause> = wait_until_done_noting(
        &mut child,
        &[&output],
        patience,
        label.as_str(),
        &mut waits,
        stop.as_ref(),
        connected_window(environment),
        push_minimum_rate_bytes(environment),
    )
    .await?;
    if ended.is_err() {
        stop_push(child, grace, locks).await;
    }
    // A push that ends in the pause between two looks can still have printed past the cap. Its output is the log a person
    //  reads, not Git's answer, so the attempt keeps the push's own status; but the text kept is the head of it, and passing
    //  that for all of it would be the same silence a shortened answer is.
    let (captured, cut): (String, bool) = read_output(&mut output)?;
    let shortened: bool = ended.is_ok() && cut;
    let mut shown_text: String = kept_output_text(captured.as_str(), shortened, label.as_str());
    // A wait is said once more, in the push's own output (the journal's `pushed` entry and the person's terminal carry it).
    for report in &waits {
        let line: String = wait_line(label.as_str(), report);
        if !shown_text.is_empty() {
            shown_text.push('\n');
        }
        shown_text.push_str(line.as_str());
    }
    let shown: &str = shown_text.as_str();
    return Ok(match ended {
        Ok(status) => ended_attempt(status, shown_text),
        Err(cause) => {
            let reason: String = match cause {
                StopCause::Deadline => format!(
                    "monochromatic-git-policy-cli: git push did not finish within {} seconds and was stopped (limit=deadline); \
                     {}. {PUSH_QUEUED_LINE} Hint: if you were pushing over a slow or \
                     offline connection, your commit is already saved; push again when the connection works.",
                    match patience {
                        Patience::Fixed(limit) => limit.as_secs(),
                        Patience::Progress {
                            stall,
                            ..
                        } => stall.as_secs(),
                    },
                    extend_clause()
                ),
                StopCause::Stalled(report) => {
                    // The server is asked for here, once, because a run that was not stopped never needed it;
                    //  what the run's own output named is read first, because that is the server it really reached.
                    naming.consider_output(shown);
                    naming.ask().await;
                    stalled_reason(
                        &PushStopWords {
                            label: label.as_str(),
                            named: naming.server(),
                            advice: extend_clause().as_str(),
                            stall_variable: PUSH_DEADLINE_VARIABLE,
                            minimum_rate_variable: PUSH_MINIMUM_RATE_VARIABLE,
                            message_prefix: MESSAGE_PREFIX.current,
                        },
                        &report,
                    )
                }
                StopCause::ServiceStopped => format!(
                    "monochromatic-git-policy-cli: git push was ended because the service was stopped (limit=service-stop); \
                     {PUSH_QUEUED_LINE}"
                ),
                StopCause::Flood => format!(
                    "monochromatic-git-policy-cli: git push wrote more than {MAX_PUSH_OUTPUT} bytes of output and was stopped. Hint: if a hook or the \
                     remote prints this much, run `git ls-remote` to see whether your commits arrived, and read the \
                     hook's own output by running it directly before pushing again."
                ),
            };
            debug(TAG, &reason);
            let joined: String = if shown.is_empty() {
                reason
            } else {
                format!("{shown}\n{reason}")
            };
            PushAttempt {
                exit_code: STOPPED_EXIT_CODE,
                signal: None,
                output: joined,
            }
        }
    });
}

/// Bounded push behavior is controlled in the test module.
#[cfg(test)]
#[path = "bounded_push_tests.rs"]
mod tests;

/// Controls that the waits are awaited on the runtime stay out of the release executable.
#[cfg(test)]
#[path = "bounded_push_awaiting_tests.rs"]
mod awaiting_tests;
