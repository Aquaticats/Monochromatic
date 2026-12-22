//! Arguments of the individual commands.

// What: imports `PathBuf`, the owned growable filesystem path whose sibling `Path` is a borrowed slice.
// Why: `setup --prefix` and `backup` file options store owned paths.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PathBuf } from 'std/path';
// ```
/// Owned filesystem paths.
use std::path::PathBuf;

// What: imports `Args`, `Subcommand` and `ValueEnum` from clap; they are derive traits for argument groups, subcommands and enumerated option values.
// Why: the argument structs and enums below derive those traits.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Args, Subcommand, ValueEnum } from 'clap';
// ```
/// Provides the clap derive traits.
use clap::{
    Args,
    Subcommand,
    ValueEnum,
};

// What: `struct ApplyArgs` holds the flags every changing command shares.
// Why: dry-run and yes are flattened into every command that can preview or confirm.
//
// In TS you'd write (pseudocode):
// ```ts
// interface ApplyArgs { dryRun: boolean; yes: boolean }
// ```
/// Options every changing command takes.
#[derive(Args, Debug, Clone, Default)]
pub struct ApplyArgs {
    // What: `pub dry_run: bool` is the `--dry-run` flag.
    // Why: a preview prints what would change without writing anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dryRun: boolean;
    // ```
    /// Show what would change and stop.
    #[arg(long)]
    pub dry_run: bool,
    // What: `pub yes: bool` is the `--yes` flag.
    // Why: scripts and repeated runs can skip the interactive prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // yes: boolean;
    // ```
    /// Do not ask for confirmation.
    #[arg(long, short = 'y')]
    pub yes: bool,
}

// What: `struct TargetArgs` holds the options for `allow` and `block`.
// Why: both commands accept a target, direction, address, profile, name and folder options.
//
// In TS you'd write (pseudocode):
// ```ts
// interface TargetArgs { target: string; inbound: boolean; outbound: boolean; from: string | null; profile: ProfileArg[]; name: string | null; noSubfolders: boolean; exclude: string[]; ext: string[]; force: boolean; apply: ApplyArgs }
// ```
/// `allow` and `block`.
#[derive(Args, Debug)]
pub struct TargetArgs {
    // What: `pub target: String` is the typed port, program or folder target; its sibling `&str` would borrow.
    // Why: clap owns the parsed argument text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // target: string;
    // ```
    /// A port (22,
    /// 6739/tcp,
    /// 53/udp),
    /// a program file or a folder.
    pub target: String,
    // What: `pub inbound: bool` is the `--in` flag.
    // Why: it restricts the rule to connections coming in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // inbound: boolean;
    // ```
    /// Only connections coming in.
    #[arg(long = "in", conflicts_with = "outbound")]
    pub inbound: bool,
    // What: `pub outbound: bool` is the `--out` flag.
    // Why: it restricts the rule to connections going out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // outbound: boolean;
    // ```
    /// Only connections going out.
    #[arg(long = "out")]
    pub outbound: bool,
    // What: `pub from: Option<String>` is the optional `--from` address word or list; `Some` carries text and `None` uses the default.
    // Why: a rule can limit who may connect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // from: string | null;
    // ```
    /// Who may connect:
    /// `lan` for the local network,
    /// or addresses such as 192.0.2.0/24.
    #[arg(long, value_name = "ADDRESSES")]
    pub from: Option<String>,
    // What: `pub profile: Vec<ProfileArg>` is a growable list of selected profiles; its siblings are `&[ProfileArg]` and `[ProfileArg; N]`.
    // Why: clap can repeat or comma-split the profile option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // profile: ProfileArg[];
    // ```
    /// Network types the rule covers.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub profile: Vec<ProfileArg>,
    // What: `pub name: Option<String>` is the optional remembered rule or folder name.
    // Why: a person can give a rule a readable label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // name: string | null;
    // ```
    /// Name to remember the rule or folder by.
    #[arg(long)]
    pub name: Option<String>,
    // What: `pub no_subfolders: bool` is the folder-only flag that stops recursion.
    // Why: a folder rule can cover only the top folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noSubfolders: boolean;
    // ```
    /// Folders only:
    /// do not look inside subfolders.
    #[arg(long, help_heading = "Folder options")]
    pub no_subfolders: bool,
    // What: `pub exclude: Vec<String>` is a growable list of exclusion patterns; its siblings are `&[String]` and `[String; N]`.
    // Why: a folder rule can skip files matching repeated patterns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // exclude: string[];
    // ```
    /// Folders only:
    /// skip files matching this pattern (repeatable).
    #[arg(long, value_name = "PATTERN", help_heading = "Folder options")]
    pub exclude: Vec<String>,
    // What: `pub ext: Vec<String>` is a growable list of program file extensions; its siblings are `&[String]` and `[String; N]`.
    // Why: clap comma-splits repeated extension values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ext: string[];
    // ```
    /// Folders only:
    /// file types that count as programs.
    #[arg(
        long,
        value_delimiter = ',',
        value_name = "EXT",
        help_heading = "Folder options"
    )]
    pub ext: Vec<String>,
    // What: `pub force: bool` is the folder-only override flag.
    // Why: sensitive roots need an explicit override.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // force: boolean;
    // ```
    /// Folders only:
    /// allow watching a folder such as C:\Windows.
    #[arg(long, help_heading = "Folder options")]
    pub force: bool,
    // What: `pub apply: ApplyArgs` is the flattened shared dry-run and yes options.
    // Why: `allow` and `block` take those flags too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // apply: ApplyArgs;
    // ```
    /// Shared options for changing commands.
    #[command(flatten)]
    pub apply: ApplyArgs,
}

