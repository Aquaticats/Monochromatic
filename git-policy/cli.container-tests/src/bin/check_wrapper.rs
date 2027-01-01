//! What:
//!  The executable entry of the gate checks parse and dispatch adapter.
//! Why:
//!  It parses the command line with clap,
//!  builds the live layer record for the current package directory and environment,
//!  and hands the selected operation to `dispatch_check_wrapper`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await dispatch(command, liveLayers, process.env, console.log, console.error);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the clap parser trait for `CheckWrapperCli::parse`.
use clap::Parser;
/// Import the ordered environment map passed to dispatch.
use std::collections::BTreeMap;
/// Import the process exit status type.
use std::process::ExitCode;

/// Import the parser,
/// dispatcher and command line types from the library.
use git_policy_cli_container_tests::gate_checks_wrapper::{
    CheckWrapperCli,
    dispatch_check_wrapper,
};
/// Import the live layer record from the library.
use git_policy_cli_container_tests::gate_live_wrapper::LiveWrapper;

/// Convert one operation status into a process exit code.
///
/// What:
///  maps zero to success,
///  a positive status to its byte when it fits and one otherwise.
/// Why:
///  a failed control can carry a status wider than a byte or minus one.
fn exit_code_of(status: i32) -> ExitCode {
    if status == 0 {
        return ExitCode::SUCCESS;
    }
    return match u8::try_from(status) {
        Ok(code) => ExitCode::from(code),
        Err(_) => ExitCode::from(1),
    };
}

/// Parse the wrapper command line and dispatch it with the live layers.
///
/// What:
///  prints the failure class name and sentence to standard error and answers status one
///  for any dispatch error,
///  and otherwise answers the operation's status.
/// Why:
///  the configured entry point drives the real implementations and reports their refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await run();
/// ```
#[tokio::main]
async fn main() -> ExitCode {
    let cli: CheckWrapperCli = CheckWrapperCli::parse();
    let environment: BTreeMap<String, String> = std::env::vars().collect();
    let layers: LiveWrapper = match LiveWrapper::from_process(environment.clone()) {
        Ok(live) => live,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return ExitCode::from(1);
        }
    };
    let mut print_out = |line: &str| {
        println!("{line}");
    };
    let mut print_error = |line: &str| {
        eprintln!("{line}");
    };
    match dispatch_check_wrapper(
        &cli,
        &layers,
        &environment,
        &mut print_out,
        &mut print_error,
    )
    .await
    {
        Ok(status) => {
            return exit_code_of(status);
        }
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return ExitCode::from(1);
        }
    }
}
