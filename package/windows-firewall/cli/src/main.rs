//! What:
//! `wfwc` is the command-line front end for the Windows Firewall.
//! Why:
//! one entry point parses options,
//! re-runs elevated when needed and dispatches each command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function main(): void;
//! ```

/// What:
/// `mod output` declares the printing-helper module and `#[macro_use]` makes its `outln!` macro available below.
/// Why:
/// printing helpers are declared first because later modules use their macros.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as output from './output';
/// ```
#[macro_use]
mod output;

/// What:
/// `mod args` declares the command tree module.
/// Why:
/// `main` parses the CLI through the types defined there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cli } from './args';
/// ```
mod args;
/// What:
/// `mod cmd_allow` declares the `allow` and `block` command handlers.
/// Why:
/// `main` dispatches both target commands to this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdAllow from './cmd_allow';
/// ```
mod cmd_allow;
/// What:
/// `mod cmd_backup` declares the `backup` command handler.
/// Why:
/// `main` dispatches save,
/// restore and reset to this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdBackup from './cmd_backup';
/// ```
mod cmd_backup;
/// What:
/// `mod cmd_blocked` declares the `blocked` command handler.
/// Why:
/// `main` dispatches refused-connection listings and allows to this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdBlocked from './cmd_blocked';
/// ```
mod cmd_blocked;
/// What:
/// `mod cmd_change` declares the `enable`,
/// `disable`,
/// `remove`,
/// `edit` and `undo` helpers.
/// Why:
/// `main` sends the rule-changing commands through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdChange from './cmd_change';
/// ```
mod cmd_change;
/// What:
/// `mod cmd_edit` declares the `edit` command handler.
/// Why:
/// `main` dispatches rule editing here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdEdit from './cmd_edit';
/// ```
mod cmd_edit;
/// What:
/// `mod cmd_folders` declares folder-rule operations.
/// Why:
/// `allow` and `block` call it for folder targets and `sync` dispatches to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdFolders from './cmd_folders';
/// ```
mod cmd_folders;
/// What:
/// `mod cmd_history` declares the `history`,
/// `logs` and `ports` handlers.
/// Why:
/// `main` dispatches those read-only views here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdHistory from './cmd_history';
/// ```
mod cmd_history;
/// What:
/// `mod cmd_posture` declares the `lockdown`,
/// `unlock`,
/// `default`,
/// `firewall` and `network` handlers.
/// Why:
/// `main` dispatches whole-firewall state commands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdPosture from './cmd_posture';
/// ```
mod cmd_posture;
/// What:
/// `mod cmd_rules` declares the `rules` listing and selection helpers.
/// Why:
/// `main` dispatches `rules` here and other modules use its selection helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdRules from './cmd_rules';
/// ```
mod cmd_rules;
/// What:
/// `mod cmd_service` declares the `service` command and shared service helpers.
/// Why:
/// `main` dispatches service actions and other commands check whether the service is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdService from './cmd_service';
/// ```
mod cmd_service;
/// What:
/// `mod cmd_service_status` declares the `service status` handler.
/// Why:
/// `cmd_service` calls it for the status subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdServiceStatus from './cmd_service_status';
/// ```
mod cmd_service_status;
/// What:
/// `mod cmd_show` declares the `show` command handler.
/// Why:
/// `main` dispatches detailed rule display here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdShow from './cmd_show';
/// ```
mod cmd_show;
/// What:
/// `mod cmd_status` declares the default overview command.
/// Why:
/// `main` runs it when no subcommand was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdStatus from './cmd_status';
/// ```
mod cmd_status;
/// `sync`.
mod cmd_sync;
/// What:
/// `mod cmd_undo` declares the `undo` command handler.
/// Why:
/// `main` dispatches undo and its list mode here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdUndo from './cmd_undo';
/// ```
mod cmd_undo;
/// What:
/// `mod cmd_why` declares the `why` command handler.
/// Why:
/// `main` dispatches reachability explanations here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cmdWhy from './cmd_why';
/// ```
mod cmd_why;
/// What:
/// `mod confirm` declares applying changes,
/// asking first and recording them.
/// Why:
/// command modules share its confirmation and journal helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as confirm from './confirm';
/// ```
mod confirm;
/// What:
/// `mod elevate` declares running the command again as administrator.
/// Why:
/// `main` calls it when a command needs elevation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as elevate from './elevate';
/// ```
mod elevate;
/// What:
/// `mod event_source` declares the Event Log source registration helpers.
/// Why:
/// service installation and removal call it to keep event messages readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as eventSource from './event_source';
/// ```
mod event_source;
/// What:
/// `mod ipc_client` declares the client for talking to the service.
/// Why:
/// status,
/// service start and folder sync call the service through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ipcClient from './ipc_client';
/// ```
mod ipc_client;
/// What:
/// `mod path_variable` declares the machine-wide `PATH` helpers.
/// Why:
/// setup and uninstall add or remove the install folder through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pathVariable from './path_variable';
/// ```
mod path_variable;
/// What:
/// `mod reports` declares the JSON output record shapes.
/// Why:
/// commands build their `--json` output from these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as reports from './reports';
/// ```
mod reports;
/// What:
/// `mod setup` declares the `setup` and `uninstall` handlers.
/// Why:
/// `main` dispatches installation lifecycle commands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as setup from './setup';
/// ```
mod setup;
/// What:
/// `mod target` declares parsing of a typed port,
/// program or folder.
/// Why:
/// `allow`,
/// `block` and `why` share that target parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as target from './target';
/// ```
mod target;

