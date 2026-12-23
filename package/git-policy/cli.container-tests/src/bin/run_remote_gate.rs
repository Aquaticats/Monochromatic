//! The rented gate command line:
//! clap flags and the real call lifecycle.
//! Machine and preparation operations whose modules are concurrent are bound
//! through typed integration points that refuse instead of pretending success.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{
    ArgAction,
    Parser,
};

use git_policy_cli_container_tests::guest_options_backend::provider_records_folder;
use git_policy_cli_container_tests::remote_verdict_console::ProcessConsole;
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_evidence::worktree_root;
use git_policy_cli_container_tests::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
    remote_gate_main,
};
use git_policy_cli_container_tests::remote_verdict_production_machine::SystemMachineOperations;
use git_policy_cli_container_tests::remote_verdict_program::{
    crate_directory,
    default_log_dir_of,
};

/// The command line flags of the rented gate call.
#[derive(Debug, Parser)]
#[command(
    name = "run_remote_gate",
    about = "Runs one rented gate call: gate, checks or destroy.",
    disable_version_flag = true
)]
struct RunRemoteGateCommand {
    /// The backend word,
    /// repeated only when the caller repeats it.
    #[arg(
        long = "backend",
        value_name = "BACKEND",
        action = ArgAction::Append,
        allow_hyphen_values = true
    )]
    backend: Vec<String>,
    /// The round's two-letter machine prefix.
    #[arg(
        long = "prefix",
        value_name = "PREFIX",
        action = ArgAction::Append,
        allow_hyphen_values = true
    )]
    prefix: Vec<String>,
    /// The provider catalogue size,
    /// on OVHcloud only.
    #[arg(
        long = "flavor",
        value_name = "FLAVOR",
        action = ArgAction::Append,
        allow_hyphen_values = true
    )]
    flavor: Vec<String>,
    /// Seconds each Rust check may run.
    #[arg(
        long = "checks-deadline-seconds",
        value_name = "SECONDS",
        action = ArgAction::Append,
        allow_hyphen_values = true
    )]
    checks_deadline_seconds: Vec<String>,
    /// Keep the machine after the call,
    /// for a caller that will use it again at once.
    #[arg(long = "keep-machine", action = ArgAction::SetTrue)]
    keep_machine: bool,
    /// Step word and machine name words.
    #[arg(value_name = "WORDS")]
    words: Vec<String>,
}

/// The environment values the command reads.
fn environment_of_process() -> RemoteGateEnvironment {
    let home: PathBuf = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let override_value: Option<String> = env::var("MVM_PROVIDER_RECORDS_DIR").ok();
    let records: PathBuf = provider_records_folder(home.as_path(), override_value.as_deref());
    return RemoteGateEnvironment {
        backend_env: env::var("MVM_BACKEND").ok(),
        ovh_flavor_env: env::var("MVM_OVH_FLAVOR").ok(),
        provider_records_directory: records,
    };
}

/// The log folder of a real call.
fn default_log_directory() -> PathBuf {
    return PathBuf::from(default_log_dir_of(crate_directory().as_path()));
}

/// Parse the command line with clap and run the real lifecycle.
fn run_command_line(raw_args: &[String]) -> Result<i32, RemoteVerdictError> {
    let mut words: Vec<String> = Vec::with_capacity(raw_args.len() + 1);
    words.push(String::from("run_remote_gate"));
    words.extend(raw_args.iter().cloned());
    let parsed = match RunRemoteGateCommand::try_parse_from(words) {
        Ok(parsed) => parsed,
        Err(error) => {
            if error.use_stderr() {
                return Err(RemoteVerdictError::plain(error.to_string()));
            }
            print!("{error}");
            return Ok(0);
        }
    };
    let _parsed_fields = (
        parsed.backend.len(),
        parsed.prefix.len(),
        parsed.flavor.len(),
        parsed.checks_deadline_seconds.len(),
        parsed.keep_machine,
        parsed.words.len(),
    );
    let call = RemoteGateCall {
        argv: raw_args.to_vec(),
        root: worktree_root(),
        log_dir: default_log_directory(),
        commit_source: None,
        environment: environment_of_process(),
    };
    let machine: SystemMachineOperations = SystemMachineOperations::new();
    let mut console: ProcessConsole = ProcessConsole;
    return remote_gate_main(&machine, &call, &mut console);
}

fn main() -> ExitCode {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    match run_command_line(raw_args.as_slice()) {
        Ok(status) => {
            let code: u8 = u8::try_from(status).unwrap_or(1);
            return ExitCode::from(code);
        }
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    }
}
