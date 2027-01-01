//! What the background commit service keeps while it lands:
//! the queue and the answers a waiting command reads with their beats,
//! the finished shadows drawn ahead,
//! the scratch trees it keeps and collects,
//! the numbers and the runtime build it obeys,
//! and the way it shuts down and what a gone instance leaves behind.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_plans_of_a_gone_repository.rs`:
//!   the pushes a service owes a repository that no longer exists:
//!   the retry plan of each branch whose Git directory is proven gone ends.
//! - `service_queue_received_on_the_runtime.rs`:
//!   the wait of a thread on a queue the runtime owns:
//!   an item,
//!   the end of the wait at its bound,
//!   or the end of the queue.
//! - `service_worktree_clone_record_rules.rs`:
//!   which folder names are a slot's claim or receipt,
//!   and whether a receipt's boot and checkout mount can still be asked.
//! - `service_worktree_clone_record_sweep.rs`:
//!   the bounded removal of released claims and retired mount receipts of
//!   settled worktree-clone slots,
//!   beside the landing loop.
//! - `service_repository_scratch_sweep.rs`:
//!   the collection of the repository scratch directory a killed command left,
//!   beside the landing loop.
//! - `service_reply.rs`:
//!   the connection of one waiting client,
//!   answered by the landing thread and kept alive by a beat from the reading thread.
//! - `service_shadow_pool_fill.rs`:
//!   the fill of the shadow pool a commit takes its private repository from,
//!   beside the landing loop.
//! - `service_shadow_draw_one.rs`:
//!   one draw of a finished shadow,
//!   with the trees nothing renewed swept beside it.
//! - `service_shadow_draw_start.rs`:
//!   starts one draw for the worktree a request names when the stock and flag allow it.
//! - `service_shadow_draw.rs`:
//!   the service's stock of finished shadows drawn ahead of the commits that ask for one.
//! - `service_server_land_group_answer_log.rs`:
//!   what one batch's answer says about that batch:
//!   the times it shares,
//!   its figures,
//!   and the log line of each answer.
//! - `service_server_queue_types_and_send.rs`:
//!   the shapes the connection threads and the landing thread pass between them,
//!   and the one-message send.
//! - `last_words_when_a_signal_ends_the_service.rs`:
//!   the line the commit service writes when a signal ends it.
//! - `service_own_socket_of_a_retire_that_served_nothing.rs`:
//!   the socket unit of an earlier release a service stops when it was retired before it served anything.
//! - `service_runtime_build_report.rs`:
//!   how the service's own runtime was built,
//!   and the words a task that cannot get a worker ends the service with.
//! - `service_server_land_group_the_words_a_client_waits_with.rs`:
//!   what the landing waits for,
//!   and the place each request of the batch has.
//! - `service_sweep_of_the_markers_at_the_stop.rs`:
//!   the removal of the markers a service made ahead,
//!   on a thread the stop starts,
//!   asked for within `SWEEP_CEILING` and given up past it.
//! - `service_server_shutdown_after_a_stop.rs`:
//!   the service's own shutdown after a stop:
//!   it tells the waiters,
//!   waits a bounded time for the Gits and the landing in flight,
//!   asks for the removal of the markers it made ahead within a bound of its own,
//!   and ends the process by the signal.
//! - `service_server_work_loop_awaiting_storage_steps.rs`:
//!   the storage steps the after-commit loop makes as jobs of the blocking pool:
//!   the notes a restart looks at and the plan of the pushes a service owes.
//! - `service_server_batch_and_idle_limits.rs`:
//!   the numbers one service run is held to:
//!   the batch cap,
//!   the idle exit,
//!   and how often the run asks whether its own worktree is still there.
//! - `service_server_scratch_trees_of_a_group.rs`:
//!   the scratch trees one group's requests name,
//!   and their removal once the landing that read them is over.
//! - `service_stop_clauses_of_a_note_it_could_not_prove.rs`:
//!   the clauses `service stop` prints for a note it could not act on,
//!   and the cause each ending carries.
//! - `service_is_gone_after_a_stop.rs`:
//!   whether a service is gone,
//!   read from the note,
//!   the address and the claim beside it,
//!   which is what lets the journal it writes be removed.
//! - `service_files_a_gone_instance_left.rs`:
//!   the removal of the note,
//!   the socket file and the claim file a gone instance's service left.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/index.ts: one `export * from './file'` per module below.
//! ```
/// Which folder names are a slot's claim or receipt,
/// and whether a receipt's boot and checkout mount can still be asked.
pub(crate) mod service_worktree_clone_record_rules;
/// The bounded removal of released claims and retired mount receipts of
/// settled worktree-clone slots,
/// beside the landing loop.
pub mod service_worktree_clone_record_sweep;

