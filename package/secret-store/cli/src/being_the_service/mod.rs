//! What:
//! The service as systemd runs it.
//! Why:
//! It holds the key,
//! so that no other program has to.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `who_asks.rs`
//! - `answers_for_apps.rs`
//! - `answers.rs`
//! - `answering_the_command.rs`
//! - `taking_connections_at_each_door.rs`
//! - `from_start_to_end.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './who_asks';
//! export * from './answers_for_apps';
//! export * from './answers';
//! export * from './answering_the_command';
//! export * from './taking_connections_at_each_door';
//! export * from './from_start_to_end';
//! ```

/// Who asks,
/// as Linux says it.
pub mod who_asks;

/// A service with rules and secrets,
/// which the tests of this folder share.
#[cfg(test)]
pub mod a_service_for_tests;

/// Decides whether an app gets a secret for its app password.
pub mod answers_for_apps;

/// Decides what the answer to a question is.
pub mod answers;

/// Takes a question from a connection and sends the answer back.
pub mod answering_the_command;

/// Takes connections at each door and answers a full service.
pub mod taking_connections_at_each_door;

/// Starts everything,
/// and ends when there has been nothing to do for a while.
pub mod from_start_to_end;
