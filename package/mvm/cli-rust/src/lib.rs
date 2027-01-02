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

/// Declare the root command and every subcommand.
/// What:
///     This module holds the `command()` builder the binary and the tests call.
/// Why:
///     One public entry point lets both ask clap for the same description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { parser } from './index-parsers.ts';
/// ```
pub mod command_line;
/// Declare the shared option builders and shared options.
/// What:
///     `command_options` holds the helpers and options several commands take.
/// Why:
///     The command files import them rather than repeating sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shared from './command_options.ts';
/// ```
mod command_options;
/// Declare the commands that list,
/// inspect or destroy machines.
/// What:
///     `commands_listing_and_destroying` holds `list`,
/// `ls`,
/// `spot-providers`,
/// `leftovers`,
/// `update`,
/// `scan-a-branch`,
/// `destroy` and `rm`.
/// Why:
///     These commands print or end what exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listCmd, ... } from './index-parsers-list-and-screenshot.ts';
/// ```
mod commands_listing_and_destroying;
/// Declare the commands that make or run a machine.
/// What:
///     `commands_making_and_running` holds `create`,
/// `sizes`,
/// `shell`,
/// `exec`,
/// `run` and `run-commit`.
/// Why:
///     These commands carry most options in common.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createCmd, ... } from './index-parsers-cmds.ts';
/// ```
mod commands_making_and_running;
/// Declare the commands that transfer files or maintain images and templates.
/// What:
///     `commands_transfer_and_maintenance` holds `push`,
/// `pull`,
/// `screenshot`,
/// `remove-*` and `bake-*`.
/// Why:
///     These commands act on files or stored resources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushCmd, ... } from './index-parsers-transfer.ts';
/// ```
mod commands_transfer_and_maintenance;
/// Bring back the files a command left on its machine.
/// What:
///     `files_a_command_left` holds the `--pull` naming,
/// the folder check before the run,
///     the whole-or-nothing write and the failure lines plus status.
/// Why:
///     The run-commit piece that will call it (step 9c of
///     `doc/planning/mvm-run-commit-in-rust.md`) brings named files back
///     with it instead of starting Node for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bringBackRunCommitResults, exitStatusWithWhatCameBack } from './run-commit-results.ts';
/// ```
pub mod files_a_command_left;
