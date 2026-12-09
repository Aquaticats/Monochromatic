//! What:
//!  Watches a child and ends it when it shows no sign of work.
//!  A started program is watched until it shows no sign of work:
//!  a task looks at it and at the programs it started,
//!  the clock marks a stop counts from are recorded,
//!  and the stop ends the child after a grace,
//!  with the words a person reads.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `child_watch_one_shot_clear_hold.rs`:
//!   The hold a control takes between a watched step's end and the clearing of the cell that published the child's number,
//!   the four facts of the whole process that make the window stand still,
//!   the seam the runner waits at,
//!   and the two calls a control makes on them.
//! - `longest_quiet_gaps.rs`:
//!   The longest quiet gap of every Git step and every tool this process ran,
//!   kept until a timing record takes it,
//!   A quiet gap is a stretch in which the step showed no sign of work,
//!   no bytes moved,
//!   no processor time,
//!   no task running or waiting for the disk (the signs of `push_progress.rs`).
//! - `member_signalled_through_its_pidfd.rs`:
//!   Signalling one member of a process tree,
//!   through a descriptor opened while the number still named it.
//! - `child_watch_signalling_only_the_child_that_was_started.rs`:
//!   How a stop reaches the child it started and never another command,
//!   the pin of a step's root taken while that child is this process's own unreaped child,
//!   the signals sent through that pin,
//!   and the processes below the root read through it.
//! - `push_progress_signs.rs`:
//!   What one look at one process of a push found,
//!   and the identities a look at a tree's sockets works with.
//! - `push_progress_meter.rs`:
//!   What one look at the push's tree finds,
//!   the bytes each process has moved and the processor time it has used,
//!   the connected sockets of the run with the bytes they carried,
//!   and the work of the tree summed so far.
//! - `is_a_thread_at_work.rs`:
//!   Whether one thread of this process is at work,
//!   judged with the signs the push meter reads for a child process,
//!   and the clock that says when the thread has shown none of them for a window.
//! - `stop_cause_and_words.rs`:
//!   The causes of a stop the wrapper gives a run,
//!   the report of one,
//!   which quiet window ended it,
//!   and the line a stalled push prints.
//! - `measuring_progress_of_a_program_and_what_it_started.rs`:
//!   The progress of a push,
//!   whether the push and everything it started are at work,
//!   sampled at a small interval,
//!   and the clock that stops it on a stall (no sign of work for the stall window,
//!   and no open connection to a remote).
//! - `stop_waits_while_a_member_cannot_be_interrupted.rs`:
//!   When a stop that asked its tree to end may force the end,
//!   at the end of its grace when every member can still act on a signal,
//!   and not before the stop's ceiling while a member is in uninterruptible sleep.
//! - `child_watch_running_task.rs`:
//!   The task a watch runs and the bound its end is given,
//!   with the refusal a control arms to stand in for a system that cannot make another thread.
//! - `stop_word.rs`:
//!   A stop's signal and the process the kernel named as its sender,
//!   kept as one word.
//! - `stuck_children_reaped_when_the_kernel_lets_go.rs`:
//!   The children this command stopped waiting for,
//!   gathered by a thread of their own,
//!   and what happens when the system refuses that thread.
//! - `wait_notice_clock.rs`:
//!   The shared clock of every wait notice,
//!   when the first line of a wait is due,
//!   how often it repeats,
//!   and the place in line a queued commit holds.
//! - `watch_clock_marks_and_stopping.rs`:
//!   What a child watch is made of below its public face,
//!   the terms a watch runs under,
//!   the marks the waiting thread sends,
//!   the shared flags,
//!   and the stopping of a child and the processes it started.
//! - `stop_of_the_service_noticed_by_its_children.rs`:
//!   How a stop of the commit service reaches the Git processes it waits for,
//!   the signal handler records the stop and writes one byte to a pipe,
//!   a task of the service's runtime reads the byte and tells every waiter,
//!   each waiter ends the one child it owns,
//!   and the same task ends the process by the signal once the work in flight has settled or its bound has passed.
//! - `child_watch_task_loop_and_notice.rs`:
//!   The loop of a child watch's task and the writing of its notices,
//!   wait for the next mark or the next look at the child's work,
//!   print or end the child,
//!   repeat.
//! - `watch_step_limits_and_errors.rs`:
//!   How a watched step may be ended and the errors that say it was,
//!   the bound a step runs under,
//!   the error of a step ended at its ceiling,
//!   the error of a step left running,
//!   and the text that names them.
//! - `wait_after_the_stop_saying_the_kernel_holds_it.rs`:
//!   The wait for a step whose ceiling's `SIGKILL` did not end it,
//!   the step is reaped here,
//!   and while the kernel has not released it,
//!   one line says so,
//!   naming the process the kernel is holding.
//! - `watching_a_child_program.rs`:
//!   A watcher for a wait that blocks inside a read or a wait on a child process,
//!   it prints a notice after the grace and at every interval while the wait lasts,
//!   and ends the child when it has shown no sign of work for the quiet window.
//! - `child_watch_one_shot_run.rs`:
//!   The one-shot run of a watched step,
//!   a command started with its output read whole through pipes,
//!   announced by a watch,
//!   and ended by it at the step's ceiling or when it shows no sign of work.
//! - `child_watch_output_watched_on_the_runtime.rs`:
//!   The watched one-shot run of `child_watch.rs` for a caller that is itself a task of the runtime,
//!   the child's start,
//!   its output and its end are awaited,
//!   so nothing of this wait blocks the worker that runs it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // watching_a_started_program_until_it_stops_making_progress/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// The hold a control takes between a watched step's end and the clearing of the cell that published the child's number,
/// the four facts of the whole process that make the window stand still,
/// the seam the runner waits at,
/// and the two calls a control makes on them.
pub mod child_watch_one_shot_clear_hold;

