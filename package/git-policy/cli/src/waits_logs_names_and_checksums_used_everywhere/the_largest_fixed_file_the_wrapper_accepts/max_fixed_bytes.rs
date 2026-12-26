//! What:
//!  The largest fixed file one lint fix may return to the wrapper.
//! Why:
//!  A fix run that answers with a larger source is refused,
//!  and the same bound is the safe read size for a plain file this program reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const MAX_FIXED_BYTES = 64 << 20;
//! ```

/// The most bytes of fixed source the policy accepts from one run:
///  the bound the former child process had on its standard output,
///  which allows a large file whose every link grows into an object URL.
pub const MAX_FIXED_BYTES: usize = 64 << 20;
