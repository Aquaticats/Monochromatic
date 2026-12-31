//! What:
//!  Executable entry point of the concurrent suite's config hook program.
//! Why:
//!  Git runs this binary as a hook command;
//!  clap parses its event word and trailing hook arguments,
//!  then the library module performs the recorded behavior and reports a failure with exit 1.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the top-level script of HOOK_PROGRAM
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser derive.
///
/// What:
///     `Parser` generates the command line parser from the structure's fields;
///     its sibling a hand parser would repeat the trailing-argument rule.
/// Why:
///     the hook parses its event word and Git's trailing hook arguments through clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the hook's invocation record and its runner.
///
/// What:
///     `HookInvocation` holds the event word and remaining hook arguments,
///     and `run_hook` records and answers one hook invocation;
///     their sibling inlining the hook behavior would bloat this entry.
/// Why:
///     this binary is the hook program Git runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHook, type HookInvocation } from './commit-helper-hook-that-records-and-can-hold.ts';
/// ```
use git_policy_cli_e2e::commit_helper_hook_that_records_and_can_hold::{
    HookInvocation,
    run_hook,
};
/// Import the typed snapshot of the environment the helper reads.
///
/// What:
///     `HelperEnvironment` holds the environment values one helper invocation reads;
///     its sibling reading the process directly would make a fixture unable to inject them.
/// Why:
///     the hook reads the process environment once into this snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HelperEnvironment } from './commit-helper-program-environment.ts';
/// ```
use git_policy_cli_e2e::commit_helper_program_environment::HelperEnvironment;
/// Import the standard error handle and its writing trait.
///
/// What:
///     `std::io` holds the standard error handle and `Write` gives it its writing methods;
///     its sibling `eprintln!` would panic on a closed standard error.
/// Why:
///     the hook writes a refusal sentence to its standard error and exits 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(line);
/// ```
use std::io::{
    self,
    Write,
};
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns and flushes its streams before it;
///     its sibling `process::exit` would end the process without flushing.
/// Why:
///     the hook reports a refusal as status 1 and success as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// The hook's positional event word and trailing Git hook arguments.
#[derive(Parser)]
struct Arguments {
    /// The event word the hook stands for,
    /// `unknown` when Git names none.
    #[arg(default_value = "unknown", allow_hyphen_values = true)]
    event: String,
    /// Git's trailing hook arguments,
    /// such as the message file path.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    arguments: Vec<String>,
}

/// Parse the hook's words,
/// snapshot the environment and run the hook.
///
/// What:
///     reads the event word and trailing arguments,
///     reads the environment,
///     runs the hook against the standard error handle and prints a refusal before status 1;
///     its sibling `std::process::exit` would skip the flush of its printed line.
/// Why:
///     this is the hook program Git runs as a child command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number
/// ```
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
