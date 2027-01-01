//! What:
//!  Running real Git for transaction,
//!  recovery and landing work:
//!  captured output,
//!  an optional private index and object store,
//!  extra or removed variables,
//!  and bytes on standard input.
//! Why:
//!  Every transaction step asks Git a question or writes an object;
//!  one runner keeps every such start an argument array (never a shell string) carrying the wrapper's child
//!      environment overlay (lock PID injection),
//!  as the incumbent's `runTransactionGit` does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { stdout } = await runTransactionGit({ gitPath, cwd, args, indexPath, input });
//! ```

/// The word this program's notices begin with,
///  which the watcher takes from this file because a library names no program.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::MESSAGE_PREFIX;
/// The watched run that announces a step that takes long and stops it at the bound.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::kinds_of_git_step::class_of;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::kinds_of_git_step::{
    CHILD_WAIT_VARIABLE,
    ChildClass,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::grace_for;
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within_for_a_stop;
/// The bound of a step,
/// which the controls of the steps' bounds still ask.
#[cfg(test)]
#[cfg(test)]
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::connected_window;
/// Starts that ride out a short shortage of processes.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::{
    RefusableStart,
    START_RETRY_BUDGET,
    retry_refused_start_with,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
use crate::running_the_real_git_program::answering_questions_without_starting_git::trying_in_process_answers_first::try_request;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitFailure;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::command_text;
/// The step both faces start,
/// what it answers once it ended,
/// and how one start's answer is read.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::transaction_git_step_about_to_start::{
    StepAboutToStart,
    answer_of_a_start,
    start_failure,
    step_about_to_start,
    step_finished,
    step_is_run_again,
};
/// The bound a step is given,
/// which the step's own preparation reads and the controls of the bounds still ask.
#[cfg(test)]
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::step_bound;
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::which_git_steps_run_again_or_end_early::may_be_rerun;
/// `OsString` is owned operating-system text of raw bytes.
use std::ffi::OsString;
/// A span of time,
/// for the bounded rerun.
use std::time::Duration;

/// What:
///  Run one request and capture its output,
///  whatever its exit code.
///       `std::io::Result<GitOutput>` is "the outcome,
///  or why Git could not start".
/// Why:
///   Callers that treat a non-zero exit as an answer (a conflict,
///  a missing ref) read the code themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTransactionGit({ ..., allowFailure: true })
/// ```
pub fn run_git(
    context: &GitContext,
    request: &GitRequest,
) -> std::io::Result<GitOutput> {
    // An exact read-only command line the in-process readers know costs no Git process.
    if let Some(answered) = try_request(context, request) {
        return Ok(answered);
    }
    let label: String =
        crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::git_step_label(request.arguments.as_slice());
    // A step that is starting takes the note of an earlier failure with it: only the step running last can be the reason a
    //  command stops (`git_step_failure.rs`). A run beside another step of the command is not that step, so it leaves the
    //  note where it found it (`GitRequest::beside_another_step`).
    if !request.beside_another_step {
        crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::git_step_failure::clear_failed_step();
    }
    let entered = crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step(label.as_str());
    let output: std::io::Result<GitOutput> = run_git_pausing(
        context,
        request,
        START_RETRY_BUDGET,
        &mut std::thread::sleep,
    );
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::end_step(entered);
    return output;
}

/// What:
///  Run one request,
/// running it again within the budget when Git reports a refused process or thread
///  and the command is harmless to run twice.
///  After the budget the last output is returned as it was,
/// so the caller reports Git's own words.
/// Why:
///   The command is rebuilt for each run,
/// so its input file is fresh.
///  A start that already waited out its own budget is not waited for again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await retryWhile(() => runGitOnce(request), (output) => refusedBySystem(output) && mayBeRerun(request));
/// ```
fn run_git_pausing(
    context: &GitContext,
    request: &GitRequest,
    budget: Duration,
    pause: &mut dyn FnMut(Duration),
) -> std::io::Result<GitOutput> {
    if !may_be_rerun(request) {
        return run_git_once(context, request);
    }
    let what: String = command_text(&request.arguments);
    let mut attempt: RefusableGitRun<'_> = RefusableGitRun {
        context,
        request,
        refused: None,
    };
    let result: std::io::Result<GitOutput> =
        retry_refused_start_with(what.as_str(), budget, pause, &mut attempt);
    match (result, attempt.refused.take()) {
        (Ok(finished), _) => return Ok(finished),
        (Err(error), Some(last)) if error.kind() == std::io::ErrorKind::WouldBlock => {
            return Ok(last);
        }
        (Err(error), _) => return Err(error),
    }
}

