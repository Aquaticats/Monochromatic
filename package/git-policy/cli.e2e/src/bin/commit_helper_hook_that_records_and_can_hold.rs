//! What:
//!  Executable entry point of the concurrent suite's config hook program.
//! Why:
//!  Git runs this binary as a hook command;
//!  clap parses its event word and trailing hook arguments,
//!  then the library
//!  module performs the recorded behavior and reports a failure with exit 1.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the top-level script of HOOK_PROGRAM
//! ```

use clap::Parser;
use git_policy_cli_e2e::commit_helper_hook_that_records_and_can_hold::{
    HookInvocation,
    run_hook,
};
use git_policy_cli_e2e::commit_helper_program_environment::HelperEnvironment;
use std::io::{
    self,
    Write,
};
use std::process::ExitCode;

/// The hook's positional event word and trailing Git hook arguments.
#[derive(Parser)]
struct Arguments {
    #[arg(default_value = "unknown", allow_hyphen_values = true)]
    event: String,
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    arguments: Vec<String>,
}

fn main() -> ExitCode {
    let parsed: Arguments = Arguments::parse();
    let environment: HelperEnvironment = match HelperEnvironment::from_process() {
        Ok(environment) => environment,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            return ExitCode::from(1);
        }
    };
    let invocation = HookInvocation {
        event: parsed.event,
        arguments: parsed.arguments,
    };
    let mut stderr = io::stderr();
    return match run_hook(&invocation, &environment, &mut stderr) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(stderr, "{error}");
            ExitCode::from(1)
        }
    };
}
