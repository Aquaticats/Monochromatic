//! The forced-act guest driver's Rust executable.
//!
//! What:
//!  Parses the step and its flags,
//!  resolves the backend and dispatches one driver step over the shared guest execution runner.
//! Why:
//!  This is the runnable replacement for `e2e/forced-act-guest.ts`,
//!  keeping its steps,
//!  flags,
//!  defaults,
//!  paths,
//!  markers and error sentences.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! node e2e/forced-act-guest.ts <step> [--name <guest>] [--log-dir <dir>] ...
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the runner that starts each child command through the shared supervisor.
///
/// What:
///     `SupervisorProgramRunner` starts commands through the shared process supervisor,
///     with an optional replaced child environment;
///     its sibling a plain spawn would skip the supervisor's deadlines and capture.
/// Why:
///     every guest command the driver starts runs under the supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SupervisorProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
/// Import the backend resolver that reads `--backend` or `MVM_BACKEND`.
///
/// What:
///     `resolve_guest_backend` resolves the backend word against the environment or refuses;
///     its sibling reading the variable alone would ignore an explicit flag.
/// Why:
///     the driver resolves its backend the way `mvm` itself does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
/// Import the default log folder reader.
///
/// What:
///     `default_log_dir` resolves the log folder beside the wrapper's target folder;
///     its sibling a fixed folder would put every run's logs in one place.
/// Why:
///     a command line with no `--log-dir` takes this default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { defaultLogDir } from './check-guest-forced-act-cli-options.ts';
/// ```
use git_policy_cli_e2e::check_guest_forced_act_cli_options::default_log_dir;
/// Import the converter from one parsed command to the driver options.
///
/// What:
///     `forced_act_options` turns one parsed command into the driver options;
///     its sibling using the raw words would repeat the defaulting.
/// Why:
///     the executable runs its step from these typed options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forcedActOptions } from './check-guest-forced-act-cli-options.ts';
/// ```
use git_policy_cli_e2e::check_guest_forced_act_cli_options::forced_act_options;
/// Import the test of whether a word names one of the driver's steps.
///
/// What:
///     `is_known_step` answers whether a word is one of the driver's ten steps;
///     its sibling accepting any word would run nothing for a typo.
/// Why:
///     the executable refuses an unknown step before it starts any child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isKnownStep } from './check-guest-forced-act-cli-options.ts';
/// ```
use git_policy_cli_e2e::check_guest_forced_act_cli_options::is_known_step;
/// Import the creator of the owner-only log folder.
///
/// What:
///     `make_log_folder` creates one owner-only log folder recursively;
///     its sibling `mkdirSync` alone would leave the default permissions.
/// Why:
///     the round's logs go to this folder,
///     made before the first command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeLogFolder } from './check-guest-forced-act-cli-options.ts';
/// ```
use git_policy_cli_e2e::check_guest_forced_act_cli_options::make_log_folder;
/// Import the parser of the driver's command line.
///
/// What:
///     `parse_forced_act_command` reads the step word and flags of one driver run;
///     its sibling clap's own parse would refuse rather than apply the driver's defaults.
/// Why:
///     the executable keeps the TypeScript driver's words and refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseForcedActCommand } from './check-guest-forced-act-cli-options.ts';
/// ```
use git_policy_cli_e2e::check_guest_forced_act_cli_options::parse_forced_act_command;
/// Import the refusal sentence writer for an unknown step.
///
/// What:
///     `unknown_step_error` builds the one refusal sentence an unknown step prints;
///     its sibling building the sentence inline would drift from the captured text.
/// Why:
///     the refusal must print the exact sentence the captured cases compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unknownStepError } from './check-guest-forced-act-cli-options.ts';
/// ```
use git_policy_cli_e2e::check_guest_forced_act_cli_options::unknown_step_error;
/// Import the guest name the command line falls back on.
///
/// What:
///     `DEFAULT_NAME` is the guest name a line that names none asks for;
///     its sibling a literal here would drift from the other forced-act drivers.
/// Why:
///     the executable hands its default name to the step dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_NAME } from './check-guest-forced-act-constants.ts';
/// ```
use git_policy_cli_e2e::check_guest_forced_act_constants::DEFAULT_NAME;
/// Import the dispatcher of one named step.
///
/// What:
///     `run_named_step` dispatches one named step to its shared command implementation;
///     its sibling inlining the steps would repeat the whole dispatch here.
/// Why:
///     the executable runs exactly one step and prints what it reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runNamedStep } from './check-guest-forced-act-step-dispatch.ts';
/// ```
use git_policy_cli_e2e::check_guest_forced_act_step_dispatch::run_named_step;
/// Import the runner a check home names for this driver's children.
///
/// What:
///     `supervisor_runner_from_process_check_home` responds to a named CHECK_HOME with that
///     check's complete child environment and otherwise returns the process-inheriting runner;
///     its sibling a bare runner would ignore the check home a test names.
/// Why:
///     the executable binds every child it starts through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supervisorRunnerFromProcessCheckHome } from './guest-check-home.ts';
/// ```
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
/// Import the borrowed filesystem path type.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     its sibling a `&str` would keep the platform separator in the path text.
/// Why:
///     the executable resolves its package folder from the compile-time manifest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readonly paths
/// ```
use std::path::Path;
/// Import the owned filesystem path type.
///
/// What:
///     `PathBuf` is an owned,
///     growable filesystem path and `Path` its borrowed sibling;
///     its sibling a `String` would lose the platform's own path handling.
/// Why:
///     the executable returns the package folder as an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns;
///     its sibling `std::process::exit` would end the process without unwinding.
/// Why:
///     the executable reports a refusal as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// Resolve the `package` folder above this sidecar crate.
fn package_root() -> Result<PathBuf, String> {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(2) {
        Some(found) => Ok(found.to_path_buf()),
        None => Err(String::from(
            "the package folder above this crate was not found",
        )),
    };
}

