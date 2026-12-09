//! What:
//!  The one-shot run of a watched step:
//! a command started with its output read whole through pipes,
//!  announced by a watch,
//! and ended by it at the step's ceiling or when it shows no sign of work.
//! Why:
//!  `child_watch.rs` holds the watch itself and what a wait on a child marks;
//! the run of a whole step uses it
//!  and none of the watch's own parts,
//! so it sits in a file of its own and `child_watch.rs` re-exports its face.
//!  The hold a control takes between the step's end and its clear
//! sits in `child_watch_one_shot_clear_hold.rs`,
//!  which this file re-exports for the controls that name it here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const output = await spawnWatched(command, { waitingFor, ledgerStep, terms, stoppable, bound, aStopLetsItFinish });
//! ```

use crate::starting_programs_catching_signals_and_keeping_their_output::child_output_kept_in_files::Capture;
use crate::starting_programs_catching_signals_and_keeping_their_output::step_output_pipes_attached_before_the_child_starts::{
    StepPipes,
    attach_pipes,
    release_write_ends,
};
use crate::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
    StopArm,
    Unfinished,
    begin_unfinished_work,
};
use crate::watching_a_started_program_until_it_stops_making_progress::watching_a_child_program::ChildWatch;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
/// The seam where a control holds this run before its clear,
/// which the run waits at in a test build.
#[cfg(any(any(test, feature = "test-only-switches"), feature = "test-only-switches"))]
use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_clear_hold::hold_the_clear_where_a_control_asked;
use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_running_task::a_waiter_thread_is_refused_now;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::{
    NotKnown,
    Outlived,
    StepBound,
    ending_of_a_watched_step,
    not_known_text,
    output_of,
    refused_while_stopping,
};
use crate::starting_programs_catching_signals_and_keeping_their_output::starting_a_program_again_when_processes_run_out::RetryStart;
use std::process::{
    Child,
    Command,
    Output,
};
/// The shared handle a caller keeps of the cell it publishes its child's number into,
/// and the number type that cell holds.
use std::sync::Arc;
/// The three atomic operations the cell's publishes and clears are made with.
use std::sync::atomic::AtomicI32;
use std::time::Duration;

/// What:
///  `TheChildACallerWatches` is the cell a caller publishes the number of the step it watches into,
///  and the one value that cell holds when the caller abandoned the run before the child existed.
/// Why:
///   The runner reads that value where it publishes the child and ends the child at once,
///  so an abandon lands whether it comes before or after the publication,
///  and the word for "abandoned" is the caller's:
///  the library reads it and names no file of the program for it.
///  A positive value in the cell is a process id and zero is no published child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheChildACallerWatches = { cell: AtomicI32; abandoned: number };
/// ```
pub struct TheChildACallerWatches<'a> {
    /// The cell the caller published its child's number into,
    /// and where an abandon writes the marker.
    pub cell: &'a Arc<AtomicI32>,
    /// The value the cell holds once the caller abandoned the run before a child was published.
    pub abandoned: i32,
}

/// What:
///  Run a command to its end and collect its output,
/// announcing the wait and ending the child when it shows no sign of work
///  for the window.
///  The command's input must be set by the caller;
///  its output streams are replaced by pipes.
/// Why:
///   `Command::output` blocks until the child ends and prints nothing meanwhile.
///  A Git step that stalls under load or behind a filter must say so,
/// and must not hold a commit for good;
/// a step that is slow
///  and works is waited for however long it takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await spawnWatched(command, { waitingFor, terms }); // throws on a stall
/// ```
pub fn output_watched(
    command: &mut Command,
    waiting_for: &str,
    terms: WatchTerms,
    bound: StepBound,
    // What:     the note of the started child this run writes, or nothing.
    // Why:      every face that starts a child can be handed the note, so no caller of this library loses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteTheChildStarted: ((pid: number) => void) | undefined
    // ```
    note_the_child_started: Option<
        std::sync::Arc<dyn crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::NoteTheChildStarted>,
    >,
) -> std::io::Result<Output> {
    return output_watched_stopping(
        command,
        waiting_for,
        waiting_for,
        terms,
        true,
        bound,
        note_the_child_started,
    );
}

