//! Reads one attributes file the way Git does:
//! an absolute path Git configured or the `.gitattributes` of a held directory,
//! each byte charged to the caller's bound,
//! the name looked at before and after the read,
//! and the lines parsed into attribute rules.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_clean_content_attribute_reading.rs`:
//!   the reading of one attributes file,
//!   at an absolute path or below the root.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_and_parsing_one_attributes_file/index.ts: one `export * from './file'` per module below.
//! ```
/// The reading of one attributes file,
/// at an absolute path or below the root.
pub mod worktree_clean_content_attribute_reading;