// What: `struct WhyArgs` holds the target and direction options for `why`.
// Why: the diagnostic command asks about a port or program and optionally outgoing traffic.
//
// In TS you'd write (pseudocode):
// ```ts
// interface WhyArgs { target: string; outbound: boolean }
// ```
/// `why`.
#[derive(Args, Debug)]
pub struct WhyArgs {
    // What: `pub target: String` is the typed port or program target.
    // Why: the question names what should be reachable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // target: string;
    // ```
    /// A port (22,
    /// 6739/tcp,
    /// 53/udp) or a program file.
    pub target: String,
    // What: `pub outbound: bool` is the `--out` flag.
    // Why: the same question can be asked for outgoing traffic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // outbound: boolean;
    // ```
    /// Ask about connections going out instead of coming in.
    #[arg(long = "out")]
    pub outbound: bool,
}

// What: `struct BlockedArgs` holds the options for `blocked`.
// Why: it combines an optional subcommand with the time window and filter options.
//
// In TS you'd write (pseudocode):
// ```ts
// interface BlockedArgs { action: BlockedCommand | null; since: string; filter: string | null }
// ```
/// `blocked`.
#[derive(Args, Debug)]
pub struct BlockedArgs {
    // What: `pub action: Option<BlockedCommand>` holds the optional blocked subcommand.
    // Why: no subcommand shows the list while allow, on and off change something.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // action: BlockedCommand | null;
    // ```
    /// The chosen blocked subcommand.
    #[command(subcommand)]
    pub action: Option<BlockedCommand>,
    // What: `pub since: String` is the time window text, defaulting to one hour.
    // Why: the listing can look back over a chosen duration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // since: string;
    // ```
    /// How far back to look,
    /// such as 30m,
    /// 6h or 2d.
    #[arg(long, default_value = "1h", global = true)]
    pub since: String,
    // What: `pub filter: Option<String>` is the optional text filter.
    // Why: a person can narrow the listing to one program, address or port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // filter: string | null;
    // ```
    /// Only entries whose program,
    /// address or port contains this.
    #[arg(long, value_name = "TEXT")]
    pub filter: Option<String>,
}

