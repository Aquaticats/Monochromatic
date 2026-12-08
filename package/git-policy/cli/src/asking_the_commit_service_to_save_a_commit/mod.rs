//! Asks the background commit service to save a commit, starting the service first when nothing answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `landed_summary.rs`:
//!   the one summary line a landed commit prints,
//!   with the abbreviated name Git would print.
//! - `service_client.rs`:
//!   the wrapper's side of a commit through the commit service.
//! - `service_client_connect_within_a_bound.rs`:
//!   the connect itself,
//!   waited for with a bound because a socket whose queue of unaccepted connections is full takes no connection until
//!   something accepts.
//! - `service_client_interrupted.rs`:
//!   the signals a waiting commit answers by withdrawing its request,
//!   and the flag they set for the wait.
//! - `service_client_listen_and_ask_to_retire_write_within.rs`:
//!   what became of writing one line into a connection,
//!   and the write itself.
//! - `service_client_listen_and_ask_to_retire.rs`:
//!   connecting to the service,
//!   reading one line from it,
//!   writing a request within a bound,
//!   and asking an older service to retire.
//! - `service_client_settings_and_watches.rs`:
//!   the settings of one client run and the watch on the service manager's answer.
//! - `service_client_reach_service_the_waits_own_steps.rs`:
//!   the wait for a service that speaks this release:
//!   the start it asks the manager for,
//!   what it says,
//!   and how it ends.
//! - `service_client_reach_service.rs`:
//!   reaching the commit service,
//!   starting it when nothing answers.
//! - `service_client_scratch_renewal.rs`:
//!   the renewal of the command's scratch directory while a commit waits.
//! - `service_client_shadow_hand_out.rs`:
//!   the question a commit asks its service for the finished shadow drawn ahead of it.
//! - `service_client_the_failure_a_person_reads.rs`:
//!   the plain failure a person reads for each code the service answers with.
//! - `service_client_waiting_words.rs`:
//!   the words a waiting command is told about its own wait.
//! - `service_client_wake.rs`:
//!   the client's one-way message that work items were written for a repository.
//! - `service_client_what_a_request_came_to.rs`:
//!   what a commit request came to:
//!   landed,
//!   kept,
//!   prepared again,
//!   or not made.
//! - `service_client_why_withdrawn.rs`:
//!   why a request a commit sent is given up,
//!   and the failure that says what became of the commit.
//! - `service_client_withdraw_a_request.rs`:
//!   asks the service to drop a request this command sent,
//!   and turns its answer into the command's end.
//! - `service_client_wait_for_the_answer.rs`:
//!   the wait for the answer to a request that was written,
//!   with what it remembers between two messages.
//! - `service_client_send_and_wait.rs`:
//!   the sends,
//!   the one identity each carries,
//!   and the tries a service that went silent or closed its connection is given.
//! - `service_messages_of_a_record_that_could_not_be_written.rs`:
//!   the words for a commit whose record the service could not write,
//!   which name the folder and the operating system's own answer there.
//! - `service_messages.rs`:
//!   what the user is told when the commit service cannot land a commit.
//! - `service_pruned_tree_closures.rs`:
//!   whether a tree,
//!   a tree below it or a blob in any of them is gone from the object store,
//!   for every root of a batch,
//!   and what that walk cost.
//! - `service_pruned.rs`:
//!   how a commit headed for the service notices that its prepared content was removed before it landed.
//! - `service_route.rs`:
//!   which way a commit goes:
//!   through the service,
//!   set up first,
//!   or the earlier path.
//! - `held_push_release_wakes_the_service.rs`:
//!   the wake a command gives the service when it releases a held push by itself.
//! - `service_handoff.rs`:
//!   the wrapper's side of after-commit work:
//!   records and the wake.
//! - `service_route_what_the_status_answers.rs`:
//!   what the status of a worktree's service answers,
//!   and the words it answers with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // asking_the_commit_service_to_save_a_commit/index.ts: one `export * from './file'` per module below.
//! ```
/// The words for a commit whose record the service could not write,
/// which name the folder and the operating system's own answer there.
pub mod service_messages_of_a_record_that_could_not_be_written;

/// What the user is told when the commit service cannot land a commit.
pub mod service_messages;

/// The one summary line a landed commit prints,
/// with the abbreviated name Git would print.
pub mod landed_summary;

/// Which way a commit goes:
/// through the service,
/// set up first,
/// or the earlier path.
/// What the status of a worktree's service answers,
/// and the words it answers with.
pub mod service_route_what_the_status_answers;

pub mod service_route;

/// The wrapper's side of after-commit work:
/// records and the wake.
pub mod service_handoff;

/// The wake a command gives the service when it releases a held push by itself.
pub mod held_push_release_wakes_the_service;

/// Whether a tree,
/// a tree below it or a blob in any of them is gone from the object store,
/// for every root of a batch,
/// and what that walk cost.
pub mod service_pruned_tree_closures;

/// How a commit headed for the service notices that its prepared content was removed before it landed.
pub mod service_pruned;

/// The question a commit asks its service for the finished shadow drawn ahead of it.
pub mod service_client_shadow_hand_out;

/// What a commit request came to:
/// landed,
/// kept,
/// prepared again,
/// or not made.
pub mod service_client_what_a_request_came_to;

/// The plain failure a person reads for each code the service answers with.
pub mod service_client_the_failure_a_person_reads;

/// Asks the service to drop a request this command sent,
/// and turns its answer into the command's end.
pub mod service_client_withdraw_a_request;

/// The renewal of the command's scratch directory while a commit waits.
pub mod service_client_scratch_renewal;

/// The wait for the answer to a request that was written,
/// with what it remembers between two messages.
pub mod service_client_wait_for_the_answer;

/// The sends,
/// the one identity each carries,
/// and the tries a service that went silent or closed its connection is given.
pub mod service_client_send_and_wait;

/// The wrapper's side of a commit through the commit service.
pub mod service_client;

/// The client's one-way message that work items were written for a repository.
pub mod service_client_wake;

/// The words a waiting command is told about its own wait.
pub mod service_client_waiting_words;

/// The signals a waiting commit answers by withdrawing its request,
/// and the flag they set for the wait.
pub mod service_client_interrupted;

/// Why a request a commit sent is given up,
/// and the failure that says what became of the commit.
pub mod service_client_why_withdrawn;

/// What became of writing one line into a connection of the service,
/// and the write itself.
pub(crate) mod service_client_listen_and_ask_to_retire_write_within;

/// Connecting to the service,
/// reading one line from it,
/// writing a request within a bound,
/// and asking an older service to retire.
pub mod service_client_listen_and_ask_to_retire;

/// The connect itself,
/// waited for with a bound because a socket whose queue of unaccepted connections is full takes no connection
/// until something accepts.
pub mod service_client_connect_within_a_bound;

/// The settings of one client run and the watch on the service manager's answer.
pub mod service_client_settings_and_watches;

/// The wait for a service that speaks this release:
/// the start it asks the manager for,
/// what it says,
/// and how it ends.
pub mod service_client_reach_service_the_waits_own_steps;

/// Reaching the commit service,
/// starting it when nothing answers.
pub mod service_client_reach_service;
