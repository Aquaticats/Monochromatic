//! What:
//!  Runs the release smoke step as one command the release workflow calls.
//! Why:
//!  The workflow checks a built executable or a release archive before packaging it,
//!  and a person reads the same three route answers and refusals from one program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! #!/usr/bin/env node
//! process.exitCode = await smokeStep(process.argv.slice(2));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  Imports the library entry that parses the arguments and runs the checks.
///  The sibling putting the logic in `main` would make it hard to test from the integration fixture suite.
/// Why:
///  The entry stays a thin wrapper around one typed program function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { smokeStep } from './native-release-smoke.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_release_smoke_program::run_program;
/// What:
///  Imports the process argument iterator so this entry reads the words after its own name.
///  The sibling `std::env::args` panics on non-Unicode arguments;
///  `args_os` keeps them,
///  and the library receives lossy text like Node's argv.
/// Why:
///  The command line may carry a path that is not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2)
/// ```
use std::env;
/// What:
///  Imports `ExitCode` for the process status.
///  Its sibling `std::process::exit` skips destructors and buffered output;
///  returning `ExitCode` lets standard streams flush before exit.
/// Why:
///  The release step reads the status one,
///  two or zero after all lines print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1
/// ```
use std::process::ExitCode;

/// What:
///  `main` reads the words after the program name and returns the smoke step's exit status.
/// Why:
///  This is the actual executable the release workflow and fixture tests call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await smokeStep(process.argv.slice(2));
/// ```
fn main() -> ExitCode {
    // `args_os` yields the program name first, then the command words.
    let mut arguments = env::args_os();
    // `next` discards the program name Node's `slice(2)` also skips.
    let _program_name = arguments.next();
    // `collect` keeps every remaining argument as lossy UTF-8 text.
    let words: Vec<String> = arguments
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
    // `run_program` parses one way in, runs the checks and returns zero one or two.
    let status: i32 = run_program(words.as_slice());
    // `try_from` maps the small status to the byte `ExitCode::from` takes.
    let status_byte: u8 = u8::try_from(status).unwrap_or(1);
    // `ExitCode::from` returns the process status after streams flush.
    return ExitCode::from(status_byte);
}
