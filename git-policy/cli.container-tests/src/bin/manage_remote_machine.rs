//! Command-line entry for one rented machine call.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's option parsing derive.
///
/// What:
///     `Parser` is clap's derive that reads the process arguments into a struct's fields;
///     its sibling `Command` alone parses no arguments into a record.
/// Why:
///     `Cli::parse()` collects every word after the program name into `words`,
///     which `run_call` then reads as the rented-machine command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::Parser;
/// Import the production hooks of one rented machine call.
///
/// What:
///     `ProductionRemoteMachineHooks` binds the preparation and worktree snapshot steps
///     to the real preparation script and snapshot helpers over the injected runner.
/// Why:
///     the binary hands one value to `run_call`,
///     so a rented machine is prepared and its snapshot pushed for real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProductionRemoteMachineHooks } from './remote-machine-hooks-production.ts';
/// ```
use git_policy_cli_container_tests::remote_machine_hooks_production::ProductionRemoteMachineHooks;
/// Import the shared rented-machine call,
/// renamed.
///
/// What:
///     `main` is the tested implementation of one rented-machine call:
///     it parses options,
///     may make a machine,
///     run the action and destroy the round's machines.
/// Why:
///     the binary keeps only the process boundary,
///     and calls this renamed `run_call` with the real streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { main as runCall } from './remote-machine-main.ts';
/// ```
use git_policy_cli_container_tests::remote_machine_main::main as run_call;
/// Import the folder the repository root is found from.
///
/// What:
///     `worktree_root` answers the repository root path from this crate's manifest directory,
///     so no working directory matters.
/// Why:
///     `run_call` resolves the repository from that root when it looks at the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { worktreeRoot } from './remote-machine-options.ts';
/// ```
use git_policy_cli_container_tests::remote_machine_options::worktree_root;
/// Import the bounded program runner over the shared supervisor.
///
/// What:
///     `CliRemoteMachineProgramRunner` runs each external command a machine action asks for with its own time bound.
/// Why:
///     `run_call` needs a runner that starts the real backend,
///     preparation script and Git commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliRemoteMachineProgramRunner } from './remote-machine-program-runner.ts';
/// ```
use git_policy_cli_container_tests::remote_machine_program_runner::CliRemoteMachineProgramRunner;
/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream and whose `flush` empties its buffer;
///     its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///     `main` writes the call's report text to standard output and flushes it before returning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::Write;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` turns the call's status number or failure into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///     `Cli` is clap's parsed form of this program's command line:
///     one `words` list holding the rented-machine arguments.
/// Why:
///     clap supplies the program name and help text,
///     while the actual option grammar stays in `remote_machine_main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { words: string[] };
/// ```
#[derive(Parser)]
#[command(
    name = "manage_remote_machine",
    about = "Run one rented machine action or destroy its round's machines"
)]
struct Cli {
    /// Every word after the program name,
    /// hyphens included,
    /// handed whole to the rented-machine call.
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "WORDS"
    )]
    words: Vec<String>,
}

/// What:
///     flush the process's standard output.
/// Why:
///     the call's write closure writes through its own handle,
///     so one flush before exit makes the last written line reach the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write('');
/// ```
fn flush_stdout() {
    let _ = std::io::stdout().flush();
}

/// What:
///     parse the command line,
///     run one rented-machine call with the real runner and hooks,
///     then flush standard output and return the call's status or failure as one `ExitCode`.
/// Why:
///     this is the executable that starts the rented machine action or destroys a round's machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cli = parse(); const result = runCall(cli.words, root); process.exitCode = result.status ?? 1;
/// ```
fn main() -> ExitCode {
    let cli: Cli = Cli::parse();
    let mut runner: CliRemoteMachineProgramRunner = CliRemoteMachineProgramRunner::new();
    let mut hooks: ProductionRemoteMachineHooks = ProductionRemoteMachineHooks::new();
    let root: String = worktree_root();
    let mut report = |line: &str| {
        eprintln!("{line}");
    };
    let mut write = |text: &str| {
        let mut stdout = std::io::stdout();
        let _ = stdout.write_all(text.as_bytes());
    };
    let result = run_call(
        &mut runner,
        &mut hooks,
        cli.words.as_slice(),
        root.as_str(),
        None,
        None,
        None,
        &mut report,
        &mut write,
    );
    flush_stdout();
    return match result {
        Ok(status) => {
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(u8::try_from(status.max(0)).unwrap_or(1))
            }
        }
        Err(failure) => {
            eprintln!("{}: {}", failure.name(), failure.message());
            ExitCode::FAILURE
        }
    };
}
