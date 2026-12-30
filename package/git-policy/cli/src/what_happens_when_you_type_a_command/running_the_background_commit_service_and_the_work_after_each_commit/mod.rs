//! The background commit service at work:
//! how it starts as a mode of the one program,
//! the loop that accepts the connections a command makes,
//! reads the batch it was given and lands each group,
//! and the loop that does the work a landed commit leaves behind.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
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
//! - `service_server_land_group_the_answers_to_a_batch.rs`:
//!   what each request of a landed batch came to,
//!   and the note that names the repository to the next service.
//! - `service_server_land_group.rs`:
//!   lands one group of queued requests as a batch and answers each client.
//! - `service_server_work_loop_awaiting.rs`:
//!   the same loop as a task of the runtime,
//!   with the two storage steps only it makes.
//! - `service_server_work_loop.rs`:
//!   the loop of the commit service's after-commit work asked by a thread outside the runtime.
//! - `service_own_worktree_gone_and_the_stop_of_its_socket.rs`:
//!   what a service knows about its own worktree,
//!   and the stop of its own socket when that worktree is gone.
//! - `service_open_file_limit.rs`:
//!   raising the service's soft open-file limit to its hard one and keeping its children's old limit.
//! - `service_server_serve_settings.rs`:
//!   what one service run is configured with.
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
//! - `held_commit_lock_watch.rs`:
//!   the inotify watch on the locks and branch of the held commits,
//!   and the wait that ends on a request,
//!   a change,
//!   or a bound.
//! - `held_commit_service_watch_and_push.rs`:
//!   the fingerprint of a held commit's branch and locks,
//!   the watch directories of its locks and branch,
//!   the pauses between looks,
//!   and the push each landed commit owes.
//! - `held_commit_service_settling.rs`:
//!   when the service settles its held commits,
//!   which records it tries again,
//!   and the push each landed commit owes.
//! - `held_commit_service_settling_pause_and_start.rs`:
//!   the service's start state and its growing pause between looks.
//! - `held_commit_service_tasks.rs`:
//!   the serving loop's held commit state,
//!   what it looks at,
//!   and how long it waits between looks.
//! - `service_server_leaving_with_one_line.rs`:
//!   the one line that says why the serving loop ends,
//!   and none of the exits waits for a landing's sync.
//! - `service_server.rs`:
//!   the commit service's loop,
//!   and the parts it is made of re-exported so every caller keeps naming them through it.
//! - `runtime_folder_of_a_service_address.rs`:
//!   the runtime folder a service belongs to,
//!   read from the address it listens at.
//! - `service_main.rs`:
//!   the service as a mode of the one executable:
//!   the words that select it and the start of the service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_the_background_commit_service_and_the_work_after_each_commit/index.ts: one `export * from './file'` per module below.
//! ```
/// The fingerprint,
/// watch directories and owed push of a held commit.
pub mod held_commit_service_watch_and_push;

/// The service's settling of the held commits of its worktree.
pub mod held_commit_service_settling;

/// The service's start state and its growing pause between looks.
pub mod held_commit_service_settling_pause_and_start;

/// The serving loop's held commit state and its wait.
pub mod held_commit_service_tasks;

/// The watch on the locks and branch of the held commits of a worktree.
pub mod held_commit_lock_watch;

/// Raising the service open-file limit and keeping its children's old one.
pub mod service_open_file_limit;

/// What one service run is configured with.
pub mod service_server_serve_settings;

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

/// The one line that says why the serving loop ends.
pub mod service_server_leaving_with_one_line;

/// The commit service's loop.
pub mod service_server;

/// The question the serving loop asks about the worktree whose units are its own.
pub mod service_server_own_worktree_question;

/// The loop of the commit service's after-commit work asked by a thread outside the runtime.
pub mod service_server_work_loop;

/// The same loop as a task of the runtime,
/// with the two storage steps only it makes.
pub mod service_server_work_loop_awaiting;

/// What each request of a landed batch came to,
/// and the note that names the repository to the next service.
pub mod service_server_land_group_the_answers_to_a_batch;

pub mod service_server_land_group;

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

/// The acceptor of connections:
/// one task that starts a task per connection.
pub mod service_server_accept_connections_as_tasks;

/// The runtime folder a service belongs to,
/// read from the address it listens at.
mod runtime_folder_of_a_service_address;

/// The service as a mode of the one executable:
/// the words that select it and the start of the service.
pub mod service_main;

/// What a service knows about its own worktree,
/// and the stop of its own socket when that worktree is gone.
pub mod service_own_worktree_gone_and_the_stop_of_its_socket;