/// What:
///  One run of a request that the retry may start again:
/// the run,
/// and the output Git gave when the system refused it a process.
/// Why:
///   The retry takes its start as a value;
/// a refusal is told to the retry as `WouldBlock` and the output that carried it is kept here,
/// so that after the budget the caller can return Git's own last words.
///  Both faces start this one value:
/// the synchronous face below,
/// and the awaited face (`transaction_git_awaiting.rs`),
///  so neither can keep a different part of a refused run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RefusableGitRun implements RefusableStart<GitOutput> { refused?: GitOutput; start() {} }
/// ```
pub(crate) struct RefusableGitRun<'a> {
    /// The Git program and the directories the run uses.
    pub(crate) context: &'a GitContext,
    /// What to run.
    pub(crate) request: &'a GitRequest,
    /// The last output Git gave when the system refused it a process.
    pub(crate) refused: Option<GitOutput>,
}

impl RefusableStart<GitOutput> for RefusableGitRun<'_> {
    fn start(&mut self) -> std::io::Result<GitOutput> {
        // What:     `match run_git_once(...)` opens the run's answer: the output Git gave, or the failure that ended it.
        // Why:      The two are read differently, and a failure is turned into the retry's own shape before it travels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const finished = attempt(() => runGitOnce(context, request));
        // ```
        let finished: GitOutput = match run_git_once(self.context, self.request) {
            Ok(finished) => finished,
            // What:     `start_failure(error)` makes a refusal the retry waits out, and hands any other failure on.
            // Why:      The awaited face reads this start the same way, and the rule is `start_failure`'s.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Err: return fail(startFailure(error));
            // ```
            Err(error) => return Err(start_failure(error)),
        };
        // What:     `answer_of_a_start(...)` keeps a refused run's output and tells the retry to ask again.
        // Why:      The rule of one start's answer is shared with the awaited face.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answerOfAStart(this.refused, finished);
        // ```
        return answer_of_a_start(&mut self.refused, finished);
    }
}

/// What:
///  Where `run_git_once_with` asks for the watch terms of a start,
/// once for each start.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The production entry reads the terms of the request's class;
/// tests choose short ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WatchTermsSource { terms(): WatchTerms }
/// ```
pub(crate) trait WatchTermsSource {
    /// The terms for the next start.
    fn terms(&self) -> WatchTerms;
}

/// The watch terms of the class a request belongs to,
/// asked again at each start.
pub(crate) struct TermsOfRequest<'a> {
    /// The request whose subcommand names the class,
    ///  and the run it belongs to,
    ///  which says whether the step is one of a landing's.
    pub(crate) request: &'a GitRequest,
    /// The run the step belongs to.
    pub(crate) context: &'a GitContext,
}

impl WatchTermsSource for TermsOfRequest<'_> {
    fn terms(&self) -> WatchTerms {
        return terms_for_request(self.context, self.request);
    }
}

/// What:
///  Run one request once and capture its output,
/// whatever its exit code.
/// Why:
///   The command and its input file are built here,
/// so every run starts from the request alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTransactionGitOnce({ gitPath, cwd, args })
/// ```
fn run_git_once(
    context: &GitContext,
    request: &GitRequest,
) -> std::io::Result<GitOutput> {
    return run_git_once_with(
        context,
        request,
        &TermsOfRequest {
            request,
            context,
        },
    );
}

/// What:
///  The terms a watched step of `class` runs under:
/// how long it may show no sign of work,
/// how often its wait is announced,
/// how long a connected transfer may stay silent,
/// and the name of the variable a person changes its window with.
/// Why:
///   The watcher is a library's job and knows nothing of the kinds of step a Git wrapper runs;
/// the quiet windows,
/// the grace before the first notice,
/// the connected window and the variable are this program's figures,
/// and one function builds the terms from them so the synchronous face and the task of the runtime wait under the same
///  ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchTermsOf(class, onALanding) // { limitMs: class.limit(), cadence: class.cadence(), connectedWindowMs, variable }
/// ```
pub(crate) fn watch_terms_of(
    class: ChildClass,
    on_a_landing: bool,
) -> WatchTerms {
    let interval: Cadence = Cadence::from_environment(
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
    );
    let limit: Duration = class.limit();
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    return WatchTerms {
        limit,
        cadence: Cadence {
            grace: grace_for(class.notice_grace(), interval.interval, limit),
            interval: interval.interval,
        },
        notices: crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_deadline_advice::notices_writer(),
        on_a_landing,
        connected_window: connected_window(environment.as_slice()),
        window_variable: CHILD_WAIT_VARIABLE,
        message_prefix: MESSAGE_PREFIX.current,
    };
}

