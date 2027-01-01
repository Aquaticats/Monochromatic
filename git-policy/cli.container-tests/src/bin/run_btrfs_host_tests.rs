//! What:
//!  The Rust entry of `native-test-host-btrfs.ts`.
//! Why:
//!  It runs the selected child program,
//!  tees its output live,
//!  and prints the summary of controls that reported they did not run.
//!  This is the actual executable the btrfs host task and fixture tests call.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the environment argument iterator.
///
/// What:
///  `std::env::args_os` keeps non-Unicode words so they can be converted like Node's argv;
///  the sibling `std::env::args` panics on non-Unicode input.
/// Why:
///  the wrapper forwards arbitrary program arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2)
/// ```
use std::env;
/// Import `ExitCode` for the process status.
///
/// What:
///  returning `ExitCode` lets standard streams flush before exit;
///  the sibling `std::process::exit` skips destructors.
/// Why:
///  the wrapper's status is the child's status or one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await main();
/// ```
use std::process::ExitCode;

/// Import the library command-line entry.
///
/// What:
///  `run_btrfs_host_command_cli` parses the words and runs the child;
///  the sibling putting the logic in main would make fixture tests duplicate it.
/// Why:
///  the binary stays a thin entry over the tested implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { main } from './native-test-host-btrfs.ts';
/// ```
use git_policy_cli_container_tests::btrfs_host_command_cli::run_btrfs_host_command_cli;

/// Read the words after the binary name and return the wrapper status.
///
/// What:
///  `main` has no arguments and returns `ExitCode`;
///  the sibling async main would need the runtime built here again.
/// Why:
///  this is the executable a task lines and integration tests invoke.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await main();
/// ```
fn main() -> ExitCode {
    // What: skip the binary path and collect every remaining word lossily.
    // Why:  Node's process.argv also includes the runtime words before the script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let raw_words: Vec<String> = env::args_os()
        .skip(1)
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
    // What: run the wrapper and read its status.
    // Why:  the CLI catch turns every failure into status one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await main();
    // ```
    let status: i32 = run_btrfs_host_command_cli(raw_words.as_slice());
    // What: narrow the status to the byte type `ExitCode::from` accepts.
    // Why:  Node statuses are small nonnegative bytes, and a refused status maps to one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = status;
    // ```
    let code: u8 = u8::try_from(status).unwrap_or(1);
    // What: return the exit code after streams flush.
    // Why:  this ends the process with the wrapper's status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.exitCode;
    // ```
    return ExitCode::from(code);
}
