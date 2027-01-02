//! What:
//!     Brings the files a `run-commit` command names with `--pull` back from its machine:
//!     naming each host file,
//!     refusing a folder target before the run,
//!     writing each file whole or not at all,
//!     and saying in one line each file that stayed behind.
//! Why:
//!     The machine is destroyed after this runs,
//!     so a file that arrived half written cannot be asked for again.
//!     No provider owns this piece,
//!     so it stands in the library alone.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `files_a_command_left.rs`:
//!   Brings back the files a `run-commit` command names with `--pull`:
//!   naming each host file,
//!   refusing a folder target before the run,
//!   writing each file whole or not at all,
//!   and saying in one line each file that stayed behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bringing-back-what-a-command-left/index.ts: one export per file in this folder.
//! ```

/// Brings back the files a `run-commit` command names with `--pull`:
/// naming each host file,
/// refusing a folder target before the run,
/// writing each file whole or not at all,
/// and saying in one line each file that stayed behind.
pub mod files_a_command_left;