// What: `enum BlockedCommand` lists what can be done with refused connections.
// Why: listed entries can be allowed, and recording can be turned on or off.
//
// In TS you'd write (pseudocode):
// ```ts
// type BlockedCommand = { kind: 'Allow'; number: number; apply: ApplyArgs } | { kind: 'On' } | { kind: 'Off' };
// ```
/// What to do with refused connections.
#[derive(Subcommand, Debug)]
pub enum BlockedCommand {
    // What: `Allow` is the variant that creates a rule for entry number N.
    // Why: the listing's number identifies what to allow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Allow'; number: number; apply: ApplyArgs }
    // ```
    /// Allow what entry number N of the list was trying to do.
    Allow {
        // What: `number: usize` is the printed entry number; its siblings are `u32` and `u64`.
        // Why: vector indexing uses `usize`, so the list lookup needs that width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // number: number;
        // ```
        /// Number shown by `wfwc blocked`.
        number: usize,
        // What: `apply: ApplyArgs` is the flattened shared dry-run and yes options.
        // Why: allowing an entry supports preview and confirmation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // apply: ApplyArgs;
        // ```
        /// Shared options for changing commands.
        #[command(flatten)]
        apply: ApplyArgs,
    },
    // What: `On` starts recording refused connections.
    // Why: Windows must record them before the listing has data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'On' }
    // ```
    /// Start recording refused connections.
    On,
    // What: `Off` stops recording refused connections.
    // Why: recording can be turned off again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Off' }
    // ```
    /// Stop recording refused connections.
    Off,
}

// What: `struct RulesArgs` holds the filter options for `rules`.
// Why: the listing can search, include built-ins, show only wfwc rules and filter direction or state.
//
// In TS you'd write (pseudocode):
// ```ts
// interface RulesArgs { search: string | null; all: boolean; mine: boolean; inbound: boolean; outbound: boolean; off: boolean }
// ```
/// `rules`.
#[derive(Args, Debug)]
pub struct RulesArgs {
    // What: `pub search: Option<String>` is the optional search text.
    // Why: a query searches rule names and programs, including Windows' own rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // search: string | null;
    // ```
    /// Only rules whose name or program contains this (searches Windows' own too).
    pub search: Option<String>,
    // What: `pub all: bool` includes Windows' shipped rules.
    // Why: the default listing hides hundreds of built-in rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // all: boolean;
    // ```
    /// Include the rules Windows ships.
    #[arg(long)]
    pub all: bool,
    // What: `pub mine: bool` shows only rules wfwc created.
    // Why: a person can review just the rules wfwc manages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mine: boolean;
    // ```
    /// Only rules wfwc created.
    #[arg(long)]
    pub mine: bool,
    // What: `pub inbound: bool` filters to incoming rules.
    // Why: direction is a common way to narrow the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // inbound: boolean;
    // ```
    /// Only incoming rules.
    #[arg(long = "in")]
    pub inbound: bool,
    // What: `pub outbound: bool` filters to outgoing rules.
    // Why: direction is a common way to narrow the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // outbound: boolean;
    // ```
    /// Only outgoing rules.
    #[arg(long = "out")]
    pub outbound: bool,
    // What: `pub off: bool` filters to switched-off rules.
    // Why: disabled rules are easy to forget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // off: boolean;
    // ```
    /// Only switched-off rules.
    #[arg(long)]
    pub off: bool,
}

// What: `struct SelectArgs` holds the options that select existing rules.
// Why: enable, disable and remove share one rule query, every-match flag and apply options.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SelectArgs { rule: string; everyMatch: boolean; apply: ApplyArgs }
// ```
/// Commands that act on existing rules.
#[derive(Args, Debug)]
pub struct SelectArgs {
    // What: `pub rule: String` is the rule id, name, program or folder query.
    // Why: selection accepts any spelling a person copies from the listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rule: string;
    // ```
    /// Rule id,
    /// name,
    /// program or folder.
    pub rule: String,
    // What: `pub every_match: bool` allows acting on several matching rules.
    // Why: an ambiguous query is refused unless this flag is explicit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // everyMatch: boolean;
    // ```
    /// Act on every rule that matches.
    #[arg(long)]
    pub every_match: bool,
    // What: `pub apply: ApplyArgs` is the flattened shared dry-run and yes options.
    // Why: selection commands support preview and confirmation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // apply: ApplyArgs;
    // ```
    /// Shared options for changing commands.
    #[command(flatten)]
    pub apply: ApplyArgs,
}

