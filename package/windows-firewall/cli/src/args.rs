//! The command tree.
//! Doc comments on these items are the `--help` text.

// What: imports the sibling command argument module by path.
// Why: the subcommand argument types live in their own file.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as commands from './args_commands';
// ```
/// Arguments of the individual commands.
#[path = "args_commands.rs"]
mod commands;

// What: re-exports every command argument type from the sibling module.
// Why: command handlers import all argument types from `crate::args`.
//
// In TS you'd write (pseudocode):
// ```ts
// export * from './args_commands';
// ```
/// Re-exports the command argument types.
pub use commands::*;

// What: imports `AnsiColor` and `Styles` from clap's styling module.
// Why: the help text uses coloured headers, usage, literals and placeholders.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AnsiColor, Styles } from 'clap';
// ```
/// Builds the help text colours.
use clap::builder::styling::{
    AnsiColor,
    Styles,
};
// What: imports `Parser` and `Subcommand` from clap; they are the derive traits for the top-level parser and its subcommands.
// Why: `Cli` derives `Parser` and `Command` derives `Subcommand`.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Parser, Subcommand } from 'clap';
// ```
/// Provides the clap derive traits.
use clap::{
    Parser,
    Subcommand,
};

// What: `const STYLES` holds clap's help-text colour styles.
// Why: every help page uses the same green headers, cyan literals and placeholder colour.
//
// In TS you'd write (pseudocode):
// ```ts
// const STYLES = styles.header('green').usage('green').literal('cyan').placeholder('cyan');
// ```
/// Colours of the help text.
const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Green.on_default().bold())
    .usage(AnsiColor::Green.on_default().bold())
    .literal(AnsiColor::Cyan.on_default().bold())
    .placeholder(AnsiColor::Cyan.on_default());

// What: `const EXAMPLES` holds the example block shown under the command list.
// Why: the examples show the most common commands with their real syntax.
//
// In TS you'd write (pseudocode):
// ```ts
// const EXAMPLES = 'Examples:\n  wfwc ...';
// ```
/// Examples shown under the command list.
const EXAMPLES: &str = "Examples:
  wfwc                                 what is going on
  wfwc allow 6739 --from lan           let the local network reach a port
  wfwc block \"C:\\Games\\Some Game\"      keep a folder's programs offline
  wfwc why 6739                        why can't something reach this port?
  wfwc blocked                         what did the firewall refuse?
  wfwc undo                            take back the last change";

// What: `struct Cli` is the parsed top-level command line.
// Why: clap fills one struct with the global flag and the optional chosen subcommand.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Cli { json: boolean; command: Command | null }
// ```
/// See and control the Windows Firewall.
#[derive(Parser, Debug)]
#[command(name = "wfwc", version, styles = STYLES, after_help = EXAMPLES)]
pub struct Cli {
    // What: `pub json: bool` is the global `--json` flag.
    // Why: every command checks it to print JSON instead of terminal text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // json: boolean;
    // ```
    /// Print machine-readable JSON.
    #[arg(long, global = true)]
    pub json: bool,

    // What: `pub command: Option<Command>` holds the chosen subcommand when one was given.
    // Why: no subcommand means the default status overview.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command: Command | null;
    // ```
    /// The chosen subcommand when one was given.
    #[command(subcommand)]
    pub command: Option<Command>,
}

