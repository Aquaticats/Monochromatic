//! A disposable probe for the production machine operations that read the
//! process search path or install signal handlers.
//! It never changes host state and runs only the named operation.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream and whose `flush` empties its buffer;
///     its sibling `println!` would add a newline on the process's own stream.
/// Why:
///     `interrupt` writes the `ready` line and flushes it before it holds,
///     so the control knows the announcement is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write('ready\n');
/// ```
use std::io::Write;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned growable one;
///     their sibling `String` cannot join or split path components.
/// Why:
///     the `--log-dir` and `--root` options are owned `PathBuf`s in the command record
///     and are lent as `Path` to the two operation functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` answers the chosen operation's outcome as the process status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;
/// Import the duration type of the hold loop.
///
/// What:
///     `Duration` is a length of time in seconds and nanoseconds,
///     not a moment on the clock;
///     its sibling `Instant` marks a moment.
/// Why:
///     `interrupt` sleeps in `Duration::from_secs(60)` steps while it holds the machine until a signal ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setInterval(() => {}, 60_000);
/// ```
use std::time::Duration;

/// Import clap's top-level and nested command parsing derives.
///
/// What:
///     `Parser` derives the option reader of the top-level struct,
///     and `Subcommand` derives the reading of a nested command enum whose variants are the subcommand words;
///     their sibling `Command` builds a parser by hand.
/// Why:
///     `Probe::parse()` reads either `snapshot` or `interrupt` with its long options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::{
    Parser,
    Subcommand,
};

/// Import the resolved backend record.
///
/// What:
///     `GuestBackend` is the resolved renting backend a machine call runs over;
///     its sibling `GuestBackendKind` is just its word.
/// Why:
///     `backend_of` and the machine operations exchange this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './guest-options-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the backend word resolver.
///
/// What:
///     `resolve_guest_backend` turns a backend word (or an environment value) into a `GuestBackend`,
///     or refuses an unknown word.
/// Why:
///     `backend_of` resolves the `--backend` word and prints the refusal when it is unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend } from './guest-options-backend-resolution.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
/// Import the chosen machine facts.
///
/// What:
///     `GuestFacts` is the chosen machine's name and its host-side log folder.
/// Why:
///     `snapshot` and `interrupt` fill one from the options to name the machine they act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestFacts = { name: string; logDir: string };
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the refusal type of a rented gate call.
///
/// What:
///     `RemoteVerdictError` is one refusal with its stable class name and sentence.
/// Why:
///     `failure` prints it as the class name,
///     a colon and the sentence,
///     and `backend_of` prints one from the resolver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RemoteVerdictError } from './remote-verdict-error.ts';
/// ```
/// Import the words and interface of a checks call.
use git_policy_cli_container_tests::remote_verdict_checks_machine::{
    ChecksMachineRequest,
    RunningChecks,
    checks_machine_name_of,
};
/// Import the production child process of a checks call.
use git_policy_cli_container_tests::remote_verdict_checks_process::{
    ChecksProcess,
    repository_checks_call_bounds,
};
/// Import the refusal the operations answer with.
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
/// Import the machine operations trait.
///
/// What:
///     `RemoteGateMachineOperations` is the trait that declares the machine calls the gate stages make
///     (among them the snapshot push and the interrupt announcement);
///     its sibling the production struct alone would not expose those methods.
/// Why:
///     the trait must be in scope for `SystemMachineOperations`' methods to be called here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RemoteGateMachineOperations } from './remote-verdict-machine-operations.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_machine_operations::RemoteGateMachineOperations;
/// Import the production machine operations.
///
/// What:
///     `SystemMachineOperations` pushes snapshots and installs interrupt announcements through the real machine tools.
/// Why:
///     `snapshot` and `interrupt` construct one and call the operation they probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SystemMachineOperations } from './remote-verdict-production-machine.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_production_machine::SystemMachineOperations;

/// What:
///     `Probe` is the probe's parsed command line:
///     the one subcommand that names the operation to run.
/// Why:
///     `Probe::parse()` selects one of the two operations from the process arguments,
///     and clap supplies the usage text and a refusal for an unknown word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Probe = { command: ProbeCommand };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "remote-verification-machine-probe",
    about = "Runs one production machine operation in a disposable probe."
)]
struct Probe {
    /// The subcommand word and its long options:
    /// either `snapshot` or `interrupt`.
    #[command(subcommand)]
    command: ProbeCommand,
}

/// What:
///     `ProbeCommand` is the two machine operations this probe exposes:
///     pushing the gate snapshot into a named machine,
///     and installing the interrupt announcement on a named machine.
/// Why:
///     each variant holds just the options its operation needs,
///     so a missing option is a parse refusal before any machine is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeCommand = { kind: 'snapshot'; name: string; backend: string; logDir: string; root: string } | { kind: 'interrupt'; name: string; backend: string; logDir: string };
/// ```
#[derive(Debug, Subcommand)]
enum ProbeCommand {
    /// Push the worktree snapshot into the named machine and answer the result.
    Snapshot {
        /// The machine name to push the snapshot into.
        #[arg(long)]
        name: String,
        /// The backend word the machine was rented on.
        #[arg(long)]
        backend: String,
        /// The host-side log folder the machine facts name.
        #[arg(long)]
        log_dir: PathBuf,
        /// The worktree root folder whose snapshot is pushed into the machine.
        #[arg(long)]
        root: PathBuf,
    },
    /// Install the interrupt announcement on the named machine and then hold until a signal ends the process.
    Interrupt {
        /// The machine name the announcement is installed on.
        #[arg(long)]
        name: String,
        /// The backend word the named machine lives on.
        #[arg(long)]
        backend: String,
        /// The host-side log folder that identifies the machine's files.
        #[arg(long)]
        log_dir: PathBuf,
    },
    /// Stand as a gate with a checks call beside it,
    /// until a signal ends it.
    InterruptGate {
        /// The gate machine's name.
        #[arg(long)]
        name: String,
        /// The provider's word.
        #[arg(long)]
        backend: String,
        /// The folder of the call's host logs.
        #[arg(long)]
        log_dir: PathBuf,
        /// The shell script that stands in for the checks call.
        #[arg(long)]
        checks_script: String,
        /// Whether the gate keeps its machine.
        #[arg(long)]
        keep_machine: bool,
    },
}

