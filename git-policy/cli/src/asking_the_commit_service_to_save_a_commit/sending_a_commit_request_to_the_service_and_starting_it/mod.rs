//! Asks the background commit service to save a commit and starts it when nothing answers,
//! sends the request,
//! waits within a bound and says what the answer came to,
//! and holds the route to the service,
//! the words a failure gives a person and the record of a finished shadow tree.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `landed_summary.rs`:
//!   the one summary line a landed commit prints,
//!   with the abbreviated name Git would print.
//! - `service_client.rs`:
//!   the wrapper's side of a commit through the commit service.
//! - `service_client_interrupted.rs`:
//!   the signals a waiting commit answers by withdrawing its request,
//!   and the flag they set for the wait.
//! - `service_client_settings_and_watches.rs`:
//!   the settings of one client run and the watch on the service manager's answer.
//! - `service_server_start_by_the_wrapper_the_marker.rs`:
//!   the right of one command to start a worktree's service,
//!   published whole and once,
//!   and the takeover of a marker whose owner is gone.
//! - `service_server_start_by_the_wrapper.rs`:
//!   the one command that starts a worktree's service,
//!   the marker the others wait behind,
//!   and the greeting that says the service is there.
//! - `service_client_what_a_silent_service_is_doing.rs`:
//!   what the process of a service that sends nothing is doing,
//!   which tells one that is slow from one that cannot answer.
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
//! - `service_client_what_became_of_a_wake.rs`:
//!   what a wake came to:
//!   whether the commit service read the one line that told it work waits for it.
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
//! - `service_client_wait_for_the_answer_state_and_end.rs`:
//!   what one written request's wait remembers between two messages,
//!   and what the wait came to.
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
//! - `service_route_what_the_status_answers.rs`:
//!   what the status of a worktree's service answers,
//!   and the words it answers with.
//! - `held_push_release_wakes_the_service.rs`:
//!   the wake a command gives the service when it releases a held push by itself.
//! - `service_handoff.rs`:
//!   the wrapper's side of after-commit work:
//!   records and the wake.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sending_a_commit_request_to_the_service_and_starting_it/index.ts: one `export * from './file'` per module below.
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

/// The right of one command to start a worktree's service,
/// published whole and once,
/// and the takeover of a marker whose owner is gone.
pub mod service_server_start_by_the_wrapper_the_marker;

/// The one command that starts a worktree's service,
/// the marker the others wait behind,
/// and the greeting that says the service is there.
pub mod service_server_start_by_the_wrapper;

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

/// What one written request's wait remembers between two messages,
/// and what the wait came to.
pub(crate) mod service_client_wait_for_the_answer_state_and_end;

/// The wait for the answer to a request that was written,
/// with what it remembers between two messages.
pub mod service_client_wait_for_the_answer;

/// The sends,
/// the one identity each carries,
/// and the tries a service that went silent or closed its connection is given.
pub mod service_client_send_and_wait;

/// The wrapper's side of a commit through the commit service.
pub mod service_client;

/// What a wake came to:
/// whether the commit service read the one line that told it work waits for it.
pub(crate) mod service_client_what_became_of_a_wake;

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

/// The settings of one client run and the watch on the service manager's answer.
pub mod service_client_settings_and_watches;

/// What the process of a service that sends nothing is doing,
/// which tells one that is slow from one that cannot answer.
pub(crate) mod service_client_what_a_silent_service_is_doing;

/// The wait for a service that speaks this release:
/// the start it asks the manager for,
/// what it says,
/// and how it ends.
pub mod service_client_reach_service_the_waits_own_steps;

/// Reaching the commit service,
/// starting it when nothing answers.
pub mod service_client_reach_service;