// What: `struct EditArgs` holds the options that change one rule.
// Why: edit accepts a rule query and optional replacement action, ports, addresses, profiles and name.
//
// In TS you'd write (pseudocode):
// ```ts
// interface EditArgs { rule: string; action: ActionArg | null; port: string | null; from: string | null; profile: ProfileArg[]; name: string | null; apply: ApplyArgs }
// ```
/// `edit`.
#[derive(Args, Debug)]
pub struct EditArgs {
    // What: `pub rule: String` is the rule id, name or program path to change.
    // Why: the command needs to find one existing rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rule: string;
    // ```
    /// Rule id,
    /// name or program path.
    pub rule: String,
    // What: `pub action: Option<ActionArg>` is the optional new allow-or-block action.
    // Why: leaving it absent keeps the rule's current action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // action: ActionArg | null;
    // ```
    /// Allow or block.
    #[arg(long, value_enum)]
    pub action: Option<ActionArg>,
    // What: `pub port: Option<String>` is the optional new port text.
    // Why: leaving it absent keeps the current port fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // port: string | null;
    // ```
    /// Port numbers,
    /// such as 80,443 or 5000-5010.
    #[arg(long)]
    pub port: Option<String>,
    // What: `pub from: Option<String>` is the optional new address word or list.
    // Why: leaving it absent keeps the current remote addresses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // from: string | null;
    // ```
    /// Who the other side may be:
    /// `lan`,
    /// `any` or addresses.
    #[arg(long, value_name = "ADDRESSES")]
    pub from: Option<String>,
    // What: `pub profile: Vec<ProfileArg>` is a growable list of new profiles; its siblings are `&[ProfileArg]` and `[ProfileArg; N]`.
    // Why: the option can be repeated or comma-split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // profile: ProfileArg[];
    // ```
    /// Network types the rule covers.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub profile: Vec<ProfileArg>,
    // What: `pub name: Option<String>` is the optional new rule name.
    // Why: leaving it absent keeps the current name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // name: string | null;
    // ```
    /// New name.
    #[arg(long)]
    pub name: Option<String>,
    // What: `pub apply: ApplyArgs` is the flattened shared dry-run and yes options.
    // Why: editing supports preview and confirmation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // apply: ApplyArgs;
    // ```
    /// Shared options for changing commands.
    #[command(flatten)]
    pub apply: ApplyArgs,
}

// What: `struct UndoArgs` holds the option for `undo`.
// Why: undo either reverses the last change or lists recorded changes.
//
// In TS you'd write (pseudocode):
// ```ts
// interface UndoArgs { list: boolean }
// ```
/// `undo`.
#[derive(Args, Debug)]
pub struct UndoArgs {
    // What: `pub list: bool` is the `--list` flag.
    // Why: listing is safe to run without elevation while undoing writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list: boolean;
    // ```
    /// Show recorded changes instead of undoing.
    #[arg(long)]
    pub list: bool,
}

// What: `struct LimitArgs` holds the count option shared by `history` and `logs`.
// Why: both listings take one repeatable bounded count.
//
// In TS you'd write (pseudocode):
// ```ts
// interface LimitArgs { limit: number }
// ```
/// Commands that take only a count.
#[derive(Args, Debug)]
pub struct LimitArgs {
    // What: `pub limit: usize` is how many entries to print; its siblings are `u32` and `u64`.
    // Why: vector slicing and length comparisons use `usize`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // limit: number;
    // ```
    /// How many entries.
    #[arg(long, short = 'n', default_value_t = 20)]
    pub limit: usize,
}

// What: `struct NetworkArgs` holds the optional category and network name for `network`.
// Why: the command can show the current network type or set one network by name.
//
// In TS you'd write (pseudocode):
// ```ts
// interface NetworkArgs { category: CategoryArg | null; name: string | null }
// ```
/// `network`.
#[derive(Args, Debug)]
pub struct NetworkArgs {
    // What: `pub category: Option<CategoryArg>` is the optional new network type.
    // Why: absent means show the connected networks instead of changing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // category: CategoryArg | null;
    // ```
    /// Set the network to this type.
    #[arg(value_enum)]
    pub category: Option<CategoryArg>,
    // What: `pub name: Option<String>` is the optional network name.
    // Why: when several networks are connected, the name picks one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // name: string | null;
    // ```
    /// Which network,
    /// when more than one is connected.
    pub name: Option<String>,
}

