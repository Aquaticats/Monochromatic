//! What:
//! Writes lines for the person or for the log of the system.
//! Why:
//! Every other part has something to tell,
//! and all of them do it in the same way.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lines_for_a_person.rs`
//! - `lines_in_the_journal.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './lines_for_a_person';
//! export * from './lines_in_the_journal';
//! ```

/// One line as an answer or beside it.
pub mod lines_for_a_person;

/// One line for the journal of the system.
pub mod lines_in_the_journal;
