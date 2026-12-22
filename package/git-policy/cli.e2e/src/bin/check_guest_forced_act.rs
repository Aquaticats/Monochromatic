//! The forced-act guest driver's Rust executable.
//!
//! What:
//!  Parses the step and its flags,
//!  resolves the backend and dispatches one
//!  driver step over the shared guest execution runner.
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

use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_e2e::check_guest_forced_act_cli_options::default_log_dir;
use git_policy_cli_e2e::check_guest_forced_act_cli_options::forced_act_options;
use git_policy_cli_e2e::check_guest_forced_act_cli_options::is_known_step;
use git_policy_cli_e2e::check_guest_forced_act_cli_options::make_log_folder;
use git_policy_cli_e2e::check_guest_forced_act_cli_options::parse_forced_act_command;
use git_policy_cli_e2e::check_guest_forced_act_cli_options::unknown_step_error;
use git_policy_cli_e2e::check_guest_forced_act_constants::DEFAULT_NAME;
use git_policy_cli_e2e::check_guest_forced_act_step_dispatch::run_named_step;
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

/// Resolve the `package` folder above this sidecar crate.
fn package_root() -> Result<PathBuf, String> {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(2) {
        Some(found) => Ok(found.to_path_buf()),
        None => Err(String::from("the package folder above this crate was not found")),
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
    let options = forced_act_options(
        &command,
        DEFAULT_NAME,
        default_log_dir().as_str(),
    );
    // The backend resolves before any step validation, as the TypeScript's
    // module-level `guestBackend()` does.
    let raw_backend: Option<&str> =
        command.flags.backend.first().map(|word| return word.as_str());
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
