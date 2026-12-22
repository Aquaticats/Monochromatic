//! The command tree.
//! Doc comments on these items are the `--help` text.

/// Arguments of the individual commands.
#[path = "args_commands.rs"]
mod commands;

pub use commands::*;

use clap::builder::styling::{
    AnsiColor,
    Styles,
};
use clap::{
    Parser,
    Subcommand,
};

/// Colours of the help text.
const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Green.on_default().bold())
    .usage(AnsiColor::Green.on_default().bold())
    .literal(AnsiColor::Cyan.on_default().bold())
    .placeholder(AnsiColor::Cyan.on_default());

/// Examples shown under the command list.
const EXAMPLES: &str = "Examples:
  wfwc                                 what is going on
  wfwc allow 6739 --from lan           let the local network reach a port
  wfwc block \"C:\\Games\\Some Game\"      keep a folder's programs offline
  wfwc why 6739                        why can't something reach this port?
  wfwc blocked                         what did the firewall refuse?
  wfwc undo                            take back the last change";

/// See and control the Windows Firewall.
#[derive(Parser, Debug)]
#[command(name = "wfwc", version, styles = STYLES, after_help = EXAMPLES)]
pub struct Cli {
    /// Print machine-readable JSON.
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Everything wfwc can do.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Show the firewall's state and what needs attention (the default).
    #[command(alias = "doctor")]
    Status,
    /// Let a port,
    /// program or folder through.
    Allow(TargetArgs),
    /// Keep a port,
    /// program or folder off the network.
    Block(TargetArgs),
    /// Explain whether a port or program can be reached,
    /// and what decides it.
    Why(WhyArgs),
    /// List connections the firewall refused,
    /// and allow one.
    Blocked(BlockedArgs),
    /// List rules:
    /// ports,
    /// programs and folders.
    Rules(RulesArgs),
    /// Show everything about one rule.
    Show {
        /// Rule id,
        /// name or program path.
        rule: String,
    },
    /// Switch a rule on.
    Enable(SelectArgs),
    /// Switch a rule off without deleting it.
    Disable(SelectArgs),
    /// Delete a rule.
    Remove(SelectArgs),
    /// Change a rule.
    Edit(EditArgs),
    /// Take back the last rule change.
    Undo(UndoArgs),
    /// Look through folder rules again now.
    Sync(ApplyArgs),
    /// Show which programs are waiting for connections,
    /// and who can reach them.
    Ports,
    /// Show recent firewall changes,
    /// including those made by other programs.
    History(LimitArgs),
    /// Show what the wfwc background service did.
    Logs(LimitArgs),
    /// Show or set whether a network is public or private.
    Network(NetworkArgs),
    /// Turn the firewall on or off.
    Firewall(FirewallArgs),
    /// Show or set what happens to connections no rule covers.
    Default(DefaultArgs),
    /// Block every outgoing connection that is not allowed.
    Lockdown(ApplyArgs),
    /// Put the defaults back as they were before wfwc changed them.
    Unlock(ApplyArgs),
    /// Save,
    /// restore or reset the whole firewall configuration.
    Backup(BackupArgs),
    /// Install wfwc,
    /// its background service and the record of refused connections.
    Setup(SetupArgs),
    /// Remove wfwc's background service and installed files.
    Uninstall(ApplyArgs),
    /// Control the background service.
    Service(ServiceArgs),
    /// Print tab-completion code for a shell.
    Completions {
        /// Which shell.
        shell: clap_complete::Shell,
    },
}

impl Cli {
    /// What the command will do,
    /// when it needs an administrator.
    /// Previews need none.
    pub fn needs_admin(&self) -> Option<&'static str> {
        let Some(command) = &self.command else {
            return None;
        };
        return match command {
            Command::Allow(a) | Command::Block(a) => {
                (!a.apply.dry_run).then_some("changing firewall rules")
            }
            Command::Enable(a) | Command::Disable(a) | Command::Remove(a) => {
                (!a.apply.dry_run).then_some("changing firewall rules")
            }
            Command::Edit(a) => (!a.apply.dry_run).then_some("changing a firewall rule"),
            Command::Undo(a) => (!a.list).then_some("undoing a change"),
            Command::Blocked(_) => Some("reading refused connections"),
            Command::Sync(a) => (!a.dry_run).then_some("updating folder rules"),
            Command::Network(a) => a.category.map(|_| return "changing the network type"),
            Command::Firewall(a) => a.state.map(|_| return "turning the firewall on or off"),
            Command::Default(a) => a.action.map(|_| return "changing the default"),
            Command::Lockdown(a) | Command::Unlock(a) | Command::Uninstall(a) => {
                (!a.dry_run).then_some("changing the firewall")
            }
            Command::Backup(_) => Some("saving or restoring the firewall"),
            Command::Setup(_) => Some("setting up wfwc"),
            Command::Service(a) => a.changes().then_some("controlling the service"),
            Command::Status
            | Command::Why(_)
            | Command::Rules(_)
            | Command::Show {
                ..
            }
            | Command::Ports
            | Command::History(_)
            | Command::Logs(_)
            | Command::Completions {
                ..
            } => None,
        };
    }
}
