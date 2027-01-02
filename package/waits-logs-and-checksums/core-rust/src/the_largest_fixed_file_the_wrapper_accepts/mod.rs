//! What:
//!  The largest fixed file one lint fix may return to the wrapper.
//! Why:
//!  A fix run that answers with a larger source is refused,
//!  and the same bound is the safe read size for a plain file this program reads.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `max_fixed_bytes.rs`:
//!   the largest fixed file one lint fix may return to the wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_largest_fixed_file_the_wrapper_accepts/index.ts: one `export * from './file'` per module below.
//! ```
/// The largest fixed file one lint fix may return to the wrapper.
pub mod max_fixed_bytes;
