//! A disposable probe for the production machine operations that read the
//! process search path or install signal handlers.
//! It never changes host state and runs only the named operation.

use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};
use std::process::ExitCode;
use std::time::Duration;

use clap::{
    Parser,
    Subcommand,
};

use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_machine_operations::RemoteGateMachineOperations;
use git_policy_cli_container_tests::remote_verdict_production_machine::SystemMachineOperations;

#[derive(Debug, Parser)]
#[command(
    name = "remote-verification-machine-probe",
    about = "Runs one production machine operation in a disposable probe."
)]
struct Probe {
    #[command(subcommand)]
    command: ProbeCommand,
}

#[derive(Debug, Subcommand)]
enum ProbeCommand {
    Snapshot {
        #[arg(long)]
        name: String,
        #[arg(long)]
        backend: String,
        #[arg(long)]
        log_dir: PathBuf,
        #[arg(long)]
        root: PathBuf,
    },
    Interrupt {
        #[arg(long)]
        name: String,
        #[arg(long)]
        backend: String,
        #[arg(long)]
        log_dir: PathBuf,
    },
}

fn failure(error: &RemoteVerdictError) -> ExitCode {
    eprintln!("{}: {}", error.name(), error.message());
    return ExitCode::FAILURE;
}

fn backend_of(word: &str) -> GuestBackend {
    return match resolve_guest_backend(Some(word), None) {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            std::process::exit(1);
        }
    };
}

fn snapshot(
    name: &str,
    backend_word: &str,
    log_dir: &Path,
    root: &Path,
) -> ExitCode {
    let backend: GuestBackend = backend_of(backend_word);
    let chosen = GuestFacts {
        name: name.to_owned(),
        log_dir: log_dir.to_string_lossy().into_owned(),
    };
    let machine = SystemMachineOperations::new();
    return match machine.push_the_gate_snapshot(&chosen, &backend, root) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failure(&error),
    };
}

fn interrupt(
    name: &str,
    backend_word: &str,
    log_dir: &Path,
) -> ExitCode {
    let backend: GuestBackend = backend_of(backend_word);
    let chosen = GuestFacts {
        name: name.to_owned(),
        log_dir: log_dir.to_string_lossy().into_owned(),
    };
    let machine = SystemMachineOperations::new();
    let _watch = match machine.announce_the_machine_on_interrupt(&chosen, &backend) {
        Ok(watch) => watch,
        Err(error) => return failure(&error),
    };
    let mut stdout = std::io::stdout();
    let _ = stdout.write_all(b"ready\n");
    let _ = stdout.flush();
    loop {
        std::thread::sleep(Duration::from_secs(60));
    }
}

fn main() -> ExitCode {
    let probe = Probe::parse();
    return match probe.command {
        ProbeCommand::Snapshot {
            name,
            backend,
            log_dir,
            root,
        } => snapshot(name.as_str(), backend.as_str(), log_dir.as_path(), root.as_path()),
        ProbeCommand::Interrupt {
            name,
            backend,
            log_dir,
        } => interrupt(name.as_str(), backend.as_str(), log_dir.as_path()),
    };
}
