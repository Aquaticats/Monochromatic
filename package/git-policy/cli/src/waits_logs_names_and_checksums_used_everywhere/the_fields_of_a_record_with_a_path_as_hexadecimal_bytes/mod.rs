//! Writes a path,
//! or other bytes,
//! into a field of a record as hexadecimal,
//! and reads one back,
//! so the record stays one line and a path that is not text survives it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `path_bytes_in_records.rs`:
//!   a path kept as text in a record,
//!   with its bytes in hexadecimal beside the plain text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_fields_of_a_record_with_a_path_as_hexadecimal_bytes/index.ts: one `export * from './file'` per module below.
//! ```
/// A path kept as text in a record,
/// with its bytes in hexadecimal beside the plain text.
pub mod path_bytes_in_records;