/// What:
/// imports `CommandFactory` and `Parser` from the `clap` command-line library;
/// `Parser` builds and parses the CLI type and `CommandFactory` exposes the generated command metadata.
/// Why:
/// `Cli::parse` parses the process arguments and `Cli::command` feeds shell completion generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandFactory, Parser } from 'clap';
/// ```
use clap::{
    CommandFactory,
    Parser,
};
/// What:
/// imports `ComFirewall`,
/// the real COM-backed firewall implementation.
/// Why:
/// main constructs it before dispatching commands that touch the firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComFirewall } from './backend_com';
/// ```
use wfwc_core::backend_com::ComFirewall;
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `NotElevated` variant triggers re-running as administrator.
/// Why:
/// main needs to distinguish an elevation failure from a normal error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;

/// What:
/// imports `Cli` and `Command`,
/// the parsed top-level type and its subcommand enum.
/// Why:
/// `main` and `run` read the parsed options through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cli, Command } from './args';
/// ```
use crate::args::{
    Cli,
    Command,
};

/// What:
/// `USAGE_STATUS: i32` is the exit status for a command line that could not be understood.
/// Why:
/// `main` returns status 2 on an internal dispatch miss,
/// matching clap's usage error status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USAGE_STATUS = 2;
/// ```
const USAGE_STATUS: i32 = 2;

/// What:
/// `fn main` parses the command line,
/// re-runs elevated when needed and prints any final error.
/// Why:
/// every command's result funnels through one exit-status and error-printing path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void;
/// ```
fn main() {
    // `Cli::parse()` reads process arguments and returns the parsed struct; a usage error exits before returning.
    let cli = Cli::parse();
    // What: `if let Some(operation) = cli.needs_admin() && !wfwc_core::elevation::is_elevated()` extracts the admin reason and checks elevation.
    // Why: a command that needs Administrator re-runs through `elevate` before touching the firewall.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const op = cli.needsAdmin();
    // if (op && !isElevated()) runElevated(op);
    // ```
    if let Some(operation) = cli.needs_admin()
        && !wfwc_core::elevation::is_elevated()
    {
        run_elevated(operation);
    }
    // `match run(&cli)` handles success, the NotElevated error by elevating, and every other error by printing and exiting 1.
    match run(&cli) {
        Ok(()) => {}
        Err(WfwcError::NotElevated(operation)) => run_elevated(operation),
        Err(error) => {
            output::error(&error.to_string());
            std::process::exit(1);
        }
    }
}