// What: `struct FirewallArgs` holds the optional on-or-off state and profile subset.
// Why: the command shows state, turns profiles on or off, and supports preview and confirmation.
//
// In TS you'd write (pseudocode):
// ```ts
// interface FirewallArgs { state: SwitchArg | null; profile: ProfileArg[]; apply: ApplyArgs }
// ```
/// `firewall`.
#[derive(Args, Debug)]
pub struct FirewallArgs {
    // What: `pub state: Option<SwitchArg>` is the optional new on-or-off state.
    // Why: absent means show the current firewall state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state: SwitchArg | null;
    // ```
    /// Turn it on or off.
    #[arg(value_enum)]
    pub state: Option<SwitchArg>,
    // What: `pub profile: Vec<ProfileArg>` is a growable list of affected profiles.
    // Why: the option can be repeated or comma-split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // profile: ProfileArg[];
    // ```
    /// Only for these network types.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub profile: Vec<ProfileArg>,
    // What: `pub apply: ApplyArgs` is the flattened shared dry-run and yes options.
    // Why: changing firewall state supports preview and confirmation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // apply: ApplyArgs;
    // ```
    /// Shared options for changing commands.
    #[command(flatten)]
    pub apply: ApplyArgs,
}

// What: `struct DefaultArgs` holds the optional direction, action and profiles for `default`.
// Why: the command shows defaults or sets them for a direction and profile subset.
//
// In TS you'd write (pseudocode):
// ```ts
// interface DefaultArgs { direction: DirectionArg | null; action: ActionArg | null; profile: ProfileArg[]; apply: ApplyArgs }
// ```
/// `default`.
#[derive(Args, Debug)]
pub struct DefaultArgs {
    // What: `pub direction: Option<DirectionArg>` is the optional incoming-or-outgoing direction.
    // Why: the action requires a direction, so clap marks it as required with `requires = "action"`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // direction: DirectionArg | null;
    // ```
    /// Incoming or outgoing connections.
    #[arg(value_enum, requires = "action")]
    pub direction: Option<DirectionArg>,
    // What: `pub action: Option<ActionArg>` is the optional new default action.
    // Why: absent together with direction means show the current defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // action: ActionArg | null;
    // ```
    /// What happens when no rule matches.
    #[arg(value_enum)]
    pub action: Option<ActionArg>,
    // What: `pub profile: Vec<ProfileArg>` is a growable list of affected profiles.
    // Why: the option can be repeated or comma-split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // profile: ProfileArg[];
    // ```
    /// Only for these network types.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub profile: Vec<ProfileArg>,
    // What: `pub apply: ApplyArgs` is the flattened shared dry-run and yes options.
    // Why: changing defaults supports preview and confirmation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // apply: ApplyArgs;
    // ```
    /// Shared options for changing commands.
    #[command(flatten)]
    pub apply: ApplyArgs,
}

// What: `struct BackupArgs` holds the required backup subcommand.
// Why: backup always chooses save, restore or reset.
//
// In TS you'd write (pseudocode):
// ```ts
// interface BackupArgs { action: BackupCommand }
// ```
/// `backup`.
#[derive(Args, Debug)]
pub struct BackupArgs {
    // What: `pub action: BackupCommand` is the chosen backup subcommand.
    // Why: the command has no default operation, so clap requires a subcommand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // action: BackupCommand;
    // ```
    /// The chosen backup subcommand.
    #[command(subcommand)]
    pub action: BackupCommand,
}

