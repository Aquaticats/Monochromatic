//! Asks the background commit service to save a commit and starts it when nothing answers, sends the request, waits within a bound and says what the answer came to, and holds the route to the service, the words a failure gives a person and the record of a finished shadow tree.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `landed_summary.rs`:
//!   the one summary line a landed commit prints,
//!   with the abbreviated name Git would print.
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
//! - `service_route_what_the_status_answers.rs`:
//!   what the status of a worktree's service answers,
//!   and the words it answers with.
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