/// What:
/// `fn run_elevated` re-runs the same command line as administrator and exits with its status.
/// Why:
/// Windows 11's `sudo.exe` can elevate for the person instead of telling them to open another terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runElevated(operation: string): never;
/// ```
fn run_elevated(operation: &str) -> ! {
    // `match elevate::retry_with_sudo(operation)` handles either the child's exit code or the reason elevation was unavailable.
    match elevate::retry_with_sudo(operation) {
        elevate::Outcome::Ran(code) => std::process::exit(code),
        elevate::Outcome::Unavailable(why) => {
            output::error(&format!(
                "{operation} needs an administrator\n{why}\nhint: open a terminal as administrator and run it again"
            ));
            std::process::exit(1);
        }
    }
}

/// What:
/// `fn run` carries out one parsed command and returns its result.
/// Why:
/// dispatch lives in one place so commands that work without COM can run before COM is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(cli: Cli): void;
/// ```
fn run(cli: &Cli) -> wfwc_core::Result<()> {
    // `let json = cli.json` copies the global flag; `let Some(command) = &cli.command else { ... }` borrows the optional subcommand and handles its absence.
    let json = cli.json;
    let Some(command) = &cli.command else {
        // `ComFirewall::new()?` opens COM and `&ComFirewall` borrows it for the status command; `?` returns early on failure.
        return cmd_status::run(&ComFirewall::new()?, json);
    };
    // These work even when the firewall service cannot be reached.
    // `match command { Command::Setup(args) => ... }` dispatches the commands that must run without opening COM.
    match command {
        Command::Setup(args) => return setup::run(args),
        Command::Uninstall(args) => return setup::uninstall(args),
        Command::Service(args) => return cmd_service::run(args, json),
        Command::Logs(args) => return cmd_history::logs(args, json),
        Command::Completions {
            shell,
        } => {
            // `*shell` copies the shell enum; `&mut Cli::command()` borrows the generated command; `&mut std::io::stdout()` writes completions to stdout.
            clap_complete::generate(*shell, &mut Cli::command(), "wfwc", &mut std::io::stdout());
            return Ok(());
        }
        _ => {}
    }
    // Holds COM open on this thread for as long as the command runs.
    // `ComFirewall::new()?` creates the firewall value; the `?` returns early if COM cannot be opened.
    let firewall = ComFirewall::new()?;
    // `return match command { ... }` dispatches every remaining command against the borrowed firewall; the final arm reports an internal dispatch miss.
    return match command {
        Command::Status => cmd_status::run(&firewall, json),
        Command::Allow(args) => {
            cmd_allow::run(&firewall, args, wfwc_core::model::Action::Allow, json)
        }
        Command::Block(args) => {
            cmd_allow::run(&firewall, args, wfwc_core::model::Action::Block, json)
        }
        Command::Why(args) => cmd_why::run(&firewall, args, json),
        Command::Blocked(args) => cmd_blocked::run(&firewall, args, json),
        Command::Rules(args) => cmd_rules::list(&firewall, args, json),
        Command::Show {
            rule,
        } => cmd_show::show(&firewall, rule, json),
        Command::Enable(args) => cmd_change::set_enabled(&firewall, args, true, json),
        Command::Disable(args) => cmd_change::set_enabled(&firewall, args, false, json),
        Command::Remove(args) => cmd_change::remove(&firewall, args, json),
        Command::Edit(args) => cmd_edit::edit(&firewall, args, json),
        Command::Undo(args) => cmd_undo::undo(&firewall, args, json),
        Command::Sync(args) => cmd_sync::sync(&firewall, args, json),
        Command::Ports => cmd_history::ports(&firewall, json),
        Command::History(args) => cmd_history::history(args, json),
        Command::Network(args) => cmd_posture::network(args, json),
        Command::Firewall(args) => cmd_posture::firewall(&firewall, args, json),
        Command::Default(args) => cmd_posture::default_action(&firewall, args, json),
        Command::Lockdown(args) => cmd_posture::lockdown(&firewall, args, json),
        Command::Unlock(args) => cmd_posture::unlock(&firewall, args, json),
        Command::Backup(args) => cmd_backup::run(args, json),
        Command::Setup(_)
        | Command::Uninstall(_)
        | Command::Service(_)
        | Command::Logs(_)
        | Command::Completions {
            ..
        } => {
            output::error("this command was already handled");
            std::process::exit(USAGE_STATUS);
        }
    };
}