// What: `enum BackupCommand` lists what can be done with the whole configuration.
// Why: saving, restoring and resetting each have different options and confirmation needs.
//
// In TS you'd write (pseudocode):
// ```ts
// type BackupCommand = { kind: 'Save'; file: PathBuf } | { kind: 'Restore'; file: PathBuf; apply: ApplyArgs } | { kind: 'Reset'; apply: ApplyArgs };
// ```
/// What to do with the whole configuration.
#[derive(Subcommand, Debug)]
pub enum BackupCommand {
    // What: `Save` writes every rule and setting to a file.
    // Why: a backup file can be restored later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Save'; file: PathBuf }
    // ```
    /// Write every rule and setting to a file.
    Save {
        // What: `file: PathBuf` is the owned destination file path; its sibling `Path` is a borrowed slice.
        // Why: clap parses the argument into an owned path consumed by the command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // file: string;
        // ```
        /// File to create.
        file: PathBuf,
    },
    // What: `Restore` replaces every rule and setting with a saved file.
    // Why: restoring is destructive and needs confirmation options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Restore'; file: PathBuf; apply: ApplyArgs }
    // ```
    /// Replace every rule and setting with a saved file.
    Restore {
        // What: `file: PathBuf` is the owned backup file to read.
        // Why: restore consumes the parsed path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // file: string;
        // ```
        /// File made by `backup save`.
        file: PathBuf,
        // What: `apply: ApplyArgs` is the flattened shared dry-run and yes options.
        // Why: restoring the whole configuration supports preview and confirmation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // apply: ApplyArgs;
        // ```
        /// Shared options for changing commands.
        #[command(flatten)]
        apply: ApplyArgs,
    },
    // What: `Reset` puts Windows' factory firewall settings back.
    // Why: resetting is destructive and needs confirmation options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: 'Reset'; apply: ApplyArgs }
    // ```
    /// Put Windows' factory firewall settings back.
    Reset {
        // What: `apply: ApplyArgs` is the flattened shared dry-run and yes options.
        // Why: resetting supports preview and confirmation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // apply: ApplyArgs;
        // ```
        /// Shared options for changing commands.
        #[command(flatten)]
        apply: ApplyArgs,
    },
}

// What: `struct SetupArgs` holds the install options for `setup`.
// Why: setup can choose a prefix and skip the PATH entry, service or blocked-connection recording.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SetupArgs { prefix: PathBuf | null; noPath: boolean; noService: boolean; noBlockedLog: boolean }
// ```
/// `setup`.
#[derive(Args, Debug)]
pub struct SetupArgs {
    // What: `pub prefix: Option<PathBuf>` is the optional owned install folder.
    // Why: absent means use the default program folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prefix: string | null;
    // ```
    /// Where to install.
    /// Only administrators may be able to write there.
    #[arg(long, value_name = "DIR")]
    pub prefix: Option<PathBuf>,
    // What: `pub no_path: bool` skips modifying the machine PATH.
    // Why: a person can manage PATH by hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noPath: boolean;
    // ```
    /// Leave the PATH variable alone.
    #[arg(long)]
    pub no_path: bool,
    // What: `pub no_service: bool` skips installing the background service.
    // Why: setup can copy binaries and update PATH without registering a service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noService: boolean;
    // ```
    /// Do not install the background service.
    #[arg(long)]
    pub no_service: bool,
    // What: `pub no_blocked_log: bool` skips enabling refused-connection recording.
    // Why: a person may not want the security log audit setting changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noBlockedLog: boolean;
    // ```
    /// Do not record refused connections.
    #[arg(long)]
    pub no_blocked_log: bool,
}

// What: `struct ServiceArgs` holds the optional service subcommand.
// Why: running `wfwc service` with no subcommand shows status.
//
// In TS you'd write (pseudocode):
// ```ts
// interface ServiceArgs { action: ServiceCommand | null }
// ```
/// `service`.
#[derive(Args, Debug)]
pub struct ServiceArgs {
    // What: `pub action: Option<ServiceCommand>` is the optional service subcommand.
    // Why: absent defaults to status in `cmd_service::run`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // action: ServiceCommand | null;
    // ```
    /// The chosen service subcommand.
    #[command(subcommand)]
    pub action: Option<ServiceCommand>,
}

