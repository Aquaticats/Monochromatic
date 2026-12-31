//! What:
//!  The runnable managed-Git-lock guest driver.
//! Why:
//!  This executable replaces `e2e/managed-git-lock-guest.ts`,
//!  keeping its steps,
//!  flags,
//!  defaults,
//!  logs,
//!  refusals and output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv: process.argv.slice(2), defaultName, defaultLogDir });
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(chosen);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  The terminal output sink for the driver.
///  `TerminalDriverOutput` is a zero-sized struct (sibling collecting sinks own buffers for tests).
/// Why:
///  The binary writes its progress and refusals directly to its streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
use git_policy_cli_e2e::check_guest_git_lock_output::TerminalDriverOutput;

/// What:
///  The driver command line function.
///  `run_driver_cli` returns the exit code and writes lines to the sink
///  (sibling `main` direct dispatch would hide the caller behavior from tests).
/// Why:
///  The binary passes its arguments,
///  environment and package root to the tested driver entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(chosen);
/// ```
use git_policy_cli_e2e::check_guest_git_lock_cli::run_driver_cli;
/// Import the runner a check environment names for this driver's children.
///
/// What:
///     `supervisor_runner_from_environment` gives children the check-home environment
///     when CHECK_HOME is named and otherwise inherits this process's;
///     its sibling a bare runner would ignore the check home a test names.
/// Why:
///     a real run inherits the caller's environment unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supervisorRunnerFromEnvironment } from './guest-check-home.ts';
/// ```
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_environment;

/// What:
///  The production program runner that starts guest steps through the shared supervisor.
///  `supervisor_runner_from_environment` gives children the check-home
///  environment when one is named and otherwise inherits this process's.
/// Why:
///  A real run inherits the caller's environment unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, argumentWords, { env: process.env });
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

/// What:
///  The sorted map of this process's environment variables.
///  `BTreeMap` owns names and values (sibling `HashMap` is unordered).
/// Why:
///  Provider-record and backend resolution read the same environment the children inherit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MVM_BACKEND;
/// ```
use std::collections::BTreeMap;

/// What:
///  The borrowed path and owned path type for the package root.
///  `Path` reads the manifest path and `PathBuf` owns the returned root
///  (sibling `&str` would lose path handling).
/// Why:
///  The default log path and snapshot source sit below the repository's `package` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Resolve the `package` folder above this sidecar crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
fn package_root_above_manifest() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    match manifest.ancestors().nth(2) {
        Some(found) => return found.to_path_buf(),
        None => return manifest.to_path_buf(),
    }
}

/// Parse the arguments and run the selected step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(chosen);
/// ```
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let environment: BTreeMap<String, String> = std::env::vars().collect();
    let package_root: PathBuf = package_root_above_manifest();
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_environment(&environment)
    {
        Ok(built) => built,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            std::process::exit(1);
        }
    };
    let mut output: TerminalDriverOutput = TerminalDriverOutput;
    let exit_code: i32 = run_driver_cli(
        arguments.as_slice(),
        &environment,
        &mut runner,
        package_root.as_path(),
        &mut output,
    );
    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}
