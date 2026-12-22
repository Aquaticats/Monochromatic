//! `wfwc`:
//! everything the Windows Firewall does,
//! from one command.

/// Printing helpers,
/// declared first because later modules use their macros.
#[macro_use]
mod output;

/// The command line's shape.
mod args;
/// `allow` and `block`.
mod cmd_allow;
/// `backup`.
mod cmd_backup;
/// `blocked`.
mod cmd_blocked;
/// `enable`,
/// `disable`,
/// `remove`,
/// `edit` and `undo`.
mod cmd_change;
/// `edit`.
mod cmd_edit;
/// Folder rules.
mod cmd_folders;
/// `history`,
/// `logs` and `ports`.
mod cmd_history;
/// `lockdown`,
/// `unlock`,
/// `default`,
/// `firewall` and `network`.
mod cmd_posture;
/// `rules`.
mod cmd_rules;
/// `service`.
mod cmd_service;
/// `service status`.
mod cmd_service_status;
/// `show`.
mod cmd_show;
/// `status`.
mod cmd_status;
/// `undo`.
mod cmd_undo;
/// `why`.
mod cmd_why;
/// Applying changes,
/// asking first and recording them.
mod confirm;
/// Running again as administrator.
mod elevate;
/// The Event Log source.
mod event_source;
/// Talking to the service.
mod ipc_client;
/// The machine PATH.
mod path_variable;
/// JSON output shapes.
mod reports;
/// `setup` and `uninstall`.
mod setup;
/// Reading what a person typed as a port,
/// program or folder.
mod target;

use clap::{
    CommandFactory,
    Parser,
};
use wfwc_core::backend_com::ComFirewall;
use wfwc_core::error::WfwcError;

use crate::args::{
    Cli,
    Command,
};

/// Status for a command line that could not be understood.
const USAGE_STATUS: i32 = 2;

fn main() {
    let cli = Cli::parse();
    if let Some(operation) = cli.needs_admin()
        && !wfwc_core::elevation::is_elevated()
    {
        run_elevated(operation);
    }
    match run(&cli) {
        Ok(()) => {}
        Err(WfwcError::NotElevated(operation)) => run_elevated(operation),
        Err(error) => {
            output::error(&error.to_string());
            std::process::exit(1);
        }
    }
}

/// Run the same command line again as administrator and end with its status.
fn run_elevated(operation: &str) -> ! {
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

/// Carry out one parsed command.
fn run(cli: &Cli) -> wfwc_core::Result<()> {
    let json = cli.json;
    let Some(command) = &cli.command else {
        return cmd_status::run(&ComFirewall::new()?, json);
    };
    // These work even when the firewall service cannot be reached.
    match command {
        Command::Setup(args) => return setup::run(args),
        Command::Uninstall(args) => return setup::uninstall(args),
        Command::Service(args) => return cmd_service::run(args, json),
        Command::Logs(args) => return cmd_history::logs(args, json),
        Command::Completions {
            shell,
        } => {
            clap_complete::generate(*shell, &mut Cli::command(), "wfwc", &mut std::io::stdout());
            return Ok(());
        }
        _ => {}
    }
    // Holds COM open on this thread for as long as the command runs.
    let firewall = ComFirewall::new()?;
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
        Command::Sync(args) => cmd_folders::sync(&firewall, args, json),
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
