//! What:
//!  The runnable download-control CLI entry point.
//! Why:
//!  It builds the control image on the gate base and runs it with no network,
//!  matching `package/git-policy/cli/bin/native-test-base-download-control.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/bin/native-test-base-download-control.ts [--base-image <reference>] [--memory <size>] [--cpus <count>] [--pids-limit <count>]
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the CLI body from the library.
///
/// What:
///     `run_download_control_cli` parses options,
///     builds and runs the control and echoes its lines;
///     its sibling binary-only code could not be tested in-process.
/// Why:
///     the binary is a thin wrapper around the reusable function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDownloadControlCli } from './base-image-command-download-control.ts';
/// ```
use git_policy_cli_container_tests::base_image_command_download_control::run_download_control_cli;
/// Import `env` for the process arguments.
///
/// What:
///     `std::env::args` yields the program name and words after it;
///     its sibling `args_os` would need conversion for clap.
/// Why:
///     the control has no working-directory-dependent paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
use std::env;
/// Import `ExitCode` for the process status.
///
/// What:
///     `ExitCode` is Rust's typed exit status;
///     its sibling `std::process::exit` skips flushing stdout/stderr.
/// Why:
///     the control's own nonzero status becomes the runner's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = control.status ?? 1;
/// ```
use std::process::ExitCode;

/// What:
///  Converts one control status number into a process exit code.
/// Why:
///  Unix exit statuses are one byte and an out-of-range status falls back to one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
fn exit_code_of(status: i32) -> ExitCode {
    // What: `if status == 0` returns success before the byte conversion.
    // Why:  Success is the common passing control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status === 0) return 0;
    // ```
    if status == 0 {
        // What: returns the zero exit code.
        // Why:  A passing control exits zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return ExitCode::SUCCESS;
    }
    // What: `match` converts the status to one byte or falls back to one.
    // Why:  The captured control uses small statuses and signals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return status;
    // ```
    return match u8::try_from(status) {
        Ok(code) => ExitCode::from(code),
        Err(_error) => ExitCode::from(1),
    };
}

/// What:
///  Runs the download control command and prints any refusal.
/// Why:
///  the process contract is printed output and the control's own exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level await of native-test-base-download-control.ts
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
    // What: `standard_output` borrows this process's stdout sink.
    // Why:  The control's lines and base status line go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(...);
    // ```
    let mut standard_output = std::io::stdout();
    // What: `standard_error` borrows this process's stderr sink.
    // Why:  The control's error lines and failure summary go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(...);
    // ```
    let mut standard_error = std::io::stderr();
    // What: `result` is the control's exit status or a refusal.
    // Why:  The binary returns that status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { process.exitCode = await run(); } catch (error) { ... }
    // ```
    let result = run_download_control_cli(
        arguments.as_slice(),
        None,
        &mut standard_output,
        &mut standard_error,
    );
    // What: `match` maps the result to a process status.
    // Why:  A refusal prints its class and sentence and exits one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result.ok ? result.status : (console.error(`${name}: ${message}`), 1)
    // ```
    return match result {
        Ok(status) => exit_code_of(status),
        Err(error) => {
            // What: prints the refusal class and sentence to stderr.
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
            // Why:  Option and build refusals exit one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exitCode = 1;
            // ```
            ExitCode::from(1)
        }
    };
}