/// What:
///  `output_watched`,
/// where `stoppable` says whether a child that shows no sign of work for the window is ended,
/// and
///  `ledger_step` names the step under which its longest quiet gap is kept.
/// Why:
///   A step that is not safe to run twice is announced at the usual interval and waited for as long as it lives;
/// the caller
///  starts a stoppable step again when this returns the `TimedOut` error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await spawnWatched(command, { waitingFor, ledgerStep, terms, stoppable }); // throws on a stall
/// ```
pub fn output_watched_stopping(
    command: &mut Command,
    waiting_for: &str,
    ledger_step: &str,
    terms: WatchTerms,
    stoppable: bool,
    bound: StepBound,
    // What:     the note of the started child this run writes, or nothing.
    // Why:      every face that starts a child can be handed the note, so no caller of this library loses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteTheChildStarted: ((pid: number) => void) | undefined
    // ```
    note_the_child_started: Option<
        std::sync::Arc<dyn crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::NoteTheChildStarted>,
    >,
) -> std::io::Result<Output> {
    return output_watched_within(
        command,
        waiting_for,
        ledger_step,
        terms,
        stoppable,
        bound,
        note_the_child_started,
    );
}

/// What:
///  `output_watched_stopping` where the step is ended at `ceiling` whatever it shows,
/// or never ended for its length when there is
///  none.
/// Why:
///   The owner's rule is that nothing waits for ever;
/// the ceiling is what ends a step that keeps working and one that may not be
///  ended for being quiet.
/// A step with no ceiling is a write in place that is not safe to run twice (owner,
/// 2026-11-04:
/// "Never cut
///  a branch write (Recommended)";
/// `transaction_git.rs`,
/// `step_bound`):
/// ending it in the middle of its write could cost the
///  person's data,
/// so only the person ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await spawnWatched(command, { waitingFor, ledgerStep, terms, stoppable, ceilingMs }); // throws on a stall or the ceiling
/// ```
pub fn output_watched_within(
    command: &mut Command,
    waiting_for: &str,
    ledger_step: &str,
    terms: WatchTerms,
    stoppable: bool,
    bound: StepBound,
    // What:     the note of the started child this run writes, or nothing.
    // Why:      the run writes it between the child's start and the publication of its number, and only its caller
    //           knows where a note is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteTheChildStarted: ((pid: number) => void) | undefined
    // ```
    note_the_child_started: Option<
        std::sync::Arc<dyn crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::NoteTheChildStarted>,
    >,
) -> std::io::Result<Output> {
    return output_watched_within_for_a_stop(
        command,
        waiting_for,
        ledger_step,
        terms,
        stoppable,
        bound,
        false,
        None,
        note_the_child_started,
        None,
    );
}