// What: `impl ServiceArgs` holds the state-change query for service arguments.
// Why: `main` needs to know whether a service command writes before choosing elevation.
//
// In TS you'd write (pseudocode):
// ```ts
// namespace ServiceArgs { export function changes(args: ServiceArgs): boolean; }
// ```
/// Service argument helpers.
impl ServiceArgs {
    // What: `fn changes` reports whether the service subcommand changes anything.
    // Why: status alone is read-only and must not ask for elevation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function changes(): boolean { return this.action !== null && this.action.kind !== 'Status'; }
    // ```
    /// Whether this changes anything.
    pub fn changes(&self) -> bool {
        // `matches!(self.action, None | Some(ServiceCommand::Status))` tests the read-only cases and `!` negates them.
        return !matches!(self.action, None | Some(ServiceCommand::Status));
    }
}

// What: `enum ServiceCommand` lists the service operations.
// Why: install, uninstall, start, stop and status are separate subcommands.
//
// In TS you'd write (pseudocode):
// ```ts
// type ServiceCommand = 'Status' | 'Install' | 'Uninstall' | 'Start' | 'Stop';
// ```
/// What to do with the service.
#[derive(Subcommand, Debug, Clone, Copy)]
pub enum ServiceCommand {
    // What: `Status` is the default read-only service action.
    // Why: showing service state needs no elevation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Status'
    // ```
    /// Show whether it runs (the default).
    Status,
    // What: `Install` registers the service with Windows.
    // Why: the service must be registered before it can start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Install'
    // ```
    /// Register it with Windows.
    Install,
    // What: `Uninstall` stops and removes the service.
    // Why: removal cleans up the service registration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Uninstall'
    // ```
    /// Stop and remove it.
    Uninstall,
    // What: `Start` starts the service.
    // Why: installing registers it without starting it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Start'
    // ```
    /// Start it.
    Start,
    // What: `Stop` stops the service.
    // Why: a service can be stopped without being uninstalled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Stop'
    // ```
    /// Stop it.
    Stop,
}

// What: `enum DirectionArg` is the command-line incoming-or-outgoing option enum.
// Why: `default` parses a direction choice from those two variants.
//
// In TS you'd write (pseudocode):
// ```ts
// type DirectionArg = 'In' | 'Out';
// ```
/// Incoming or outgoing.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum DirectionArg {
    // What: `In` is the incoming direction choice.
    // Why: incoming traffic is the default subject of port questions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'In'
    // ```
    /// Incoming.
    In,
    // What: `Out` is the outgoing direction choice.
    // Why: a rule or default can also concern outgoing traffic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Out'
    // ```
    /// Outgoing.
    Out,
}

// What: `enum ActionArg` is the command-line allow-or-block option enum.
// Why: `edit` and `default` parse an action choice from those two variants.
//
// In TS you'd write (pseudocode):
// ```ts
// type ActionArg = 'Allow' | 'Block';
// ```
/// Allow or block.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum ActionArg {
    // What: `Allow` is the let-through action choice.
    // Why: a rule or default can allow traffic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Allow'
    // ```
    /// Let through.
    Allow,
    // What: `Block` is the refuse action choice.
    // Why: a rule or default can refuse traffic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Block'
    // ```
    /// Refuse.
    Block,
}

// What: `enum ProfileArg` is the command-line network-type option enum.
// Why: commands accept one or more of the three profiles or the all shorthand.
//
// In TS you'd write (pseudocode):
// ```ts
// type ProfileArg = 'Domain' | 'Private' | 'Public' | 'All';
// ```
/// A network type.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum ProfileArg {
    // What: `Domain` is the work-domain network type.
    // Why: domain networks often have corporate policy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Domain'
    // ```
    /// Work domain.
    Domain,
    // What: `Private` is the home-or-trusted network type.
    // Why: home networks are usually trusted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Private'
    // ```
    /// Home or trusted.
    Private,
    // What: `Public` is the untrusted network type.
    // Why: public networks should have the strictest rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Public'
    // ```
    /// Untrusted.
    Public,
    // What: `All` selects all three network types at once.
    // Why: a person can write one shorthand instead of three values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'All'
    // ```
    /// All of them.
    All,
}

// What: `enum CategoryArg` is the command-line public-or-private network choice.
// Why: `network` parses whether to mark the network private or public.
//
// In TS you'd write (pseudocode):
// ```ts
// type CategoryArg = 'Private' | 'Public';
// ```
/// Public or private.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum CategoryArg {
    // What: `Private` marks the network as home or trusted.
    // Why: private networks let other devices find this computer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Private'
    // ```
    /// Home or trusted:
    /// other devices may find this computer.
    Private,
    // What: `Public` marks the network as untrusted.
    // Why: public networks should hide the computer more strictly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Public'
    // ```
    /// Untrusted.
    Public,
}

