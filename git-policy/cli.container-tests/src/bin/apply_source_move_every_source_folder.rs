//! What:
//!  The runnable adapter for the `native.move.every-source-folder` Git entry point.
//! Why:
//!  It walks every source folder the placement data places with the concrete composition callbacks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // #!/usr/bin/env node bin/native-move-every-source-folder.ts
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command adapter that connects the sweep runner callbacks.
use git_policy_cli_container_tests::apply_source_move_commands::run_every_source_folder_command;
/// Import the shared outcome and failure printers with the default roots.
use git_policy_cli_container_tests::source_move_sweep_binary::{
    finish_failure,
    finish_outcome,
    word_defaults,
};
/// Import the process exit status type.
use std::process::ExitCode;

/// What:
///  `main` reads the command words,
///  runs the every-folder sweep and prints its outcome.
///  Its sibling the library adapter returns the outcome without owning process streams.
/// Why:
///  The BUILD task runs this binary as the every-source-folder command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level main of native-move-every-source-folder.ts
/// ```
fn main() -> ExitCode {
    // What: The crate and repository roots omitted options default to.
    // Why: The fixture passes explicit roots while a real invocation may omit them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateRoot = resolve(import.meta.dirname, '..');
    // ```
    let defaults = word_defaults();
    // What: Every command word after the program name.
    // Why: The sweep runner parses these with clap and maps its refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    return match run_every_source_folder_command(&defaults, arguments.as_slice()) {
        Ok(outcome) => finish_outcome(&outcome),
        Err(error) => finish_failure("native-move-every-source-folder", &error),
    };
}
