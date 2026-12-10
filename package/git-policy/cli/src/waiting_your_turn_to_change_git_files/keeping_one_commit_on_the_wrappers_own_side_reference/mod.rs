//! Keeps a commit on a reference of the wrapper's own,
//! the one a commit that did not land is kept on and the one a batch is kept on,
//! writes that reference once more only when the wait for the write ended without an answer,
//! and says what became of one Git step of the write.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_answer_of_one_git_step_of_a_side_reference.rs`:
//!   what became of one Git step of a landing's own side reference,
//!   and the sentence a step that a stop or a ceiling ended keeps for the landing that answers.
//! - `the_write_of_a_side_reference.rs`:
//!   the write itself:
//!   made once more only when the wait for it ended without an answer,
//!   never replacing a reference another command wrote,
//!   answered by the reference's own value,
//!   and the words a person reads when Git refused it.
//! - `the_side_references_a_commit_is_kept_on.rs`:
//!   the write named for each reference of the wrapper's own:
//!   the one a commit that did not land is kept on,
//!   the shared one of a batch,
//!   and a named side reference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_one_commit_on_the_wrappers_own_side_reference/index.ts: one `export * from './file'` per module below.
//! ```
/// What became of one Git step of a landing's own side reference,
/// and the sentence a step that a stop or a ceiling ended keeps.
pub mod the_answer_of_one_git_step_of_a_side_reference;

/// The write of one of a landing's own side references,
/// and the words a person reads when Git refused it.
pub mod the_write_of_a_side_reference;

/// The write named for each reference of the wrapper's own.
pub mod the_side_references_a_commit_is_kept_on;