/// What:
///  `output_watched_within` where the service's stop may be told to let the step finish.
/// Why:
///   The owner's pick of 2026-11-08 ("B:
/// let a branch write finish (Recommended)"):
/// a stop does not end the branch write.
/// Its count stays,
/// so the shutdown waits for it up to its own bound and the service ends after it;
/// what is still running then is left to the manager's final kill (`KillMode=mixed` in the service unit),
/// and the batch's open intent and the commit on its scratch branch are what recovery reads.
/// Every other step is ended by the stop as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await spawnWatched(command, { waitingFor, ledgerStep, terms, stoppable, bound, aStopWaits });
/// ```
pub fn output_watched_within_for_a_stop(
    command: &mut Command,
    waiting_for: &str,
    ledger_step: &str,
    terms: WatchTerms,
    stoppable: bool,
    bound: StepBound,
    a_stop_lets_it_finish: bool,
    after_the_stop: Option<
        std::sync::Arc<dyn crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::AfterTheStop>,
    >,
    // What:     the note of the started child this run writes, or nothing, beside the after-stop value.
    // Why:      the run writes it between the child's start and the publication of its number, and only its caller
    //           knows where a note is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteTheChildStarted: ((pid: number) => void) | undefined
    // ```
    note_the_child_started: Option<
        std::sync::Arc<dyn crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::NoteTheChildStarted>,
    >,
    started_child: Option<TheChildACallerWatches<'_>>,
) -> std::io::Result<Output> {
    // The words of a quiet ending are the caller's variable's, and the terms are moved into the watch below.
    let window_variable: &'static str = terms.window_variable;
    // What the caller calls this program, which every line this file adds to a capture begins with.
    let message_prefix: &'static str = terms.message_prefix;
    let ceiling: Option<Duration> = match bound {
        StepBound::EndAt(limit) => Some(limit),
        StepBound::LeaveRunning {
            ..
        }
        | StepBound::Unbounded => None,
    };
    // A step that is never ended writes into files that outlive this command, not into pipes this command holds: when the command
    // stops waiting and exits, the step must find its output open, or it dies of SIGPIPE at its next write, which is a cut. A step
    // that is ended at its ceiling is read to its end by this command through pipes on the runtime, every byte of it; the pipes are
    // made before the child starts, so a refusal starts nothing.
    let (captured, pipes): (Option<Capture>, Option<StepPipes>) = match bound {
        StepBound::EndAt(_) => (None, Some(attach_pipes(command)?)),
        StepBound::LeaveRunning {
            ..
        }
        | StepBound::Unbounded => (Some(Capture::new()?), None),
    };
    if let Some(files) = captured.as_ref() {
        let (out, err) = files.stdio()?;
        command.stdout(out).stderr(err);
    }
    // The service's shutdown waits for this step and ends it when the service is stopped. A landing that is already unwinding after a stop
    //  may start the steps that undo what the stop cut (the side ref that keeps its commit); every other step begun after the stop is refused.
    let mut unfinished: Unfinished = match begin_unfinished_work(terms.on_a_landing, waiting_for) {
        Ok(counted) => counted,
        Err(refusal) => return Err(refused_while_stopping(&refusal)),
    };
    let spawned: std::io::Result<Child> = command.spawn_retrying();
    // The command holds the write ends of the pipes until they are replaced, and the readers see no end of output while it does.
    if pipes.is_some() {
        release_write_ends(command);
    }
    let child: Child = spawned?;
    // The caller's note names this Git before the cell below can hand its id to a client that ends it: an abandon
    //  signals the id it finds there, and a note written after that signal names a process that has already exited, for
    //  which the platform reports no birth identity, so the note is dropped and the record holds nothing that explains a
    //  lock this child took (issue 6535).
    note_the_child_started.inspect(|note| note.note_the_child_started(child.id()));
    let published_child: Option<i32> = match started_child.as_ref() {
        Some(cell) => {
            let published: i32 = child.id().try_into().unwrap_or(i32::MAX);
            // The owner may have abandoned the run before the child existed (the early size read, whose add refuses or
            //  declines the source before this thread reached its spawn). The abandon writes the caller's own marker, and the
            //  child then ends here, the moment it is published, rather than running its whole length beside the command
            //  that will not use its answer (`worktree_clone_conversion_size_read.rs`, `abandon`).
            match cell.cell.compare_exchange(
                0,
                published,
                std::sync::atomic::Ordering::SeqCst,
                std::sync::atomic::Ordering::SeqCst,
            ) {
                Ok(_) => {}
                Err(current) if current == cell.abandoned => {
                    // SAFETY: `published` is the id `spawn_retrying` just returned, so the child exists and is this process's.
                    let _ = unsafe { libc::kill(published, libc::SIGKILL) };
                    tracing::debug!(tag = "childWatch", message = format!("{waiting_for} was abandoned before its child was published, so child {published} is ended at publication").as_str());
                }
                Err(_published_by_somebody_else) => {}
            }
            Some(published)
        }
        None => None,
    };
    // A step that a stop lets finish keeps its count and takes no arm, so nothing ends it when the stop is told.
    let arm: Option<StopArm> = if a_stop_lets_it_finish {
        None
    } else {
        unfinished.take_arm()
    };
    let started: ChildWatch =
        ChildWatch::start_under_stop(waiting_for, child.id(), terms, after_the_stop, arm)
            .kept_as(ledger_step);
    // A step with no ceiling is waited for as long as it lives: the watch starts without one.
    let watch: ChildWatch = match ceiling {
        Some(limit) => started.within(limit),
        None => started,
    };
    if !stoppable {
        watch.never_stop();
    }
    // A step the command stops waiting for and leaves running says so in every notice: the notice names that bound, not a wait
    //  that has none (`wait_progress.rs`, `child_wait_line`).
    if let StepBound::LeaveRunning {
        after,
        extra,
    } = bound
    {
        watch.stops_waiting_after(after.saturating_add(extra));
    }
    // Whatever the watch could not do, the wait for the output carries the step's own ceiling: a watch that cannot run, and one
    // that may announce a wait but must not end it, both leave this wait as the only thing that ends the step at its ceiling
    // (the third review's finding 2). A watch whose pin proves the process is the one that ends the step, and this wait is then the
    // backstop behind it, later by the ending such a watch needs. A step with no ceiling is waited for as before.
    let carried: Option<crate::starting_programs_catching_signals_and_keeping_their_output::step_output_ceiling_carried_by_the_wait::CarriedCeiling> =
        crate::starting_programs_catching_signals_and_keeping_their_output::step_output_ceiling_carried_by_the_wait::carried_for(
            ceiling,
            watch.what_watches_the_step(),
        );
    watch.begin();
    let output: std::io::Result<Output> = match bound {
        StepBound::LeaveRunning {
            after,
            extra,
        } => {
            // The child moves to a thread that waits for it and collects its output, so the command can stop waiting and the child
            // goes on; the thread reaps it when it ends.
            let (sender, receiver) =
                std::sync::mpsc::channel::<std::io::Result<std::process::ExitStatus>>();
            // The child is handed over through a channel rather than moved into the closure, so a refused start leaves it here
            //  (`a_waiter_thread_is_refused_now`, and a system at its thread limit below).
            let (hand_over, taken) = std::sync::mpsc::channel::<Child>();
            let waiter = match a_waiter_thread_is_refused_now() {
                Some(refusal) => {
                    // Nothing was given the receiver, so it is dropped here: the channel closes, and the child comes back to this
                    //  command below to be reaped rather than left in a queue nobody reads.
                    drop(taken);
                    Err(refusal)
                }
                None => std::thread::Builder::new()
                    .name(String::from("left-running-step"))
                    .spawn(move || {
                        // A refused start drops this receiver with the closure, and the child is handed back to the caller below.
                        let Ok(mut leaving) = taken.recv() else {
                            return;
                        };
                        // The command may have stopped waiting; a closed channel is that case, and there is nobody to tell.
                        let _abandoned = sender.send(leaving.wait());
                    }),
            };
            // A child dropped with a refused start would run on unreaped and stay a zombie of this process once it ended, so it is
            //  kept by whoever can still collect it: the thread above, or a reaper of its own where no thread could start.
            if let Err(std::sync::mpsc::SendError(unwaited)) = hand_over.send(child) {
                crate::watching_a_started_program_until_it_stops_making_progress::stuck_children_reaped_when_the_kernel_lets_go::reap_soon(unwaited);
            }
            if let Err(error) = waiter {
                watch.end();
                return Err(std::io::Error::other(format!(
                    "{waiting_for} was started but {}",
                    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::refused_thread_sentence("wait for it", &error)
                )));
            }
            match receiver.recv_timeout(after.saturating_add(extra)) {
                Ok(finished) => match finished {
                    Ok(status) => Ok(output_of(status, captured.as_ref(), message_prefix)),
                    Err(error) => Err(error),
                },
                Err(_timeout_or_gone) => {
                    watch.end();
                    // Nobody will read what the step writes from here on, and it is held in memory until the step ends.
                    if let Some(files) = captured.as_ref() {
                        files.discard();
                    }
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        NotKnown(not_known_text(waiting_for, after, extra)),
                    ));
                }
            }
        }
        StepBound::EndAt(_) => match pipes {
            Some(open) => {
                let ended: std::io::Result<Output> =
                    open.read_until_the_child_ends(child, waiting_for, carried);
                // The child has exited by now, and its pipes are read for up to `OUTPUT_DRAIN_AFTER_EXIT` longer;
                //  before this clear the cell can still name an id no process has, and an abandon then signals that
                //  id, which is one of the two windows the integration recheck's Low 3 of 2026-11-22 names. The
                //  caller parses nothing before this line, which closed the wider window of Low 1. The value is
                //  cleared only when it is still this child's: an abandon that came earlier wrote the caller's marker,
                //  and a store would erase that marker (latent today, because `git ls-tree` is not rerunnable).
                #[cfg(any(
                    any(test, feature = "test-only-switches"),
                    feature = "test-only-switches"
                ))]
                hold_the_clear_where_a_control_asked();
                if let (Some(cell), Some(published)) = (started_child.as_ref(), published_child) {
                    let _ = cell.cell.compare_exchange(
                        published,
                        0,
                        std::sync::atomic::Ordering::SeqCst,
                        std::sync::atomic::Ordering::SeqCst,
                    );
                }
                ended
            }
            None => Err(std::io::Error::other(
                "a step that is ended at its ceiling had no pipes to read: a defect of the wrapper",
            )),
        },
        StepBound::Unbounded => {
            let mut waited_for: Child = child;
            match waited_for.wait() {
                Ok(status) => Ok(output_of(status, captured.as_ref(), message_prefix)),
                Err(error) => Err(error),
            }
        }
    };
    watch.end();
    // The stop ended the step: the caller is told so, whatever the step's own end looked like.
    let outlived: Outlived = Outlived {
        ended_by_the_stop: watch.ended_by_the_stop(),
        ceiling,
        ceiling_hit: watch.ceiling_hit(),
        the_watch_could_end_it: watch.could_end_the_step(),
        expired: watch.expired(),
        limit: watch.limit(),
        window_variable,
    };
    return match ending_of_a_watched_step(waiting_for, outlived) {
        Some(error) => Err(error),
        None => output,
    };
}