/// The longest quiet gap of every Git step and every tool this process ran,
/// kept until a timing record takes it,
/// A quiet gap is a stretch in which the step showed no sign of work,
/// no bytes moved,
/// no processor time,
/// no task running or waiting for the disk (the signs of `push_progress.rs`).
pub mod longest_quiet_gaps;

/// Signalling one member of a process tree,
/// through a descriptor opened while the number still named it.
pub mod member_signalled_through_its_pidfd;

/// How a stop reaches the child it started and never another command,
/// the pin of a step's root taken while that child is this process's own unreaped child,
/// the signals sent through that pin,
/// and the processes below the root read through it.
pub mod child_watch_signalling_only_the_child_that_was_started;

/// What one look at one process of a push found,
/// and the identities a look at a tree's sockets works with.
pub mod push_progress_signs;

/// What one look at the push's tree finds,
/// the bytes each process has moved and the processor time it has used,
/// the connected sockets of the run with the bytes they carried,
/// and the work of the tree summed so far.
pub mod push_progress_meter;

/// Whether one thread of this process is at work,
/// judged with the signs the push meter reads for a child process,
/// and the clock that says when the thread has shown none of them for a window.
pub mod is_a_thread_at_work;

/// The causes of a stop the wrapper gives a run,
/// the report of one,
/// which quiet window ended it,
/// and the line a stalled push prints.
pub mod stop_cause_and_words;

/// The progress of a push,
/// whether the push and everything it started are at work,
/// sampled at a small interval,
/// and the clock that stops it on a stall (no sign of work for the stall window,
/// and no open connection to a remote).
pub mod measuring_progress_of_a_program_and_what_it_started;

/// When a stop that asked its tree to end may force the end,
/// at the end of its grace when every member can still act on a signal,
/// and not before the stop's ceiling while a member is in uninterruptible sleep.
pub mod stop_waits_while_a_member_cannot_be_interrupted;

/// The task a watch runs and the bound its end is given,
/// with the refusal a control arms to stand in for a system that cannot make another thread.
pub mod child_watch_running_task;

/// A stop's signal and the process the kernel named as its sender,
/// kept as one word.
pub mod stop_word;

/// The children this command stopped waiting for,
/// gathered by a thread of their own,
/// and what happens when the system refuses that thread.
pub mod stuck_children_reaped_when_the_kernel_lets_go;

/// The shared clock of every wait notice,
/// when the first line of a wait is due,
/// how often it repeats,
/// and the place in line a queued commit holds.
pub mod wait_notice_clock;

/// What a child watch is made of below its public face,
/// the terms a watch runs under,
/// the marks the waiting thread sends,
/// the shared flags,
/// and the stopping of a child and the processes it started.
pub mod watch_clock_marks_and_stopping;

/// How a stop of the commit service reaches the Git processes it waits for,
/// the signal handler records the stop and writes one byte to a pipe,
/// a task of the service's runtime reads the byte and tells every waiter,
/// each waiter ends the one child it owns,
/// and the same task ends the process by the signal once the work in flight has settled or its bound has passed.
pub mod stop_of_the_service_noticed_by_its_children;

/// The loop of a child watch's task and the writing of its notices,
/// wait for the next mark or the next look at the child's work,
/// print or end the child,
/// repeat.
pub mod child_watch_task_loop_and_notice;

/// How a watched step may be ended and the errors that say it was,
/// the bound a step runs under,
/// the error of a step ended at its ceiling,
/// the error of a step left running,
/// and the text that names them.
pub mod watch_step_limits_and_errors;

/// The wait for a step whose ceiling's `SIGKILL` did not end it,
/// the step is reaped here,
/// and while the kernel has not released it,
/// one line says so,
/// naming the process the kernel is holding.
pub mod wait_after_the_stop_saying_the_kernel_holds_it;

/// A watcher for a wait that blocks inside a read or a wait on a child process,
/// it prints a notice after the grace and at every interval while the wait lasts,
/// and ends the child when it has shown no sign of work for the quiet window.
pub mod watching_a_child_program;

/// The one-shot run of a watched step,
/// a command started with its output read whole through pipes,
/// announced by a watch,
/// and ended by it at the step's ceiling or when it shows no sign of work.
pub mod child_watch_one_shot_run;

/// The watched one-shot run of `child_watch.rs` for a caller that is itself a task of the runtime,
/// the child's start,
/// its output and its end are awaited,
/// so nothing of this wait blocks the worker that runs it.
pub mod child_watch_output_watched_on_the_runtime;

//endregion The files of this folder
