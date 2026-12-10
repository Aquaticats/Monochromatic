//! Answers,
//! once for the whole crate,
//! the questions a scan of Git's output asks of a single byte:
//! whether it ends a record of a -z listing,
//! ends a line,
//! separates two words,
//! separates two segments of a path,
//! or is one of the four bytes Git's own word splitting calls whitespace,
//! with the controls that prove each answer.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_bytes_that_separate_lines_paths_and_words.rs`:
//!   the questions a scan of text asks of one byte,
//!   each answered once for the whole crate:
//!   the NUL that ends a record of a `-z` listing,
//!   the line feed that ends a line,
//!   the space that separates two words,
//!   the slash that separates two parts of a path,
//!   and the four bytes Git's own word splitting calls whitespace.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // answering_the_byte_questions_a_scan_of_git_output_asks/index.ts: one `export * from './file'` per module below.
//! ```
/// The questions a scan of text asks of one byte,
///  each answered once for the whole crate,
///  and the control that holds the copies of those answers out.
pub mod the_bytes_that_separate_lines_paths_and_words;
