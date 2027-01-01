//! Runs the real Git a push needs,
//! and the read-only questions it asks first,
//! and ends any of those runs that stops showing work,
//! keeping the output it printed,
//! saying which server it held,
//! measuring the least traffic that counts as progress,
//! and sweeping the lock files a stopped push leaves behind.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `bounded_query_input.rs`:
//!   the thread that gives a second-pass command its request,
//!   and the bounds it runs under.
//! - `push_deadline_advice.rs`:
//!   the words that say how to change the push deadline,
//!   for the terminal and for the resident commit service.
//! - `one_push_attempt_and_its_failure.rs`:
//!   what one push this invocation ran left behind:
//!   the attempt it ended as,
//!   and the failure that stopped a push or one of its Git queries.
//! - `push_minimum_rate.rs`:
//!   the least traffic a push's connection must carry in one window and still count as progress,
//!   the variable that sets it and its measured default.
//! - `stop_of_a_push_and_sweep_of_its_locks.rs`:
//!   the stop of a running push and the sweep of the lock files it and what it started leave.
//! - `push_wait_until_done.rs`:
//!   the wait of a bounded run:
//!   it ends when the run does,
//!   or stops when the run shows no work,
//!   floods its output or the service is stopped,
//!   with the cap it is judged by and the words a wait adds.
//! - `bounded_query_run_of_one_command.rs`:
//!   one read-only Git command run to its end,
//!   or until it has shown no sign of work for its window,
//!   with the answer it printed and how it ended.
//! - `bounded_query.rs`:
//!   read-only Git queries of the auto-push,
//!   each with a deadline and separate output streams.
//! - `push_server_naming.rs`:
//!   the server a push waits for,
//!   named from the command's own destination.
//! - `bounded_push_output.rs`:
//!   the output a push keeps:
//!   the text read back through whole lines,
//!   and the line that says only the head of it is kept.
//! - `bounded_push.rs`:
//!   the auto-push's real `git push` with a deadline and its low-speed abort.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_a_push_and_stopping_it_when_it_stalls/index.ts: one `export * from './file'` per module below.
//! ```
/// The server a push waits for,
/// named from the command's own destination.
pub mod push_server_naming;

/// One read-only Git command run to its end,
/// or until it has shown no sign of work for its window,
/// with the answer it printed and how it ended.
pub mod bounded_query_run_of_one_command;

/// Read-only Git queries of the auto-push,
/// each with a deadline and separate output streams.
pub mod bounded_query;

/// The thread that gives a second-pass command its request,
/// and the bounds it runs under.
pub mod bounded_query_input;

/// The output a push keeps:
/// the text read back through whole lines,
/// and the line that says only the head of it is kept.
pub mod bounded_push_output;

/// The auto-push's real `git push` with a deadline and its low-speed abort.
pub mod bounded_push;

/// The wait of a bounded run:
/// it ends when the run does,
/// or stops when the run shows no work,
/// floods its output or the service is stopped,
/// with the cap it is judged by and the words a wait adds.
pub mod push_wait_until_done;

/// The stop of a running push and the sweep of the lock files it and what it started leave.
pub mod stop_of_a_push_and_sweep_of_its_locks;

/// The least traffic a push's connection must carry in one window and still count as progress,
/// the variable that sets it and its measured default.
pub mod push_minimum_rate;

/// What one push this invocation ran left behind:
/// the attempt it ended as,
/// and the failure that stopped a push or one of its Git queries.
pub mod one_push_attempt_and_its_failure;

/// The words that say how to change the push deadline,
/// for the terminal and for the resident commit service.
pub mod push_deadline_advice;
