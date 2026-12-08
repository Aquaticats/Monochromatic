//! Formats that must equal JavaScript's output.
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
//! - `hexadecimal_of_bytes.rs`:
//!   bytes as lowercase hexadecimal digits,
//!   the one encoder every record,
//!   claim name and audit line spells bytes with.
//! - `utc_time_stamps_like_javascript.rs`:
//!   UTC timestamps in the exact form of JavaScript's `toISOString`.
//! - `compact_json_records.rs`:
//!   compact JSON records read and written with the incumbent's `JSON` semantics.
//! - `text_operations_like_javascript.rs`:
//!   text operations with the exact semantics of JavaScript's built-ins.
//! - `jsonc_member_text.rs`:
//!   one text value inside one object of a JSONC document.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // text_time_and_records_written_like_javascript/index.ts: one `export * from './file'` per module below.
//! ```
/// The questions a scan of text asks of one byte,
///  each answered once for the whole crate,
///  and the control that holds the copies of those answers out.
pub mod the_bytes_that_separate_lines_paths_and_words;

/// Compact JSON records read and written with the incumbent's `JSON` semantics.
pub mod compact_json_records;

/// One text value inside one object of a JSONC document.
pub mod jsonc_member_text;

/// Bytes as lowercase hexadecimal digits,
/// the one encoder every record,
/// claim name and audit line spells bytes with.
pub mod hexadecimal_of_bytes;

/// Text operations with the exact semantics of JavaScript's built-ins.
pub mod text_operations_like_javascript;

/// UTC timestamps in the exact form of JavaScript's `toISOString`.
pub mod utc_time_stamps_like_javascript;
