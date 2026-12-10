//! Asks Git the object questions a landing and its client cannot answer from the pack and ref files the wrapper reads:
//! a commit's own bytes,
//! whether the objects a request names are gone,
//! and whether the trees a commit embeds are complete.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_object_questions_left_to_git.rs`:
//!   the object questions a declined in-process reader leaves to Git:
//!   a commit's own bytes and whether the objects a request names are gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // asking_git_what_the_object_reader_would_not_answer/index.ts: one `export * from './file'` per module below.
//! ```
/// The object questions a declined in-process reader leaves to Git:
/// a commit's own bytes and whether the objects a request names are gone.
pub mod service_object_questions_left_to_git;
