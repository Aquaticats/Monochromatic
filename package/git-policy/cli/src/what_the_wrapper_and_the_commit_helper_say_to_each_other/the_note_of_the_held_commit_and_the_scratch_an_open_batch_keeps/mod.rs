//! Keeps the note of a commit a reference lock held off its branch and the words about it,
//! the text of a batch's intent,
//! the private trees and side references a batch's commit is kept on and when a later command may remove them,
//! proves from the file system whether a Git directory is gone,
//! and runs the scan of processes that a look at an earlier service waits for under a ceiling.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `scan_awaited_under_a_ceiling.rs`:
//!   a scan of the processes run on the blocking pool and awaited under a ceiling.
//! - `service_journal_intent_text_and_parse.rs`:
//!   a batch intent and the reading of the text form:
//!   every field a reader needs,
//!   and the record a damaged file is not.
//! - `service_journal_intent_text_and_parse_written_as_text.rs`:
//!   the text form of a batch intent:
//!   the lines one intent is written as,
//!   with each path's bytes beside its plain text.
//! - `held_commit_named_paths.rs`:
//!   the text form and reading of the exact paths each commit of a held record asked to record.
//! - `held_commit_record.rs`:
//!   the reading,
//!   writing and listing of a held commit's record,
//!   whose fields live in `the_fields_of_a_commit_kept_off_its_branch`.
//! - `service_scratch_ref_names_and_values.rs`:
//!   the names of a landing's side references,
//!   how a reference's value is read,
//!   the one write of a side reference,
//!   and the line that says one was left where it is.
//! - `held_commit_words.rs`:
//!   what the wrapper says about a commit that a reference lock keeps off its branch.
//! - `service_scratch_renewal.rs`:
//!   the renewal that keeps a commit's scratch tree from aging out while the command that owns it lives.
//! - `unreachable_git_dir_proven_gone_path_look.rs`:
//!   what one question about a path answered,
//!   the nearest directory above a path that is there,
//!   and whether a directory holds nothing at all.
//! - `unreachable_git_dir_proven_gone.rs`:
//!   what the filesystem proves about a Git directory the service can no longer resolve.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/index.ts: one `export * from './file'` per module below.
//! ```
/// A scan of the processes run on the blocking pool and awaited under a ceiling.
pub mod scan_awaited_under_a_ceiling;

/// The renewal that keeps a commit's scratch tree from aging out while the command that owns it lives.
pub mod service_scratch_renewal;

/// What one question about a path answered,
/// the nearest directory above a path that is there,
/// and whether a directory holds nothing at all.
mod unreachable_git_dir_proven_gone_path_look;

/// What the filesystem proves about a Git directory the service can no longer resolve.
pub mod unreachable_git_dir_proven_gone;

/// The names of a landing's side references,
/// how a reference's value is read,
/// the one write of a side reference,
/// and the line that says one was left where it is.
pub mod service_scratch_ref_names_and_values;

/// The text form and reading of the exact paths each commit of a held record asked to record.
pub mod held_commit_named_paths;

/// The reading,
/// writing and listing of a held commit's record.
pub mod held_commit_record;

/// What the wrapper says about a commit that a reference lock keeps off its branch.
pub mod held_commit_words;

/// A batch intent,
/// and the reading of the text form it is written as.
pub mod service_journal_intent_text_and_parse;

/// The text form of a batch intent:
/// the lines one intent is written as.
pub mod service_journal_intent_text_and_parse_written_as_text;
