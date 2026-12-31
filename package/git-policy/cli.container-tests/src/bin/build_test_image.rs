//! What:
//!  The runnable base-test-image CLI entry point.
//! Why:
//!  It builds the gate's base image ahead of time,
//!  reports the tools it holds and writes the evidence record,
//!  matching `package/git-policy/cli/bin/build-git-test-image.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/bin/build-git-test-image.ts [--memory <size>] [--cpus <count>] [--pids-limit <count>]
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the CLI body from the library.
///
/// What:
///     `run_build_test_image_cli` parses options,
///     ensures the base and writes the evidence record;
///     its sibling binary-only code could not be unit tested.
/// Why:
///     the binary is a thin wrapper around the reusable function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBuildTestImageCli } from './base-image-command-build-test-image.ts';
/// ```
use git_policy_cli_container_tests::base_image_command_build_test_image::run_build_test_image_cli;
/// Import `env` for the command-line arguments and `current_dir` for the evidence root.
///
/// What:
///     `std::env` reads the process arguments and working directory;
///     its sibling `std::path::absolute` would resolve against an unknown cwd.
/// Why:
///     the captured script resolves `target/verification` against its working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2); process.cwd();
/// ```
use std::env;
/// Import `ExitCode` for the process status.
///
/// What:
///     `ExitCode` is Rust's typed process exit status;
///     its sibling `std::process::exit` skips stream flushing.
/// Why:
///     returning it lets buffered output flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///  Runs the base-test-image command and prints any refusal or deadline error.
/// Why:
///  the process contract is printed stdout,
///  printed stderr and an exit status of one on refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level await; an uncaught NativeVerificationError prints its class and message with exit 1
/// ```
fn main() -> ExitCode {
    // What: `arguments` owns every word after the program name.
    // Why:  The clap parser reads one owned argument slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = env::args().skip(1).collect();
    // What: `working_directory` is where `target/verification` is resolved.
    // Why:  The evidence folder lives under the caller's working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingDirectory = process.cwd();
    // ```
    let working_directory = match env::current_dir() {
        Ok(directory) => directory,
        Err(error) => {
            // What: prints the working-directory refusal to stderr.
            // Why:  No evidence root can be resolved without a cwd.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            eprintln!("could not read the working directory: {error}");
            // What: returns the failure status.
            // Why:  The command cannot go on without its working directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exitCode = 1;
            // ```
            return ExitCode::from(1);
        }
    };
    // What: `standard_output` borrows this process's stdout sink.
    // Why:  The final summary line goes there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(...);
    // ```
    let mut standard_output = std::io::stdout();
    // What: `standard_error` borrows this process's stderr sink.
    // Why:  Pull warnings and inherited command stderr go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.warn(...);
    // ```
    let mut standard_error = std::io::stderr();
    // What: `result` is the finished command or its refusal.
    // Why:  The exit status follows the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await run(); } catch (error) { console.error(error); process.exitCode = 1; }
    // ```
    let result = run_build_test_image_cli(
        arguments.as_slice(),
        working_directory.as_path(),
        None,
        &mut standard_output,
        &mut standard_error,
    );
    // What: `match` prints the refusal class and sentence and returns its exit code.
    // Why:  A failed step prints one actionable line and exits one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result.ok ? 0 : (console.error(`${result.name}: ${result.message}`), 1)
    // ```
    return match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // What: prints the TypeScript class name and sentence to stderr.
            // Why:  The captured negative path shows this class and message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`${error.name}: ${error.message}`);
            // ```
            eprintln!(
                "{}: {}",
                error.name(),
                error.message().trim_end_matches('\n')
            );
            // What: returns the refusal status.
            // Why:  `process.exitCode = 1` is the captured failure status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exitCode = 1;
            // ```
            ExitCode::from(1)
        }
    };
}