// What: `enum Command` lists every subcommand wfwc can run.
// Why: clap builds the command tree and `main` dispatches every variant.
//
// In TS you'd write (pseudocode):
// ```ts
// type Command = { kind: 'Status' } | { kind: 'Allow'; args: TargetArgs } | ...;
// ```
/// Everything wfwc can do.
#[derive(Subcommand, Debug)]
pub enum Command {
    // What: `Status` is the default overview command, also reachable under the alias `doctor`.
    // Why: running `wfwc` with no subcommand shows the overview.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Status' }
    // ```
    /// Show the firewall's state and what needs attention (the default).
    #[command(alias = "doctor")]
    Status,
    // What: `Allow(TargetArgs)` lets a port, program or folder through.
    // Why: the person needs one command to create allow rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Allow'; target: TargetArgs }
    // ```
    /// Let a port,
    /// program or folder through.
    Allow(/** Holds the target options for allow. */ TargetArgs),
    // What: `Block(TargetArgs)` keeps a port, program or folder off the network.
    // Why: the opposite of allow needs the same target options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Block'; target: TargetArgs }
    // ```
    /// Keep a port,
    /// program or folder off the network.
    Block(/** Holds the target options for block. */ TargetArgs),
    // What: `Why(WhyArgs)` explains whether a port or program can be reached and what decides it.
    // Why: blocked traffic needs a diagnostic answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Why'; args: WhyArgs }
    // ```
    /// Explain whether a port or program can be reached,
    /// and what decides it.
    Why(/** Holds the options for why. */ WhyArgs),
    // What: `Blocked(BlockedArgs)` lists refused connections and can allow one.
    // Why: the security log becomes an actionable numbered list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Blocked'; args: BlockedArgs }
    // ```
    /// List connections the firewall refused,
    /// and allow one.
    Blocked(/** Holds the options for blocked. */ BlockedArgs),
    // What: `Rules(RulesArgs)` lists port, program and folder rules.
    // Why: one listing shows every kind of rule with filters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Rules'; args: RulesArgs }
    // ```
    /// List rules:
    /// ports,
    /// programs and folders.
    Rules(/** Holds the filter options for rules. */ RulesArgs),
    // What: `Show { rule }` shows everything about one rule.
    // Why: detailed inspection needs one rule query field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Show'; rule: string }
    // ```
    /// Show everything about one rule.
    Show {
        // What: `rule: String` is the rule id, name or program path; its sibling `&str` would borrow.
        // Why: clap owns the parsed argument string in this field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rule: string;
        // ```
        /// Rule id,
        /// name or program path.
        rule: String,
    },
    // What: `Enable(SelectArgs)` switches a rule on.
    // Why: enabling uses the shared rule selector.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Enable'; args: SelectArgs }
    // ```
    /// Switch a rule on.
    Enable(/** Holds the rule selection options. */ SelectArgs),
    // What: `Disable(SelectArgs)` switches a rule off without deleting it.
    // Why: temporary disabling should keep the rule definition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Disable'; args: SelectArgs }
    // ```
    /// Switch a rule off without deleting it.
    Disable(/** Holds the rule selection options. */ SelectArgs),
    // What: `Remove(SelectArgs)` deletes a rule.
    // Why: removing uses the same selector as enable and disable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Remove'; args: SelectArgs }
    // ```
    /// Delete a rule.
    Remove(/** Holds the rule selection options. */ SelectArgs),
    // What: `Edit(EditArgs)` changes a rule in place.
    // Why: one command changes action, ports, addresses, profiles and name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Edit'; args: EditArgs }
    // ```
    /// Change a rule.
    Edit(/** Holds the edit options. */ EditArgs),
    // What: `Undo(UndoArgs)` takes back the last rule change.
    // Why: recorded changes should be reversible from the command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Undo'; args: UndoArgs }
    // ```
    /// Take back the last rule change.
    Undo(/** Holds the undo options. */ UndoArgs),
    // What: `Sync(ApplyArgs)` reconciles folder rules now.
    // Why: a person can trigger the sweep without waiting for the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Sync'; args: ApplyArgs }
    // ```
    /// Look through folder rules again now.
    Sync(/** Holds the shared change options. */ ApplyArgs),
    // What: `Ports` shows programs waiting for connections and who can reach them.
    // Why: the listening view has no options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Ports' }
    // ```
    /// Show which programs are waiting for connections,
    /// and who can reach them.
    Ports,
    // What: `History(LimitArgs)` shows recent firewall changes.
    // Why: recent changes made by any program are useful context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'History'; args: LimitArgs }
    // ```
    /// Show recent firewall changes,
    /// including those made by other programs.
    History(/** Holds the count option. */ LimitArgs),
    // What: `Logs(LimitArgs)` shows what the background service wrote.
    // Why: service logs are the first place to check a reconciler problem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Logs'; args: LimitArgs }
    // ```
    /// Show what the wfwc background service did.
    Logs(/** Holds the count option. */ LimitArgs),
    // What: `Network(NetworkArgs)` shows or sets whether a network is public or private.
    // Why: the network category changes which firewall profile applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Network'; args: NetworkArgs }
    // ```
    /// Show or set whether a network is public or private.
    Network(/** Holds the network options. */ NetworkArgs),
    // What: `Firewall(FirewallArgs)` turns the firewall on or off.
    // Why: each profile's firewall enabled state can be changed through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Firewall'; args: FirewallArgs }
    // ```
    /// Turn the firewall on or off.
    Firewall(/** Holds the firewall options. */ FirewallArgs),
    // What: `Default(DefaultArgs)` shows or sets what happens to connections no rule covers.
    // Why: the default action for each direction and profile is the firewall's fallback policy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Default'; args: DefaultArgs }
    // ```
    /// Show or set what happens to connections no rule covers.
    Default(/** Holds the default options. */ DefaultArgs),
    // What: `Lockdown(/** Holds the lockdown options. */ LockdownArgs)` blocks every outgoing connection that is not allowed.
    // Why: a one-command outbound lockdown needs readiness checks and confirmation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Lockdown'; args: ApplyArgs }
    // ```
    /// Block every outgoing connection that is not allowed.
    Lockdown(/** Holds the lockdown options. */ LockdownArgs),
    // What: `Unlock(ApplyArgs)` restores the defaults saved before wfwc changed them.
    // Why: lockdown and default changes should be reversible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Unlock'; args: ApplyArgs }
    // ```
    /// Put the defaults back as they were before wfwc changed them.
    Unlock(/** Holds the shared change options. */ ApplyArgs),
    // What: `Backup(BackupArgs)` saves, restores or resets the whole firewall configuration.
    // Why: configuration-level backup uses Windows' own export format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Backup'; args: BackupArgs }
    // ```
    /// Save,
    /// restore or reset the whole firewall configuration.
    Backup(/** Holds the backup options. */ BackupArgs),
    // What: `Setup(SetupArgs)` installs wfwc, its service and refused-connection recording.
    // Why: first-time setup should be one command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Setup'; args: SetupArgs }
    // ```
    /// Install wfwc,
    /// its background service and the record of refused connections.
    Setup(/** Holds the setup options. */ SetupArgs),
    // What: `Uninstall(ApplyArgs)` removes the service and the PATH entry from Windows.
    // Why: removal keeps rules and settings while stopping the background work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Uninstall'; args: ApplyArgs }
    // ```
    /// Remove wfwc's background service and PATH entry.
    Uninstall(/** Holds the shared change options. */ ApplyArgs),
    // What: `Service(ServiceArgs)` controls the background service.
    // Why: install, uninstall, start, stop and status live under one subcommand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Service'; args: ServiceArgs }
    // ```
    /// Control the background service.
    Service(/** Holds the service options. */ ServiceArgs),
    // What: `Completions { shell }` prints tab-completion code for a shell.
    // Why: shells need generated completion scripts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Completions'; shell: Shell }
    // ```
    /// Print tab-completion code for a shell.
    Completions {
        // What: `shell: clap_complete::Shell` is the chosen shell whose completion script prints; its siblings are the other shell variants in that enum.
        // Why: clap_complete generates the script matching the named shell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shell: Shell;
        // ```
        /// Which shell.
        shell: clap_complete::Shell,
    },
}

