//! The background commit service itself: accepts requests, lands them in batches and answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_plans_of_a_gone_repository.rs`:
//!   the pushes a service owes a repository that no longer exists:
//!   the retry plan of each branch whose Git directory is proven gone ends.
//! - `service_push_programs_held_in_memory.rs`:
//!   the program search list and the transport settings of the command that asked for a push,
//!   held only in the memory of the service that runs it.
//! - `service_queue_received_on_the_runtime.rs`:
//!   the wait of a thread on a queue the runtime owns:
//!   an item,
//!   the end of the wait at its bound,
//!   or the end of the queue.
//! - `service_repository_scratch_sweep.rs`:
//!   the collection of the repository scratch directory a killed command left,
//!   beside the landing loop.
//! - `service_reply.rs`:
//!   the connection of one waiting client,
//!   answered by the landing thread and kept alive by a beat from the reading thread.
//! - `service_scratch_release_removal.rs`:
//!   the removal of a commit's scratch directory once the client that held it is gone,
//!   beside the landing loop.
//! - `service_scratch_trees_of_queued_requests.rs`:
//!   the commit scratch trees the requests this service holds still name,
//!   which a collection is not to remove by age.
//! - `service_address_takeover_claim.rs`:
//!   the right to replace one address's socket file,
//!   held for the three system calls of a takeover and no longer.
//! - `service_server_socket_binding.rs`:
//!   gets the listening socket of the commit service.
//! - `service_shadow_pool_fill.rs`:
//!   the fill of the shadow pool a commit takes its private repository from,
//!   beside the landing loop.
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
//! - `service_warm_request_control_window.rs`:
//!   the answers service warm request control window holds.
//! - `service_own_socket_of_a_retire_that_served_nothing.rs`:
//!   the socket unit of an earlier release a service stops when it was retired before it served anything.
//! - `the_earlier_releases_unit_files_and_their_markers.rs`:
//!   the unit files an earlier release left on a machine:
//!   the folder they stand in,
//!   the names the single service was called by,
//!   the words that mark a file as this wrapper's own,
//!   and the two steps a sweep needs to stop or remove one.
//! - `service_runtime_build_report.rs`:
//!   how the service's own runtime was built,
//!   and the words a task that cannot get a worker ends the service with.
//! - `service_server_connection_handling_what_every_connection_shares.rs`:
//!   the queues,
//!   the board and the drawn shadows one service run hands every connection.
//! - `service_server_connection_handling_the_note_of_a_stuck_landing.rs`:
//!   the note a beat sends about what the landing is stuck in.
//! - `service_server_connection_handling_whose_message_it_is.rs`:
//!   whether a message is this instance's own,
//!   and the words for the ones it is not.
//! - `service_server_connection_handling_the_wait_of_a_commit.rs`:
//!   a queued commit answered with beats,
//!   and a withdrawal answered the same way.
//! - `service_server_connection_handling_one_message.rs`:
//!   what one decoded line of a connection comes to.
//! - `service_server_connection_handling.rs`:
//!   handles one client connection of the commit service.
//! - `service_server_accept_connections_as_tasks.rs`:
//!   the acceptor of connections:
//!   one task that starts a task per connection.
//! - `service_server_land_group_owed_pushes.rs`:
//!   what a batch of landings owes,
//!   and takes before its branch moves.
//! - `service_server_land_group_the_words_a_client_waits_with.rs`:
//!   what the landing waits for,
//!   and the place each request of the batch has.
//! - `service_server_land_group_the_answers_to_a_batch.rs`:
//!   what each request of a landed batch came to,
//!   and the note that names the repository to the next service.
//! - `service_server_land_group.rs`:
//!   lands one group of queued requests as a batch and answers each client.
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
//! - `service_server_work_loop_awaiting.rs`:
//!   the same loop as a task of the runtime,
//!   with the two storage steps only it makes.
//! - `service_server_work_loop.rs`:
//!   the loop of the commit service's after-commit work asked by a thread outside the runtime.
//! - `service_unit_folders_and_the_worktree_of_an_instance.rs`:
//!   the two folders every question about an instance's units is asked of,
//!   which worktree a unit instance belongs to,
//!   and whether that worktree is certainly gone.
//! - `service_own_worktree_gone_and_the_stop_of_its_socket.rs`:
//!   what a service knows about its own worktree,
//!   and the stop of its own socket when that worktree is gone.
//! - `service_server_batch_and_idle_limits.rs`:
//!   the numbers one service run is held to:
//!   the batch cap,
//!   the idle exit,
//!   and how often the run asks whether its own worktree is still there.
//! - `service_server_serve_settings.rs`:
//!   what one service run is configured with.
//! - `service_server_scratch_trees_of_a_group.rs`:
//!   the scratch trees one group's requests name,
//!   and their removal once the landing that read them is over.
//! - `service_server_batch_read.rs`:
//!   one arrived batch of requests read:
//!   its withdrawals answered,
//!   its commits grouped by branch.
//! - `service_server_after_commit_work_start.rs`:
//!   the start of the after-commit work,
//!   and the end of the service when no thread can be had for it.
//! - `service_server_landing_one_group.rs`:
//!   one group of a batch,
//!   landed and answered.
//! - `service_server_own_worktree_question.rs`:
//!   the question the serving loop asks about the worktree whose units are its own,
//!   asked before the loop takes the next batch.
//! - `service_server_pid_note_of_an_instance.rs`:
//!   the note that names the process of a worktree's service,
//!   the birth identity and the boot that prove the number still names it,
//!   and the removal of the note whichever way the service ends.
//! - `service_ended_through_a_pinned_handle.rs`:
//!   the ending of a service through the kernel's own handle for the process its note names,
//!   the boot a note names that proves nothing here,
//!   and the service another command started that is left alone.
//! - `service_stop_clauses_of_a_note_it_could_not_prove.rs`:
//!   the clauses `service stop` prints for a note it could not act on,
//!   and the cause each ending carries.
//! - `service_server.rs`:
//!   the commit service's loop,
//!   and the parts it is made of re-exported so every caller keeps naming them through it.
//! - `service_address_of_a_worktree.rs`:
//!   the address one worktree's service listens at:
//!   a socket file under the runtime directory when that path fits one socket address,
//!   and an abstract name when it does not.
//! - `service_is_gone_after_a_stop.rs`:
//!   whether a service is gone,
//!   read from the note,
//!   the address and the claim beside it,
//!   which is what lets the journal it writes be removed.
//! - `service_files_a_gone_instance_left.rs`:
//!   the removal of the note,
//!   the socket file and the claim file a gone instance's service left.
//! - `the_service_as_a_mode_of_the_program.rs`:
//!   the service as a mode of the one executable:
//!   the words that select it and the start of the service.
//! - `service_server_log_file_of_an_instance.rs`:
//!   the file a service the wrapper started writes its output to.
//! - `service_server_start_spawns_a_detached_process.rs`:
//!   the service's program started as a process of its own,
//!   in a session of its own and with its output in that file.
//! - `service_server_start_what_a_start_needs.rs`:
//!   what starting a worktree's service needs,
//!   and what one call to the start came to.
//! - `service_server_start_through_the_manager.rs`:
//!   the enhancement of the base's start:
//!   a transient scope of this session's own service manager,
//!   when that session has one,
//!   with every way the ask can fail left to the plain start.
//! - `service_server_start_greeting.rs`:
//!   what a service answers on one connection,
//!   and the two bounds of a look at it.
//! - `service_server_earlier_release_units_the_stop.rs`:
//!   the one stop an earlier release's retirement makes:
//!   the manager's own client,
//!   one call of it per socket unit of this worktree,
//!   each child given what is left of one bound.
//! - `service_server_earlier_release_units.rs`:
//!   what this release does at the first service of another release a command meets:
//!   the earlier release's own files go,
//!   and the socket unit that holds this worktree's address is stopped through the manager's own client.
//! - `the_program_link_a_service_unit_runs.rs`:
//!   the one per-user link a commit service unit's `ExecStart=` names,
//!   pointed at the program of the release that is running.
//! - `service_server_start_by_the_wrapper.rs`:
//!   the one command that starts a worktree's service,
//!   the marker the others wait behind,
//!   and the greeting that says the service is there.
//! - `service_warm_request.rs`:
//!   the client's one-way request to a running service to compile a repository's rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_service_program/index.ts: one `export * from './file'` per module below.
//! ```
/// The removal of a commit's scratch directory once the client that held it is gone,
/// beside the landing loop.
pub mod service_scratch_release_removal;

