//! What:
//!  The Rust port of `native:install`,
//!  which moves an installed wrapper to a released version and samples one commit with it.
//! Why:
//!  A release's evidence must come from the released program,
//!  and every refusal must print its sentence and exit one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await runGateMain({ main: nativeInstallMain });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the install flow and the refusal exit status constant.
///
/// What:
///     `run_install` parses the arguments and runs the flow;
///     `GATE_REFUSAL_EXIT_CODE` is the captured refusal status one.
/// Why:
///     the binary prints a refusal sentence and answers that status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateMain } from './native-gate-main.ts';
/// import { main } from './native-install.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_constants::GATE_REFUSAL_EXIT_CODE;
/// Import the install flow entry point.
///
/// What:
///     `run_install` runs the captured install flow with this process's environment,
///     directory,
///     clock and standard output.
/// Why:
///     the binary is the runnable entry of the install execution module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { main } from './native-install.ts';
/// ```
use git_policy_cli_container_tests::install_execution_install::run_install;
/// Import `env` to read the command-line arguments.
///
/// What:
///     `std::env::args` yields the program name and each argument as text.
/// Why:
///     the install command line names the release and its options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2)
/// ```
use std::env;
/// Import `ExitCode` for the process exit status.
///
/// What:
///     `ExitCode` is Rust's typed process exit status;
///     its sibling `std::process::exit` skips output flushing and destructors.
/// Why:
///     standard output flushes before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///  `main` runs the install and turns a refusal into exit status one.
///  Its sibling would return the status without printing the refusal sentence.
/// Why:
///  The captured `runGateMain` prints only a refusal sentence for a refusal and returns its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): ExitCode {
///   try { return exitCodeOf(runInstall(argv)); }
///   catch (error) { if (error instanceof NativeGateError) { console.error(error.message); return ExitCode.from(1); } throw error; }
/// }
/// ```
fn main() -> ExitCode {
    // What: `arguments` owns the words after the program name.
    // Why:
    //  The install flow parses options and release words from this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = env::args().skip(1).collect();
    // What: `result` is the install status or the refusal.
    // Why:
    //  Both outcomes map to the captured process contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runInstall(arguments);
    // ```
    let result: Result<
        i32,
        git_policy_cli_container_tests::installation_gate_error::InstallationGateError,
    > = run_install(arguments.as_slice());
    return match result {
        Ok(status) => {
            // What: `status` is zero for every success path.
            // Why:
            //  The install returns zero once the release is installed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ExitCode.from(status);
            // ```
            ExitCode::from(u8::try_from(status).unwrap_or(1))
        }
        Err(error) => {
            // What: `eprintln!` writes the refusal sentence to standard error.
            // Why:
            //  The captured command prints only the refusal sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(error.message);
            // ```
            eprintln!("{}", error.message());
            // What: `ExitCode::from` returns the captured refusal status one.
            // Why:
            //  A coordinator reads the nonzero status and the sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ExitCode.from(GATE_REFUSAL_EXIT_CODE);
            // ```
            ExitCode::from(u8::try_from(GATE_REFUSAL_EXIT_CODE).unwrap_or(1))
        }
    };
}
