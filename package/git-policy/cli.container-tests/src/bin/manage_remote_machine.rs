//! Command-line entry for one rented machine call.

use clap::Parser;
use git_policy_cli_container_tests::remote_machine_hooks_production::ProductionRemoteMachineHooks;
use git_policy_cli_container_tests::remote_machine_main::main as run_call;
use git_policy_cli_container_tests::remote_machine_options::worktree_root;
use git_policy_cli_container_tests::remote_machine_program_runner::CliRemoteMachineProgramRunner;
use std::io::Write;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "manage_remote_machine",
    about = "Run one rented machine action or destroy its round's machines"
)]
struct Cli {
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, value_name = "WORDS")]
    words: Vec<String>,
}

fn flush_stdout() {
    let _ = std::io::stdout().flush();
}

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