/// The collection of the repository scratch directory a killed command left,
/// beside the landing loop.
pub mod service_repository_scratch_sweep;

/// The commit scratch trees the requests this service holds still name,
/// which a collection is not to remove by age.
pub mod service_scratch_trees_of_queued_requests;

/// The fill of the shadow pool a commit takes its private repository from,
/// beside the landing loop.
pub mod service_shadow_pool_fill;

/// The service's stock of finished shadows drawn ahead of the commits that ask for one.
pub mod service_shadow_draw;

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

/// What one service run is configured with.
pub mod service_server_serve_settings;

/// The scratch trees one group's requests name,
/// and their removal once the landing that read them is over.
pub mod service_server_scratch_trees_of_a_group;

/// One arrived batch of requests read:
/// its withdrawals answered,
/// its commits grouped by branch.
pub mod service_server_batch_read;

/// The start of the after-commit work,
/// and the end of the service when no thread can be had for it.
pub mod service_server_after_commit_work_start;

/// One group of a batch,
/// landed and answered.
pub mod service_server_landing_one_group;

/// The commit service's loop.
pub mod service_server;

/// The note that says which process is a worktree's commit service,
/// and how a reused process number is told apart from it.
pub mod service_server_pid_note_of_an_instance;

/// The ending of a service through the kernel's own handle for the process its note names,
/// which is what keeps a reused process number from being signalled.
pub mod service_ended_through_a_pinned_handle;