/// The collection of the repository scratch directory a killed command left,
/// beside the landing loop.
pub mod service_repository_scratch_sweep;

/// The fill of the shadow pool a commit takes its private repository from,
/// beside the landing loop.
pub mod service_shadow_pool_fill;

/// One draw of a finished shadow,
/// with the trees nothing renewed swept beside it.
pub mod service_shadow_draw_one;

/// The service's stock of finished shadows drawn ahead of the commits that ask for one.
pub mod service_shadow_draw;

/// Starts one draw for the worktree a request names when the stock and flag allow it.
pub mod service_shadow_draw_start;

/// The connection of one waiting client,
/// answered by the landing thread and kept alive by a beat from the reading thread.
pub mod service_reply;

/// The line the commit service writes when a signal ends it.
pub mod last_words_when_a_signal_ends_the_service;

/// The removal of the markers a service made ahead,
/// done by a thread the stop starts and asked for within a bound of its own,
/// so a removal that does not answer cannot hold the end of the service.
pub mod service_sweep_of_the_markers_at_the_stop;

/// The service's own shutdown after a stop:
/// it tells the waiters,
/// waits a bounded time for the Gits and the landing in flight,
/// asks for the removal of the markers it made ahead within a bound of its own,
/// and ends the process by the signal.
pub mod service_server_shutdown_after_a_stop;

/// The numbers one service run is held to:
/// the batch cap,
/// the batch whose cost still grows as its size does,
/// the idle exit,
/// and how often the run asks whether its own worktree is still there.
pub mod service_server_batch_and_idle_limits;

/// The scratch trees one group's requests name,
/// and their removal once the landing that read them is over.
pub mod service_server_scratch_trees_of_a_group;

/// The clauses `service stop` prints for a note it could not act on,
/// and the cause each ending carries.
pub mod service_stop_clauses_of_a_note_it_could_not_prove;

/// The storage steps the after-commit loop makes as jobs of the blocking pool:
/// the notes a restart looks at and the plan of the pushes a service owes.
pub mod service_server_work_loop_awaiting_storage_steps;

/// The wait of a thread on a queue the runtime owns:
/// an item,
/// the end of the wait at its bound,
/// or the end of the queue.
pub mod service_queue_received_on_the_runtime;

/// The shapes the connection threads and the landing thread pass between them,
/// and the one-message send.
pub mod service_server_queue_types_and_send;

/// What the landing waits for,
/// and the place each request of the batch has.
pub mod service_server_land_group_the_words_a_client_waits_with;

/// What one batch's answer says about that batch:
/// the times it shares,
/// its figures,
/// and the log line of each answer.
pub mod service_server_land_group_answer_log;

/// How the service's own runtime was built,
/// and the words a task that cannot get a worker ends the service with.
pub mod service_runtime_build_report;

/// The socket a service stops when it was retired before it served anything.
pub mod service_own_socket_of_a_retire_that_served_nothing;

/// The pushes a service owes a repository that no longer exists:
/// the retry plan of each branch whose Git directory is proven gone ends.
pub mod service_plans_of_a_gone_repository;

/// Whether a service is gone,
/// read from the note,
/// the address and the claim beside it,
/// which is what lets the journal it writes be removed.
pub mod service_is_gone_after_a_stop;

/// The removal of the note,
/// the socket file and the claim file a gone instance's service left.
pub mod service_files_a_gone_instance_left;