/// What:
///  `interrupt_gate` arms the production watch as a gate does,
///  starts the stand-in checks call as a gate does and waits.
/// Why:
///  a test sends the signal and reads what the watch ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function interruptGate(name, backend, logDir, checksScript, keepMachine): never
/// ```
fn interrupt_gate(
    name: &str,
    backend_word: &str,
    log_dir: &Path,
    checks_script: &str,
    keep_machine: bool,
) -> ExitCode {
    let backend: GuestBackend = backend_of(backend_word);
    let chosen = GuestFacts {
        name: name.to_owned(),
        log_dir: log_dir.to_string_lossy().into_owned(),
    };
    let machine = SystemMachineOperations::new();
    // `match` takes the watch or returns the failure.
    let watch = match machine.announce_the_machine_on_interrupt(&chosen, &backend) {
        Ok(watch) => watch,
        Err(error) => return failure(&error),
    };
    watch.destroy_on_interrupt(keep_machine);
    let request = ChecksMachineRequest {
        name: checks_machine_name_of(name),
        log_dir: chosen.log_dir.clone(),
        words: vec![String::from("-c"), checks_script.to_owned()],
    };
    let mut checks: ChecksProcess = match ChecksProcess::start(
        Path::new("/bin/sh"),
        &request,
        repository_checks_call_bounds(),
    ) {
        Ok(started) => started,
        Err(reason) => {
            eprintln!("{reason}");
            return ExitCode::FAILURE;
        }
    };
    watch.end_the_checks_on_interrupt(&request.name, checks.process_group());
    // The stand-in says it is ready through the marker a checks call writes.
    let _had = checks.wait_until_the_machine_is_had();
    let mut stdout = std::io::stdout();
    let _ = stdout.write_all(b"ready\n");
    let _ = stdout.flush();
    loop {
        std::thread::sleep(Duration::from_secs(60));
    }
}

/// What:
///     print one refusal as the class name,
///     a colon and its sentence to standard error,
///     and answer failure.
/// Why:
///     both operations turn a refused machine call into one printed line and status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${error.name}: ${error.message}`); return 1;
/// ```
fn failure(error: &RemoteVerdictError) -> ExitCode {
    eprintln!("{}: {}", error.name(), error.message());
    return ExitCode::FAILURE;
}

/// What:
///     resolve one backend word into a `GuestBackend`;
///     an unknown word prints its refusal and ends the process with status one.
/// Why:
///     both operations take the backend as a word and need the resolved record for the machine calls.
/// Gotcha:
///     an unknown word ends the process rather than answering a refusal to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function backendOf(word: string): GuestBackend { try { return resolveGuestBackend(word); } catch (e) { console.error(...); process.exit(1); } }
/// ```
fn backend_of(word: &str) -> GuestBackend {
    return match resolve_guest_backend(Some(word), None) {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            std::process::exit(1);
        }
    };
}

/// What:
///     build the machine facts from the options and ask the production machine operations
///     to push the gate snapshot into that machine.
/// Why:
///     this is the disposable probe for the production snapshot push,
///     so a control can run the real operation in a process of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const machine = new SystemMachineOperations();
/// machine.pushTheGateSnapshot({ name, logDir }, backend, root);
/// ```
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

/// What:
///     install the production interrupt announcement on the named machine,
///     write and flush the `ready` line,
///     then sleep in one-minute steps until a signal ends the process.
/// Why:
///     a signal handler belongs to the whole process,
///     so a control starts this probe to see the announcement in a process of its own.
/// The announcement is dropped when the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watch = machine.announceTheMachineOnInterrupt(facts, backend);
/// process.stdout.write('ready\n');
/// setInterval(() => {}, 60_000);
/// ```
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

/// What:
///     parse the command line and run the chosen operation (`snapshot` or `interrupt`),
///     answering its exit status.
/// Why:
///     this is the executable the machine-operation controls start,
///     so each runs one real production operation in a disposable process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const probe = parse(); process.exitCode = probe.command.kind === 'snapshot' ? snapshot(...) : interrupt(...);
/// ```
fn main() -> ExitCode {
    let probe = Probe::parse();
    return match probe.command {
        ProbeCommand::Snapshot {
            name,
            backend,
            log_dir,
            root,
        } => snapshot(
            name.as_str(),
            backend.as_str(),
            log_dir.as_path(),
            root.as_path(),
        ),
        ProbeCommand::Interrupt {
            name,
            backend,
            log_dir,
        } => interrupt(name.as_str(), backend.as_str(), log_dir.as_path()),
        ProbeCommand::InterruptGate {
            name,
            backend,
            log_dir,
            checks_script,
            keep_machine,
        } => interrupt_gate(
            name.as_str(),
            backend.as_str(),
            log_dir.as_path(),
            checks_script.as_str(),
            keep_machine,
        ),
    };
}