// What: `enum SwitchArg` is the command-line on-or-off choice.
// Why: `firewall` parses whether to turn profiles on or off.
//
// In TS you'd write (pseudocode):
// ```ts
// type SwitchArg = 'On' | 'Off';
// ```
/// On or off.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum SwitchArg {
    // What: `On` turns the selected firewall profiles on.
    // Why: the enabled state is one of two choices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'On'
    // ```
    /// On.
    On,
    // What: `Off` turns the selected firewall profiles off.
    // Why: the disabled state is one of two choices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'Off'
    // ```
    /// Off.
    Off,
}

// What: `impl From<DirectionArg> for Direction` converts the CLI direction enum into the core model enum.
// Why: commands pass parsed options into the engine's own direction type.
//
// In TS you'd write (pseudocode):
// ```ts
// function toDirection(value: DirectionArg): Direction;
// ```
/// Converts the command-line direction choice.
impl From<DirectionArg> for wfwc_core::model::Direction {
    // What: `fn from` maps `DirectionArg::In` and `Out` to the matching core `Direction` variants.
    // Why: the conversion trait lets `way.into()` produce a model direction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value === 'In' ? Direction.In : Direction.Out;
    // ```
    /// Converts one direction choice.
    fn from(value: DirectionArg) -> Self {
        // `match value` covers both variants and returns the matching core enum value.
        return match value {
            DirectionArg::In => Self::In,
            DirectionArg::Out => Self::Out,
        };
    }
}

// What: `impl From<ActionArg> for Action` converts the CLI action enum into the core model enum.
// Why: edit and default pass parsed action choices into the engine's action type.
//
// In TS you'd write (pseudocode):
// ```ts
// function toAction(value: ActionArg): Action;
// ```
/// Converts the command-line action choice.
impl From<ActionArg> for wfwc_core::model::Action {
    // What: `fn from` maps `ActionArg::Allow` and `Block` to the matching core `Action` variants.
    // Why: the conversion trait lets `verdict.into()` produce a model action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value === 'Allow' ? Action.Allow : Action.Block;
    // ```
    /// Converts one action choice.
    fn from(value: ActionArg) -> Self {
        // `match value` covers both variants and returns the matching core enum value.
        return match value {
            ActionArg::Allow => Self::Allow,
            ActionArg::Block => Self::Block,
        };
    }
}

// What: `fn profiles_or` returns the profile set the options name, or `fallback` when none were given.
// Why: commands can parse an optional profile list and fall back to a target-specific default.
//
// In TS you'd write (pseudocode):
// ```ts
// function profilesOr(args: ProfileArg[], fallback: Profiles): Profiles;
// ```
/// The profile set the options name,
/// or `fallback` when none were given.
pub fn profiles_or(
    args: &[ProfileArg],
    fallback: wfwc_core::model::Profiles,
) -> wfwc_core::model::Profiles {
    /// What:
    /// `use wfwc_core::model::Profiles` brings the profile set type into scope.
    /// Why:
    /// the function builds and returns values of that type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { Profiles } from './model';
    /// ```
    /// Brings the profile set type into scope.
    use wfwc_core::model::Profiles;
    if args.is_empty() {
        return fallback;
    }
    // `let mut mask = 0;` starts an empty bit mask; the loop ORs each chosen profile's bits into it.
    let mut mask = 0;
    // `for arg in args` borrows each chosen profile; the match reads each variant's bit mask and `All` returns the complete set early.
    for arg in args {
        mask |= match arg {
            ProfileArg::Domain => Profiles::DOMAIN.0,
            ProfileArg::Private => Profiles::PRIVATE.0,
            ProfileArg::Public => Profiles::PUBLIC.0,
            ProfileArg::All => return Profiles::ALL,
        };
    }
    // `Profiles(mask)` wraps the accumulated bits in the profile set newtype.
    return Profiles(mask);
}
