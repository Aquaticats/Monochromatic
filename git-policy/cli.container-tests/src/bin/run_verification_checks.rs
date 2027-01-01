//! The Rust entry point for the verification-checks command.
//!
//! What:
//!  Reads the process arguments,
//!  environment,
//!  working directory and current local moment,
//!  and runs the named checks through the bounded scope runner.
//! Why:
//!  The port of `native-ts-checks.ts` needs a runnable executable with the captured CLI behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await runGateMain({ main });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the verification-checks command core.
///
/// What:
///     `VerificationChecksRunInput` and `run_verification_checks` parse and run the checks.
/// Why:
///     the binary only gathers process inputs and forwards the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateMain, main } from './native-ts-checks.ts';
/// ```
use git_policy_cli_container_tests::bounded_check_command_cli_run::{
    VerificationChecksRunInput,
    run_verification_checks,
};
/// Import the shared gate exit path and line printer.
///
/// What:
///     `print_line` writes product output and `run_gate_main` prints a refusal as status one.
/// Why:
///     the command keeps the same refusal and exit behavior as every gate command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printLine, runGateMain } from './native-gate-main.ts';
/// ```
use git_policy_cli_container_tests::gate_scope_gate_main::{
    print_line,
    run_gate_main,
};
/// Import the process environment reader.
///
/// What:
///     `process_environment` copies this process's environment into an ordered map.
/// Why:
///     every check scope receives the environment the command started with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use git_policy_cli_container_tests::gate_scope_paths::process_environment;
/// Import the local moment reader.
///
/// What:
///     `local_moment_now` reads the current time and zone offset.
/// Why:
///     every scope name is stamped with this command's moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date()
/// ```
use git_policy_cli_container_tests::gate_scope_unit_name::local_moment_now;
/// Import `env` for arguments and working-directory reads.
///
/// What:
///     `env::args` and `env::current_dir` read the process inputs.
/// Why:
///     the command takes its tasks and default checkout from the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2); process.cwd();
/// ```
use std::env;
/// Import `ExitCode` for the process exit status.
///
/// What:
///     `ExitCode` is the typed process status;
///     its sibling `process::exit` skips destructors and buffered output.
/// Why:
///     returning it lets output flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Run the verification-checks command and return its process status.
///
/// What:
///     gathers the process arguments,
///     environment,
///     working directory and moment,
///     then forwards the command result to the shared exit path.
/// Why:
///     the executable stays a thin boundary around the tested core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runGateMain({ main });
/// ```
fn main() -> ExitCode {
    // What: `arguments` holds the words after the program name.
    // Why:  the core parser expects only those words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = env::args().skip(1).collect();
    // What: `environment` owns this process's complete environment.
    // Why:  each check scope receives it explicitly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = process.env;
    // ```
    let environment = process_environment();
    // What: `working_directory` is the process directory as text.
    // Why:  it is the default checkout when `--worktree` is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingDirectory = process.cwd();
    // ```
    let working_directory: String = match env::current_dir() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(_error) => String::new(),
    };
    // What: `moment` is this command's start time and zone offset.
    // Why:  every scope name is stamped with the same moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moment = new Date();
    // ```
    let moment = local_moment_now();
    // What: `print` forwards product lines to standard output.
    // Why:  the core stays independent of terminal output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (line) => console.log(line)
    // ```
    let mut print = |line: &str| {
        // What: `print_line(line)` writes one line.
        // Why:  the shared gate printer owns the output format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(line);
        // ```
        print_line(line);
    };
    // What: `status` is the run status or the refusal status.
    // Why:  the shared boundary prints a refusal as one sentence and returns one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await runGateMain({ main });
    // ```
    let status: i32 = run_gate_main(|| {
        // What: `return run_verification_checks(...)` runs the command body.
        // Why:  the closure supplies every process input once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await main();
        // ```
        return run_verification_checks(VerificationChecksRunInput {
            argv: arguments.as_slice(),
            environment: &environment,
            working_directory: working_directory.as_str(),
            moment,
            print: &mut print,
        });
    });
    // What: `match u8::try_from(status)` maps the status to an exit code.
    // Why:  a negative or oversized status becomes a generic failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = status;
    // ```
    return match u8::try_from(status) {
        Ok(code) => ExitCode::from(code),
        Err(_error) => ExitCode::from(1),
    };
}