/// What:
///  The terms of a step that reads objects through a long-lived reader:
/// those of an object-writing step,
/// the longer class,
///  because one request can name a large blob.
/// Why:
///   The reader watches one request at a time and its request can name a blob of any size,
/// so it runs under the bulk class on purpose (a `cat-file` that answers one query through `run_git` is a quick query step).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchTermsOf(BULK, false)
/// ```
pub(crate) fn object_reader_terms() -> WatchTerms {
    return watch_terms_of(ChildClass::Object, false);
}

/// What:
///  How the object reader's wait names itself in notices and in the timeout sentence.
/// Why:
///   The reader runs under the bulk class on purpose,
/// and its subject says so like every other step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `git cat-file --batch, ${labelOf(BULK)}`
/// ```
pub(crate) fn reader_subject() -> String {
    return format!("git cat-file --batch, {}", ChildClass::Object.label());
}

/// What:
///  The watch terms of a request:
/// those of the class its subcommand belongs to.
/// Why:
///   A query step and a bulk step are stopped at different bounds,
/// so the choice is one function a test can pin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// termsForClass(classOf(request.args))
/// ```
pub(crate) fn terms_for_request(
    context: &GitContext,
    request: &GitRequest,
) -> WatchTerms {
    return watch_terms_of(
        class_of(request.arguments.as_slice()),
        context.step_record.on_a_landing(),
    );
}

/// What:
///  `run_git_once` with the notice cadence,
/// the quiet window and the notice sink of its wait made by `terms`,
/// which is asked
///  for again at each start.
///  A step that shows no sign of work for the window is ended and run once more;
/// a step that may not be run twice is only waited for.
/// Why:
///   The production entry reads the terms from the environment;
///  tests choose short ones and read the notices from a buffer.
///  The owner's rule:
/// "End Git,
/// hold hooks (Recommended)":
/// a Git child with no progress is ended and its step redone,
/// and a person's hook is never ended (none runs below a step the wrapper starts,
/// `hooks_off.rs`).
/// Redoing is limited to the steps
///  that are safe to run twice (`may_be_rerun`);
/// a step that is quiet again in its redo is reported with the sentence of `watched_timeout_text`.
/// That the redo happens once is the coordinator's reading of "redone" (audit,
/// pick 4),
/// open to veto.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await runOnce(terms()); } catch (quiet) { if (!mayBeRerun(request)) throw quiet; return await runOnce(terms()); }
/// ```
fn run_git_once_with(
    context: &GitContext,
    request: &GitRequest,
    terms: &dyn WatchTermsSource,
) -> std::io::Result<GitOutput> {
    let first: std::io::Result<GitOutput> = run_git_watched(context, request, terms.terms());
    return match first {
        Err(error)
            if error.kind() == std::io::ErrorKind::TimedOut
                && may_be_rerun(request)
                && !monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::is_ceiling(&error) =>
        {
            let mut notices = crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_deadline_advice::notices_writer();
            step_is_run_again(request, notices.as_mut());
            run_git_watched(context, request, terms.terms())
        }
        other => other,
    };
}

