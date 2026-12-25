//! What:
//! The service as systemd runs it.
//! Why:
//! It holds the key,
//! so that no other program has to.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `answers.rs`
//! - `answering_the_command.rs`
//! - `from_start_to_end.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './answers';
//! export * from './answering_the_command';
//! export * from './from_start_to_end';
//! ```

/// Decides what the answer to a question is.
pub mod answers;

/// Takes a question from a connection and sends the answer back.
pub mod answering_the_command;

/// Starts everything,
/// and ends when there has been nothing to do for a while.
pub mod from_start_to_end;
