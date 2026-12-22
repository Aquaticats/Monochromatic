//! What:
//!  The executable entry of the gate checks parse and dispatch adapter.
//! Why:
//!  It parses the command line with clap and hands the selected operation to
//!  `dispatch_check_wrapper`;
//!  the standalone binary binds `UnboundLayers`,
//!  so every operation refuses instead of accepting without running,
//!  while the integration session binds actual run layers through the library API.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await dispatch(command, actualLayers, process.env, console.log, console.error);
//! ```

/// Import the clap parser trait for `CheckWrapperCli::parse`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parseArgv(process.argv.slice(2));
/// ```
use clap::Parser;
/// Import the ordered environment map passed to dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.env
/// ```
use std::collections::BTreeMap;
/// Import the process exit status type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode
/// ```
use std::process::ExitCode;

/// Import the parser,
/// dispatcher and unbound layer from the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dispatchCheckWrapper, parseCheckWrapper, unboundLayers } from './wrapper.ts';
/// ```
use git_policy_cli_container_tests::gate_checks_wrapper::{
    CheckWrapperCli,
    UnboundLayers,
    dispatch_check_wrapper,
};

/// Convert one operation status into a process exit code.
///
/// What:
///  maps zero to success,
///  a positive status to its byte when it fits and one otherwise.
/// Why:
///  a failed control can carry a status wider than a byte or minus one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
fn exit_code_of(status: i32) -> ExitCode {
    if status == 0 {
        return ExitCode::SUCCESS;
    }
    return match u8::try_from(status) {
        Ok(code) => ExitCode::from(code),
        Err(_) => ExitCode::from(1),
    };
}

/// Parse the wrapper command line and dispatch it with the unbound layer.
///
/// What:
///  prints the failure sentence to standard error and answers status one
///  for any dispatch error,
///  and otherwise answers the operation's status.
/// Why:
///  no operation may succeed without the actual run layers bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await run();
/// ```
#[tokio::main]
async fn main() -> ExitCode {
    let cli: CheckWrapperCli = CheckWrapperCli::parse();
    let environment: BTreeMap<String, String> = std::env::vars().collect();
    let layers = UnboundLayers;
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
            eprintln!("{}", error.message());
            return ExitCode::from(1);
        }
    }
}