/// What:
///  Start one request once under a watch and capture its output,
/// whatever its exit code.
/// Why:
///   The command and its input file are built here,
/// so every run starts from the request alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWatched({ gitPath, cwd, args, terms, stoppable: mayBeRerun(request) })
/// ```
fn run_git_watched(
    context: &GitContext,
    request: &GitRequest,
    terms: WatchTerms,
) -> std::io::Result<GitOutput> {
    // What:     `step_about_to_start(...)` makes everything the step needs before it starts: the child command, its input,
    //           the words that name it, its watch terms, its bound and its record.
    // Why:      The awaited face makes the same value, so a step cannot be started with a different bound or a different name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = stepAboutToStart({ context, request, terms });
    // ```
    let mut step: StepAboutToStart = step_about_to_start(context, request, terms)?;
    // What:     `output_watched_within_for_a_stop(...)` starts the step on this thread and reads its output,
    //           ending it at its ceiling or when a stop asks;
    //           it answers the child's `Output`, or the failure that kept the child from starting.
    // Why:      This is the whole difference between the two faces: the awaited one waits for the same step on the runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watched = outputWatchedWithinForAStop(step.command, step.subject, step.ledgerStep, step.terms, step.stoppable, step.bound, step.aStopLetsItFinish, after, note, request.startedChild);
    // ```
    // What:     `SweepTheLocks::before_start` takes the ledger of this step before its child exists, and the watch runs its
    //           sweep inside its own task once a stop has ended the child.
    // Why:      This face is on no runtime worker, and the value is built here so the caller names no lock folder.
    let after: Option<
        std::sync::Arc<dyn monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::AfterTheStop>,
    > = Some(std::sync::Arc::new(
        crate::running_the_real_git_program::clearing_leftover_reference_locks::sweeping_the_locks_a_stopped_step_left::SweepTheLocks::before_start(
            &step.command,
        ),
    ));
    // What:     the note of the child this step starts, written into this process's record of the children it started
    //           before the child's number can reach a client that ends it.
    // Why:      a lock a killed Git leaves behind is explained by that record, and the run writes the note in the one
    //           moment between the child's start and the publication an abandon signals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = new TheNoteOfAStartedChild();
    // ```
    let note: Option<
        std::sync::Arc<dyn monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::NoteTheChildStarted>,
    > = Some(std::sync::Arc::new(
        crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_push::TheNoteOfAStartedChild,
    ));
    let mut watched_child = None;
    if let Some(cell) = request.started_child.as_ref() {
        watched_child = Some(monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::TheChildACallerWatches {
            cell,
            abandoned: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::ABANDONED_CHILD,
        });
    }
    let watched: std::io::Result<std::process::Output> = output_watched_within_for_a_stop(
        &mut step.command,
        step.subject.as_str(),
        step.ledger_step.as_str(),
        step.terms,
        step.stoppable,
        step.bound,
        step.a_stop_lets_it_finish,
        after,
        note,
        // What: The cell this read publishes its child into, with the word the caller's abandon writes there.
        // Why:  The runner ends a child the moment it is published when that word stands in the cell, so the one
        //       marker word a step is abandoned with is the program's and arrives at the library from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // request.startedChild ? { cell: request.startedChild, abandoned: ABANDONED_CHILD } : undefined
        // ```
        watched_child,
    );
    // What:     `step_finished(&step, request, watched?)` writes the step into the ledger and turns the child's output into
    //           the answer a caller reads; the `?` hands a start failure on and skips the ledger, as the synchronous face did.
    // Why:      The ledger entry and the answer are the awaited face's too, and they are written in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stepFinished(step.ledgerStep, request, step.began, watched);
    // ```
    return Ok(step_finished(
        step.ledger_step.as_str(),
        request,
        step.began,
        watched?,
    ));
}

/// What:
///  Run one request and require success;
///  a start failure or a non-zero exit is a failure naming the command and quoting Git's standard error.
/// Why:
///   Most transaction steps cannot continue without Git's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTransactionGit({ gitPath, cwd, args }) // throws CommitTransactionGitError
/// ```
pub fn run_git_checked(
    context: &GitContext,
    request: &GitRequest,
) -> Result<GitOutput, GitFailure> {
    return checked_from(run_git(context, request), request.arguments.as_slice());
}

/// What:
///  Turn the outcome of a run into the checked result:
///  success needs a start and a zero exit,
/// and each failure names the command.
/// Why:
///   A step stopped at its bound did start,
/// and its own text already says which command and why;
///  every other start failure and every non-zero exit is named here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkedFrom(outcome: GitOutput | Error, args: string[]): GitOutput; // throws CommitTransactionGitError
/// ```
pub(crate) fn checked_from(
    outcome: std::io::Result<GitOutput>,
    arguments: &[OsString],
) -> Result<GitOutput, GitFailure> {
    let step: String = crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::git_step_label(arguments);
    let output: GitOutput = match outcome {
        Ok(finished) => finished,
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
            crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::git_step_failure::note_failed_step(step.as_str(), None);
            return Err(GitFailure(error.to_string()));
        }
        Err(error) => {
            crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::git_step_failure::note_failed_step(step.as_str(), None);
            return Err(GitFailure(format!(
                "{} could not start: {error}",
                command_text(arguments)
            )));
        }
    };
    if !output.succeeded() {
        crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::git_step_failure::note_failed_step(step.as_str(), output.code);
        return Err(GitFailure(format!(
            "{} failed: {}",
            command_text(arguments),
            output.error_text()
        )));
    }
    return Ok(output);
}

/// Real-Git runner controls stay out of the release executable.
#[cfg(test)]
#[path = "transaction_git_tests.rs"]
mod tests;
