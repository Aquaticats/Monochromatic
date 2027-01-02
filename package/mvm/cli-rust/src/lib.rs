//! What:
//!     The Rust `mvm` program's command line,
//!     declared once with `clap`.
//! Why:
//!     Help answers come from these declarations without starting Node,
//!     and every other call is handed over to today's TypeScript program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-parsers.ts: the commands and options optique reads.
//! ```

/// Gives this library's test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Bring back the files a command left on its machine.
/// What:
///     The folder holds the `--pull` naming,
///     the folder check before the run,
///     and the whole-or-nothing write with its failure lines and status.
/// Why:
///     The run-commit piece that will call it (step 9c of
///     `doc/planning/mvm-run-commit-in-rust.md`) brings named files back with it instead of starting Node for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { bringBackRunCommitResults, exitStatusWithWhatCameBack } from './run-commit-results.ts';
/// ```
pub mod bringing_back_what_a_command_left;
/// Declare the root command with its brief,
/// footer and every subcommand.
/// What:
///     The folder holds the command builder the tests and the binary call.
/// Why:
///     One public entry point gives both the same description.
pub mod command_line;
