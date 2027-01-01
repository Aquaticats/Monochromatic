//! What:
//!  Quotes a word so bash,
//!  zsh,
//!  ksh and fish read it as the same bytes,
//!  and says what to type in pwsh where they differ.
//! Why:
//!  A path or a kernel argument can hold spaces,
//!  quotes,
//!  `;`,
//!  `$(...)` or bytes that are not UTF-8,
//!  and a printed command must reach the program as the one word its person pasted.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `what_pwsh_reads_differently_and_the_note_about_it.rs`:
//!   what pwsh reads differently from the four shells in a word,
//!   the fallback spellings the process remembers,
//!   and the sentence a printed command gets when it is not for pwsh.
//! - `shell_quotes.rs`:
//!   the one spelling of a path or a word inside a command a person reads.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What pwsh reads differently in a printed command,
/// and the sentence about it.
pub mod what_pwsh_reads_differently_and_the_note_about_it;

/// Quoting of bytes printed inside a shell command for a person to run.
pub mod shell_quotes;
