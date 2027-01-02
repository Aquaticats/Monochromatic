//! Quotes one word for a POSIX shell.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `posix_quoted_word.rs`:
//!   one word quoted so a POSIX shell reads it back as that word alone.

/// Declare the file that quotes one word.
mod posix_quoted_word;

/// Re-export the quoting rule:
/// the dev-tools lines and the guest scripts both spell shell words with it.
pub(crate) use posix_quoted_word::posix_quoted_word;
