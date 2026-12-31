//! The rented gate command line:
//! clap flags and the real call lifecycle.
//! Machine and preparation operations whose modules are concurrent are bound
//! through typed integration points that refuse instead of pretending success.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the process argument and environment readers.
///
/// What:
///     `env` reads the process arguments,
///     `env::var_os` reads a variable that may not be UTF-8,
///     and `env::var` reads one text variable;
///     its sibling `std::env::args` panics on a non-UTF-8 argument.
/// Why:
///     `main` gathers the raw arguments and `environment_of_process` reads `HOME` and the mvm switches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2); process.env.HOME;
/// ```
use std::env;
/// Import the owned path type.
///
/// What:
///     `PathBuf` is an owned growable filesystem path;
///     its sibling `Path` is a borrowed view that cannot be stored in a record.
/// Why:
///     the gate call record keeps the repository root,
///     the log folder and the provider records folder as `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` turns the gate call's status into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Import clap's argument action and parsing derive.
///
/// What:
///     `ArgAction::Append` makes one option repeatable and collect its words into a list,
///     `ArgAction::SetTrue` makes a flag a boolean,
///     and `Parser` derives the option reader from a struct;
///     their sibling `ArgAction::Set` would keep only the last repeated word.
/// Why:
///     `RunRemoteGateCommand` reads repeated `--backend`,
///     `--prefix`,
///     `--flavor` and deadline options
///     and the `--keep-machine` flag from the call's raw arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command, Option } from 'commander';
/// ```
use clap::{
    ArgAction,
    Parser,
};

/// Import the provider records folder finder.
///
/// What:
///     `provider_records_folder` answers where the machine provider keeps its records,
///     overridden by `MVM_PROVIDER_RECORDS_DIR` or under the account's home.
/// Why:
///     `environment_of_process` gives the gate call the folder this run reads its provider records from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { providerRecordsFolder } from './guest-options-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::provider_records_folder;
/// Import the process console the gate call answers through.
///
/// What:
///     `ProcessConsole` is this process's own standard output and error with the system clock;
///     its sibling a captured console is for tests that compare lines.
/// Why:
///     `run_command_line` hands one to the gate call so its lines reach the caller's terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProcessConsole } from './remote-verdict-console.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_console::ProcessConsole;
/// Import the refusal type of a rented gate call.
///
/// What:
///     `RemoteVerdictError` is one refusal with its stable class name and sentence.
/// Why:
///     `run_command_line` answers clap's error for a bad command line as one,
///     and `main` prints its sentence to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RemoteVerdictError } from './remote-verdict-error.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
/// Import the repository checkout root finder.
///
/// What:
///     `worktree_root` answers the repository root folder from this crate's manifest directory,
///     so no working directory matters.
/// Why:
///     the gate call record names the checkout root the call runs against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { worktreeRoot } from './remote-verdict-evidence.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_evidence::worktree_root;
/// Import the gate call's inputs and its tested implementation.
///
/// What:
///     `RemoteGateCall` is one call's arguments and host-side inputs,
///     `RemoteGateEnvironment` the environment values it reads,
///     and `remote_gate_main` runs the whole call and answers its status;
///     their siblings are the machine operations the call stages use.
/// Why:
///     `run_command_line` builds one call record and hands it to `remote_gate_main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remoteGateMain } from './remote-verdict-gate.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
    remote_gate_main,
};
/// Import the production machine operations of the gate command.
///
/// What:
///     `SystemMachineOperations` makes,
///     lists and destroys the rented machines through the real tools.
/// Why:
///     `run_command_line` hands it to the gate call,
///     so this binary runs the real lifecycle rather than a scripted stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SystemMachineOperations } from './remote-verdict-production-machine.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_production_machine::SystemMachineOperations;
/// Import the crate folder and log folder helpers.
///
/// What:
///     `crate_directory` answers this crate's own folder,
///     and `default_log_dir_of` the host-side log folder a call inside it keeps.
/// Why:
///     `default_log_directory` derives the gate call's log folder from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { crateDirectory, defaultLogDirOf } from './remote-verdict-program.ts';
/// ```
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
    /// End every machine of the round's prefix for destroy,
    /// instead of only the named round.
    #[arg(long = "all", action = ArgAction::SetTrue)]
    all: bool,
    /// Step word and machine name words.
    /// The three words a gate gives its own checks call:
    /// the gate machine it runs beside,
    #[arg(long = "beside-gate", value_name = "MACHINE", hide = true)]
    beside_gate: Option<String>,
    /// the commit the gate runs,
    #[arg(long = "commit", value_name = "COMMIT", hide = true)]
    commit: Option<String>,
    /// and the remote it is fetched from.
    #[arg(long = "remote-url", value_name = "URL", hide = true)]
    remote_url: Option<String>,
    /// The step and the machine's name.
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
    // A checks call beside a gate is ended when that gate is,
    // even by a kill the gate cannot answer:
    // the kernel sends this process the signal when its parent dies.
    if parsed.beside_gate.is_some() {
        rustix::process::set_parent_process_death_signal(Some(rustix::process::Signal::TERM))
            .map_err(|error| return RemoteVerdictError::plain(error.to_string()))?;
    }
    let _parsed_fields = (
        parsed.commit.is_some(),
        parsed.remote_url.is_some(),
        parsed.backend.len(),
        parsed.prefix.len(),
        parsed.flavor.len(),
        parsed.checks_deadline_seconds.len(),
        parsed.keep_machine,
        parsed.all,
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

/// What:
///     read the process arguments,
///     run the gate command line with the real machine operations and stream console,
///     and answer its status;
///     a refusal prints its sentence to standard error and answers one.
/// Why:
///     this is the executable a round runs to start one rented gate call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = runCommandLine(process.argv.slice(2)); process.exitCode = status;
/// ```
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
