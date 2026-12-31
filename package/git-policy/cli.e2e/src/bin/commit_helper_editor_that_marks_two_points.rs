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

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser derive.
///
/// What:
///     `Parser` generates the command line parser from the structure's fields;
///     its sibling a hand parser would repeat the trailing-argument rule.
/// Why:
///     the editor parses the message file path and Git's extra ignored words through clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the scripted editor's runner.
///
/// What:
///     `run_scripted_editor` marks both points,
///     removes comments,
///     trims the message and appends the trailer;
///     its sibling inlining that rewriting would bloat this entry.
/// Why:
///     this binary is the editor program Git runs as `GIT_EDITOR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runScriptedEditor } from './commit-helper-editor-that-marks-two-points.ts';
/// ```
use git_policy_cli_e2e::commit_helper_editor_that_marks_two_points::run_scripted_editor;
/// Import the typed snapshot of the environment the helper reads.
///
/// What:
///     `HelperEnvironment` holds the environment values one helper invocation reads;
///     its sibling reading the process directly would make a fixture unable to inject them.
/// Why:
///     the editor reads the process environment once into this snapshot.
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
///     the editor writes a refusal sentence to its standard error and exits 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(line);
/// ```
use std::io::{
    self,
    Write,
};
/// Import the owned filesystem path type.
///
/// What:
///     `PathBuf` is an owned,
///     growable filesystem path and `Path` its borrowed sibling;
///     its sibling a `String` would lose the platform's own path handling.
/// Why:
///     the parsed message file path is kept as an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readonly paths
/// ```
use std::path::PathBuf;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns and flushes its streams before it;
///     its sibling `process::exit` would end the process without flushing.
/// Why:
///     the editor reports a refusal as status 1 and success as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// The editor's message file path and any extra ignored arguments.
#[derive(Parser)]
struct Arguments {
    /// The path of the commit message file Git asks the editor to edit,
    /// absent when Git names none.
    #[arg(allow_hyphen_values = true)]
    message_file: Option<PathBuf>,
    /// Any further words Git passes after the message file,
    /// which the editor ignores.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    ignored: Vec<String>,
}

/// Parse the editor's words,
/// snapshot the environment and run the scripted editor.
///
/// What:
///     reads the message file path,
///     reads the environment,
///     runs the scripted editor and prints a refusal before status 1;
///     its sibling `std::process::exit` would skip the flush of its printed line.
/// Why:
///     this is the editor program Git runs as `GIT_EDITOR`.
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
    return match run_scripted_editor(parsed.message_file.as_deref(), &environment) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::from(1)
        }
    };
}