/// Run one command line against the two production runners.
fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse_forced_act_command(argv.as_slice()) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprint!("{error}");
            return ExitCode::from(2);
        }
    };
    let options = forced_act_options(&command, DEFAULT_NAME, default_log_dir().as_str());
    // The backend resolves before any step validation, as the TypeScript's
    // module-level `guestBackend()` does.
    let raw_backend: Option<&str> = command
        .flags
        .backend
        .first()
        .map(|word| return word.as_str());
    let environment_backend: Option<String> = std::env::var("MVM_BACKEND").ok();
    let backend = match resolve_guest_backend(raw_backend, environment_backend.as_deref()) {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return ExitCode::from(1);
        }
    };
    if !is_known_step(options.step.as_str()) {
        let error = unknown_step_error(options.step.as_str());
        eprintln!("{}: {}", error.name(), error.message());
        return ExitCode::from(1);
    }
    if let Err(error) = make_log_folder(options.log_dir.as_str()) {
        eprintln!("{}: {}", error.name(), error.message());
        return ExitCode::from(1);
    }
    let root: PathBuf = match package_root() {
        Ok(found) => found,
        Err(message) => {
            eprintln!("Error: {message}");
            return ExitCode::from(1);
        }
    };
    let mut guest_runner: SupervisorProgramRunner =
        match supervisor_runner_from_process_check_home() {
            Ok(built) => built,
            Err(error) => {
                eprintln!("{}: {}", error.name(), error.message());
                return ExitCode::from(1);
            }
        };
    let mut build_runner: SupervisorProgramRunner = guest_runner.clone();
    return match run_named_step(
        options.step.as_str(),
        &mut guest_runner,
        &mut build_runner,
        &backend,
        &options,
        root.as_path(),
        None,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            ExitCode::from(1)
        }
    };
}
