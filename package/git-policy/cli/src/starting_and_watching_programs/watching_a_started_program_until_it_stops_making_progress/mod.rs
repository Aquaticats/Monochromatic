//! Watches a child and ends it when it shows no sign of work.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `member_signalled_through_its_pidfd.rs`:
//!   signalling one member of a tree through a descriptor opened while the number still named it,
//!   and what each signal came to.
//! - `longest_quiet_gaps.rs`:
//!   the longest quiet gap of every Git step and tool this process ran,
//!   kept until a timing record takes it.
//! - `stop_waits_while_a_member_cannot_be_interrupted.rs`:
//!   when a stop that asked its tree to end may force the end:
//!   at the end of its grace,
//!   and not before the ceiling while a member is in uninterruptible sleep.
//! - `stop_of_the_service_noticed_by_its_children.rs`:
//!   how a stop of the commit service reaches the Git processes it waits for:
//!   the handler records it,
//!   the shutdown tells the waiters,
//!   and each waiter ends the child it owns.
//! - `stop_word.rs`:
//!   a stop's signal and the process the kernel named as its sender,
//!   kept as one word so a delivery or a kill cannot pair one stop's signal with another's sender.
//! - `stuck_children_reaped_when_the_kernel_lets_go.rs`:
//!   the children this command stopped waiting for,
//!   gathered by a thread of their own,
//!   and kept when the system refuses that thread,
//!   whether the starter still holds a `Child` the standard library made or only the number a raw fork left.
//! - `is_a_thread_at_work.rs`:
//!   whether a thread of this process is at work,
//!   and the clock that says when it has been quiet for a window.
//! - `wait_after_the_stop_saying_the_kernel_holds_it.rs`:
//!   the wait for a step a ceiling stopped and the kernel has not released:
//!   the reap of that step,
//!   and the line that says it for as long as the wait lasts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // watching_a_started_program_until_it_stops_making_progress/index.ts: one `export * from './file'` per module below.
//! ```
/// The longest quiet gap of every Git step and tool this process ran,
/// kept until a timing record takes it.
pub mod longest_quiet_gaps;

/// Whether a thread of this process is at work,
/// and the clock that says when it has been quiet for a window.
pub mod is_a_thread_at_work;

/// A stop's signal and the process the kernel named as its sender,
/// kept as one word so a delivery or a kill cannot pair one stop's signal with another's sender.
pub mod stop_word;

/// Signalling one member of a tree through a descriptor opened while the number still named it,
/// and what each signal came to.
pub mod member_signalled_through_its_pidfd;

/// The children this command stopped waiting for,
/// gathered by a thread of their own,
/// and kept when the system refuses that thread,
/// whether the starter still holds a `Child` the standard library made
/// or only the number a raw fork left.
pub mod stuck_children_reaped_when_the_kernel_lets_go;

/// When a stop that asked its tree to end may force the end:
/// at the end of its grace,
/// and not before the ceiling while a member is in uninterruptible sleep.
pub mod stop_waits_while_a_member_cannot_be_interrupted;

/// How a stop of the commit service reaches the Git processes it waits for:
/// the handler records it,
/// the shutdown tells the waiters,
/// and each waiter ends the child it owns.
pub mod stop_of_the_service_noticed_by_its_children;

/// The wait for a step a ceiling stopped and the kernel has not released:
/// the reap of that step,
/// and the line that says it for as long as the wait lasts.
pub mod wait_after_the_stop_saying_the_kernel_holds_it;
