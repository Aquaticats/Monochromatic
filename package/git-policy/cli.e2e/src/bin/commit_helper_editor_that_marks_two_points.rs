//! What:
//!  Executable entry point of the concurrent suite's scripted editor program.
//! Why:
//!  Git runs this binary as `GIT_EDITOR`;
//!  clap parses the message file and the library module marks both points,
//!  removes comments,
//!  trims the message and appends the optional trailer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the top-level script of SCRIPTED_EDITOR_PROGRAM
//! ```

use clap::Parser;
use git_policy_cli_e2e::commit_helper_editor_that_marks_two_points::run_scripted_editor;
use git_policy_cli_e2e::commit_helper_program_environment::HelperEnvironment;
use std::io::{
    self,
    Write,
};
use std::path::PathBuf;
use std::process::ExitCode;

/// The editor's message file path and any extra ignored arguments.
#[derive(Parser)]
struct Arguments {
    #[arg(allow_hyphen_values = true)]
    message_file: Option<PathBuf>,
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    ignored: Vec<String>,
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
    return match run_scripted_editor(parsed.message_file.as_deref(), &environment) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::from(1)
        }
    };
}
