//! What:
//!  Check one wrapper branch on rented machines and land it when every step is green.
//! Why:
//!  This is the Rust entry for the TypeScript `native:rented:branch` task.
//!  It takes one settings file path after the program name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await main({ argv: process.argv.slice(2) });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's derive parser.
///
/// What:
///     `Parser` derives one typed command line from a struct.
///     Its sibling the manual argv scanner delays usage errors until runtime.
/// Why:
///     the Rust branch check parses its settings word with clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Parser } from 'clap';
/// ```
use clap::Parser;
/// Import the branch check main function and options.
///
/// What:
///     `main` and `BranchRunOptions` run one branch check end to end.
///     Their sibling the TypeScript `main` exported the same flow.
/// Why:
///     the entry reads options and prints the returned status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { main, WORKTREE_ROOT } from './native-rented-branch.ts';
/// ```
use git_policy_cli_container_tests::remote_branch::{
    BranchRunOptions,
    default_repository_root,
    main as run_branch_check,
    sleep_milliseconds,
    system_now_milliseconds,
};
/// Import the branch command seam and production runner.
///
/// What:
///     `PlainRemoteBranchCommands` runs Git,
///     mvm,
///     Node task and landing commands.
///     Its sibling test stand-ins answer from memory.
/// Why:
///     the binary needs the real program runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRentedTaskInWorktree } from './native-rented-branch-task.ts';
/// ```
use git_policy_cli_container_tests::remote_branch_commands::{
    BranchEnvironment,
    PlainRemoteBranchCommands,
};
/// Import the exit code type.
///
/// What:
///     `ExitCode` returns a typed process status after output flushes.
///     Its sibling `std::process::exit` skips destructors.
/// Why:
///     the binary returns the branch check's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// The parsed command line of the branch check.
#[derive(Debug, Parser)]
#[command(
    name = "check_remote_branch",
    about = "Check one wrapper branch on rented machines and land it when every step is green"
)]
struct BranchCheckArguments {
    /// The settings file path,
    /// optional so main keeps its usage sentence.
    #[arg(value_name = "SETTINGS_JSON")]
    words: Vec<String>,
}

/// Print an error the way the TypeScript wrapper prints a caught error name and message.
fn report_error(error: &git_policy_cli_container_tests::remote_branch_error::RemoteBranchError) {
    // What: `eprintln!` writes the class name and sentence to standard error.
    // Why:  the TypeScript entry printed a caught error and exited one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(caughtValueStack(error));
    // ```
    eprintln!("{}: {}", error.name(), error.message());
}

/// Run the branch check and convert its result into a process exit code.
fn main_entry() -> ExitCode {
    // What: `arguments` parses the command line with clap.
    // Why:  a typed parser owns usage errors and positional words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = process.argv.slice(2);
    // ```
    let arguments: BranchCheckArguments = BranchCheckArguments::parse();
    // What: `commands` is the production command runner.
    // Why:  every Git, mvm and landing call starts real programs with deadlines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commands = { runTask: runRentedTaskInWorktree, ... };
    // ```
    let commands: PlainRemoteBranchCommands = PlainRemoteBranchCommands::new();
    // What: `environment` copies the process environment once.
    // Why:  the check resolves MVM_BACKEND and passes it to every child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = process.env;
    // ```
    let environment: BranchEnvironment = BranchEnvironment::from_process();
    // What: `print` writes one line to standard output.
    // Why:  the branch check prints every step, listing and landing heading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(line);
    // ```
    let print = |line: String| {
        println!("{line}");
    };
    // What: `now` and `sleep` are the production clock and waiter.
    // Why:  printed line times and waits use the real wall clock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // now = Date.now; sleep = wait;
    // ```
    let mut now = || return system_now_milliseconds();
    let mut sleep = |milliseconds: u64| {
        sleep_milliseconds(milliseconds);
    };
    // What: `options` holds the production defaults and the caller's settings word.
    // Why:  tests replace the same fields while the binary uses real worktree defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { root: WORKTREE_ROOT, environment, print, now, sleep };
    // ```
    let mut options = BranchRunOptions {
        root: default_repository_root(),
        environment,
        landing_command: None,
        print: &print,
        now: &mut now,
        sleep: &mut sleep,
        log_directory: None,
    };
    return match run_branch_check(arguments.words.as_slice(), &commands, &mut options) {
        Ok(status) => {
            // What: `u8::try_from` converts the status to an exit code.
            // Why:  the branch check returns zero or one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exitCode = status;
            // ```
            ExitCode::from(u8::try_from(status).unwrap_or(1))
        }
        Err(error) => {
            report_error(&error);
            ExitCode::from(1)
        }
    };
}

/// Start the branch check binary.
fn main() -> ExitCode {
    // What: `main_entry` returns the process exit code.
    // Why:  Rust calls main once and flushes standard streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = await main({ argv });
    // ```
    return main_entry();
}