/// The clauses `service stop` prints for a note it could not act on,
/// and the cause each ending carries.
pub mod service_stop_clauses_of_a_note_it_could_not_prove;

/// The question the serving loop asks about the worktree whose units are its own.
pub mod service_server_own_worktree_question;

/// The loop of the commit service's after-commit work asked by a thread outside the runtime.
pub mod service_server_work_loop;

/// The storage steps the after-commit loop makes as jobs of the blocking pool:
/// the notes a restart looks at and the plan of the pushes a service owes.
pub mod service_server_work_loop_awaiting_storage_steps;

/// The same loop as a task of the runtime,
/// with the two storage steps only it makes.
pub mod service_server_work_loop_awaiting;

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

/// What each request of a landed batch came to,
/// and the note that names the repository to the next service.
pub mod service_server_land_group_the_answers_to_a_batch;

pub mod service_server_land_group;

/// What one batch's answer says about that batch:
/// the times it shares,
/// its figures,
/// and the log line of each answer.
pub mod service_server_land_group_answer_log;

/// What a batch of landings owes,
/// and takes before its branch moves.
pub mod service_server_land_group_owed_pushes;

/// The file a service the wrapper started writes its output to.
pub mod service_server_log_file_of_an_instance;

/// The service's program started as a process of its own,
/// in a session of its own and with its output in that file.
pub mod service_server_start_spawns_a_detached_process;

/// What starting a worktree's service needs,
/// and what one call to the start came to.
pub mod service_server_start_what_a_start_needs;

/// The enhancement of the base's start:
/// a transient scope of this session's own service manager,
/// when that session has one,
/// with every way the ask can fail left to the plain start.
pub mod service_server_start_through_the_manager;

/// What a service answers on one connection,
/// and the two bounds of a look at it.
pub mod service_server_start_greeting;

/// The one stop an earlier release's retirement makes:
/// the manager's own client,
/// one call of it per socket unit of this worktree,
/// each child given what is left of one bound.
pub mod service_server_earlier_release_units_the_stop;

/// What this release does at the first service of another release a command meets:
/// the earlier release's own files go,
/// and the socket unit that holds this worktree's address is stopped through the manager's own client.
pub mod service_server_earlier_release_units;

/// The one per-user link a commit service unit's `ExecStart=` names,
/// pointed at the program of the release that is running.
pub mod the_program_link_a_service_unit_runs;

/// The one command that starts a worktree's service,
/// the marker the others wait behind,
/// and the greeting that says the service is there.
pub mod service_server_start_by_the_wrapper;

/// Handles one client connection of the commit service.
/// What every connection of one service run shares:
/// the queues,
/// the board and the drawn shadows.
pub mod service_server_connection_handling_what_every_connection_shares;

/// The note a beat sends about what the landing is stuck in.
pub mod service_server_connection_handling_the_note_of_a_stuck_landing;

/// Whether a message is this instance's own,
/// and the words for the ones it is not.
pub mod service_server_connection_handling_whose_message_it_is;

/// A queued commit answered with beats,
/// and a withdrawal answered the same way.
pub mod service_server_connection_handling_the_wait_of_a_commit;

/// What one decoded line of a connection comes to.
pub mod service_server_connection_handling_one_message;

pub mod service_server_connection_handling;

/// How the service's own runtime was built,
/// and the words a task that cannot get a worker ends the service with.
pub mod service_runtime_build_report;

/// The acceptor of connections:
/// one task that starts a task per connection.
pub mod service_server_accept_connections_as_tasks;

/// The right to replace one address's socket file,
/// held for the three system calls of a takeover and no longer.
pub mod service_address_takeover_claim;

/// Gets the listening socket of the commit service.
pub mod service_server_socket_binding;

/// The service as a mode of the one executable:
/// the words that select it and the start of the service.
pub mod the_service_as_a_mode_of_the_program;

/// The program search list and the transport settings of the command that asked for a push,
/// held only in the memory of the service that runs it.
pub mod service_push_programs_held_in_memory;

/// The client's one-way request to a running service to compile a repository's rules.
pub mod service_warm_request;

/// The socket a service stops when it was retired before it served anything.
pub mod service_own_socket_of_a_retire_that_served_nothing;

/// The address one worktree's service listens at:
/// a socket file under the runtime directory when that path fits one socket address,
/// and an abstract name when it does not.
pub mod service_address_of_a_worktree;

/// The two folders every question about an instance's units is asked of,
/// which worktree a unit instance belongs to,
/// and whether that worktree is certainly gone.
pub mod service_unit_folders_and_the_worktree_of_an_instance;

/// What a service knows about its own worktree,
/// and the stop of its own socket when that worktree is gone.
pub mod service_own_worktree_gone_and_the_stop_of_its_socket;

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

pub mod the_earlier_releases_unit_files_and_their_markers;

/// The same re-export for the request's control point.
pub use service_warm_request::the_controls_window as service_warm_request_control_window;
