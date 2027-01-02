//! What:
//!     What became of a command and its machine:
//!     its status,
//!     a lost connection,
//!     and a gone machine with the reason why.
//! Why:
//!     `mvm/cli-rust` and `package/run-commit/core-rust` both need these statuses and sentences,
//!     and neither may use the other.
//!     A crate of its own keeps them shared without putting one program inside the other.
//!     [The README](../README.md) says what stands here and what does not.
//!
//! Folders in this crate,
//! each using only folders listed before it:
//!
//! - `sentences_and_exit_statuses/`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts of a package shared by two programs.
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Declare the folder described in its own top comment.
pub mod sentences_and_exit_statuses;
