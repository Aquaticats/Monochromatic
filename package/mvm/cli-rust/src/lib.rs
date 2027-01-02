//! What:
//!     The Rust `mvm` program's command line,
//!     declared once with `clap`,
//!     and the shared rules saying which providers meet a need,
//!     a disk size,
//!     a kind of machine and a kind of rental.
//! Why:
//!     Help answers come from these declarations without starting Node,
//!     and every other call is handed over to today's TypeScript program;
//!     the provider rules are shared by the binary and by comparison tests.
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

/// Says which providers meet a need,
/// a disk size,
/// a kind of machine and a kind of rental,
/// in today's sentences.
/// What:
///     The folder reads one table of what each provider offers and has no file,
///     program,
/// clock or environment read.
/// Why:
///     The binary and the comparison test need the same provider answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli/src/backend/which-providers-meet-a-need.ts
/// ```
pub mod which_provider_meets_a_need;

/// The provider words the Rust program dispatches to a provider folder.
/// What:
///     `provider_words::BACKEND_WORDS` lists the backend words
///     `src/answering_commands/which_backend_answers_a_command.rs` dispatches,
///     leaving out `auto`,
///     whose folder answers only `exec`.
/// Why:
///     The dispatcher decides which listings the server answers from this one list,
///     and a test walks every word here so a new provider cannot lose its server answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/provider_words/index.ts
/// ```
pub mod provider_words;