// What: `impl Cli` holds the elevation requirement check for a parsed command.
// Why: main asks it before opening COM whether the command needs Administrator.
//
// In TS you'd write (pseudocode):
// ```ts
// namespace Cli { export function needsAdmin(cli: Cli): string | null; }
// ```
/// Elevation requirements of the parsed command.
impl Cli {
    // What: `fn needs_admin` returns the operation label when the parsed command needs Administrator and `None` for previews and read-only commands.
    // Why: main elevates before running a writing command and lets read-only commands run unelevated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function needsAdmin(): string | null;
    // ```
    /// What the command will do,
    /// when it needs an administrator.
    /// Previews need none.
    pub fn needs_admin(&self) -> Option<&'static str> {
        // `let Some(command) = &self.command else { return None; };` borrows the chosen subcommand or returns no elevation need for the default overview.
        let Some(command) = &self.command else {
            return None;
        };
        // What: `match command` inspects every subcommand variant and returns an optional static operation label; `(!a.apply.dry_run).then_some(...)` returns `Some` only for a real change and `None` for a preview.
        // Why: previews and read-only commands must run without elevation while writes re-run elevated with a clear label.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (command.kind) { ... }
        // ```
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
            Command::Lockdown(a) => (!a.apply.dry_run).then_some("changing the firewall"),
            Command::Unlock(a) | Command::Uninstall(a) => {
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
