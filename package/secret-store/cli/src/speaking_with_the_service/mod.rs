//! What:
//! What the `secret` command and the service say to each other.
//! Why:
//! Both are this same program,
//! so the words are written down once.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `questions_and_answers.rs`
//! - `one_message_at_a_time.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './questions_and_answers';
//! export * from './one_message_at_a_time';
//! ```

/// Everything that can be asked and answered.
pub mod questions_and_answers;

/// Sends and receives one of them.
pub mod one_message_at_a_time;
