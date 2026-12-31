//! What:
//!  The runnable adapter for the `native.move.every-source-file` Git entry point.
//! Why:
//!  This BUILD task is the file command with `--every-file`,
//!  so the binary forces that choice when the task invokes it without the flag.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // #!/usr/bin/env node bin/native-move-source-file.ts --every-file
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command adapter that forces the every-file choice and connects callbacks.
use git_policy_cli_container_tests::apply_source_move_commands::run_every_source_file_command;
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
///  runs the every-file adapter and prints its outcome.
///  Its sibling the named-file binary keeps the caller's `--file` or `--every-file` choice.
/// Why:
///  The BUILD task runs this binary as the every-source-file command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level parse and print of native-move-source-file.ts --every-file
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
    // Why: The file runner parses these with clap and maps its refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    return match run_every_source_file_command(&defaults, arguments.as_slice()) {
        Ok(outcome) => finish_outcome(&outcome),
        Err(error) => finish_failure("native-move-source-file", &error),
    };
}
