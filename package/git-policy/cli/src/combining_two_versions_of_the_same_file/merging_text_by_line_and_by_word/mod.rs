//! Merges text three ways by line and,
//! where both sides changed a line,
//! word by word.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `word_merge_tokens.rs`:
//!   the lines and the words a text is cut into,
//!   and the diff algorithm that reads two lists of them.
//! - `word_merge_invented_text.rs`:
//!   the text a word merge of one region may not write,
//!   which keeps that region in conflict.
//! - `word_merge_deleted_lines.rs`:
//!   the lines both sides kept in a region they only deleted lines from,
//!   and the checks that keep a line,
//!   or an order,
//!   that one side's deletions removed out of a merged region.
//! - `word_merge.rs`:
//!   the three-way merge by line and by word that resolves a conflict Git's line merge reports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // merging_text_by_line_and_by_word/index.ts: one `export * from './file'` per module below.
//! ```
/// The lines and the words a text is cut into,
/// and the diff algorithm that reads two lists of them.
pub mod word_merge_tokens;

/// The three-way merge by line and by word that resolves a conflict Git's line merge reports.
pub mod word_merge;

/// The text a word merge of one region may not write,
/// which keeps that region in conflict.
pub mod word_merge_invented_text;

/// The lines both sides kept in a region they only deleted lines from,
/// and the check that keeps a line one side deleted out of a merged region.
pub mod word_merge_deleted_lines;
