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

/// Declare the root command with its brief,
/// footer and every subcommand.
/// What:
///     The folder holds the command builder the tests and the binary call.
/// Why:
///     One public entry point gives both the same description.
pub mod command_line;

/// Says which providers meet a need,
/// a disk size,
/// a kind of machine and a kind
/// of rental,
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
