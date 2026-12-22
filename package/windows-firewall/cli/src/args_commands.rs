//! Arguments of the individual commands.

use std::path::PathBuf;

use clap::{
    Args,
    Subcommand,
    ValueEnum,
};

/// Options every changing command takes.
#[derive(Args, Debug, Clone, Default)]
pub struct ApplyArgs {
    /// Show what would change and stop.
    #[arg(long)]
    pub dry_run: bool,
    /// Do not ask for confirmation.
    #[arg(long, short = 'y')]
    pub yes: bool,
}

/// `allow` and `block`.
#[derive(Args, Debug)]
pub struct TargetArgs {
    /// A port (22,
    /// 6739/tcp,
    /// 53/udp),
    /// a program file or a folder.
    pub target: String,
    /// Only connections coming in.
    #[arg(long = "in", conflicts_with = "outbound")]
    pub inbound: bool,
    /// Only connections going out.
    #[arg(long = "out")]
    pub outbound: bool,
    /// Who may connect:
    /// `lan` for the local network,
    /// or addresses such as 192.0.2.0/24.
    #[arg(long, value_name = "ADDRESSES")]
    pub from: Option<String>,
    /// Network types the rule covers.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub profile: Vec<ProfileArg>,
    /// Name to remember the rule or folder by.
    #[arg(long)]
    pub name: Option<String>,
    /// Folders only:
    /// do not look inside subfolders.
    #[arg(long, help_heading = "Folder options")]
    pub no_subfolders: bool,
    /// Folders only:
    /// skip files matching this pattern (repeatable).
    #[arg(long, value_name = "PATTERN", help_heading = "Folder options")]
    pub exclude: Vec<String>,
    /// Folders only:
    /// file types that count as programs.
    #[arg(
        long,
        value_delimiter = ',',
        value_name = "EXT",
        help_heading = "Folder options"
    )]
    pub ext: Vec<String>,
    /// Folders only:
    /// allow watching a folder such as C:\Windows.
    #[arg(long, help_heading = "Folder options")]
    pub force: bool,
    #[command(flatten)]
    pub apply: ApplyArgs,
}

/// `why`.
#[derive(Args, Debug)]
pub struct WhyArgs {
    /// A port (22,
    /// 6739/tcp,
    /// 53/udp) or a program file.
    pub target: String,
    /// Ask about connections going out instead of coming in.
    #[arg(long = "out")]
    pub outbound: bool,
}

/// `blocked`.
#[derive(Args, Debug)]
pub struct BlockedArgs {
    #[command(subcommand)]
    pub action: Option<BlockedCommand>,
    /// How far back to look,
    /// such as 30m,
    /// 6h or 2d.
    #[arg(long, default_value = "1h", global = true)]
    pub since: String,
    /// Only entries whose program,
    /// address or port contains this.
    #[arg(long, value_name = "TEXT")]
    pub filter: Option<String>,
}

/// What to do with refused connections.
#[derive(Subcommand, Debug)]
pub enum BlockedCommand {
    /// Allow what entry number N of the list was trying to do.
    Allow {
        /// Number shown by `wfwc blocked`.
        number: usize,
        #[command(flatten)]
        apply: ApplyArgs,
    },
    /// Start recording refused connections.
    On,
    /// Stop recording refused connections.
    Off,
}

/// `rules`.
#[derive(Args, Debug)]
pub struct RulesArgs {
    /// Only rules whose name or program contains this (searches Windows' own too).
    pub search: Option<String>,
    /// Include the rules Windows ships.
    #[arg(long)]
    pub all: bool,
    /// Only rules wfwc created.
    #[arg(long)]
    pub mine: bool,
    /// Only incoming rules.
    #[arg(long = "in")]
    pub inbound: bool,
    /// Only outgoing rules.
    #[arg(long = "out")]
    pub outbound: bool,
    /// Only switched-off rules.
    #[arg(long)]
    pub off: bool,
}

/// Commands that act on existing rules.
#[derive(Args, Debug)]
pub struct SelectArgs {
    /// Rule id,
    /// name,
    /// program or folder.
    pub rule: String,
    /// Act on every rule that matches.
    #[arg(long)]
    pub every_match: bool,
    #[command(flatten)]
    pub apply: ApplyArgs,
}

/// `edit`.
#[derive(Args, Debug)]
pub struct EditArgs {
    /// Rule id,
    /// name or program path.
    pub rule: String,
    /// Allow or block.
    #[arg(long, value_enum)]
    pub action: Option<ActionArg>,
    /// Port numbers,
    /// such as 80,443 or 5000-5010.
    #[arg(long)]
    pub port: Option<String>,
    /// Who the other side may be:
    /// `lan`,
    /// `any` or addresses.
    #[arg(long, value_name = "ADDRESSES")]
    pub from: Option<String>,
    /// Network types the rule covers.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub profile: Vec<ProfileArg>,
    /// New name.
    #[arg(long)]
    pub name: Option<String>,
    #[command(flatten)]
    pub apply: ApplyArgs,
}

/// `undo`.
#[derive(Args, Debug)]
pub struct UndoArgs {
    /// Show recorded changes instead of undoing.
    #[arg(long)]
    pub list: bool,
}

/// Commands that take only a count.
#[derive(Args, Debug)]
pub struct LimitArgs {
    /// How many entries.
    #[arg(long, short = 'n', default_value_t = 20)]
    pub limit: usize,
}

/// `network`.
#[derive(Args, Debug)]
pub struct NetworkArgs {
    /// Set the network to this type.
    #[arg(value_enum)]
    pub category: Option<CategoryArg>,
    /// Which network,
    /// when more than one is connected.
    pub name: Option<String>,
}

/// `firewall`.
#[derive(Args, Debug)]
pub struct FirewallArgs {
    /// Turn it on or off.
    #[arg(value_enum)]
    pub state: Option<SwitchArg>,
    /// Only for these network types.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub profile: Vec<ProfileArg>,
    #[command(flatten)]
    pub apply: ApplyArgs,
}

/// `default`.
#[derive(Args, Debug)]
pub struct DefaultArgs {
    /// Incoming or outgoing connections.
    #[arg(value_enum, requires = "action")]
    pub direction: Option<DirectionArg>,
    /// What happens when no rule matches.
    #[arg(value_enum)]
    pub action: Option<ActionArg>,
    /// Only for these network types.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub profile: Vec<ProfileArg>,
    #[command(flatten)]
    pub apply: ApplyArgs,
}

/// `backup`.
#[derive(Args, Debug)]
pub struct BackupArgs {
    #[command(subcommand)]
    pub action: BackupCommand,
}

/// What to do with the whole configuration.
#[derive(Subcommand, Debug)]
pub enum BackupCommand {
    /// Write every rule and setting to a file.
    Save {
        /// File to create.
        file: PathBuf,
    },
    /// Replace every rule and setting with a saved file.
    Restore {
        /// File made by `backup save`.
        file: PathBuf,
        #[command(flatten)]
        apply: ApplyArgs,
    },
    /// Put Windows' factory firewall settings back.
    Reset {
        #[command(flatten)]
        apply: ApplyArgs,
    },
}

/// `setup`.
#[derive(Args, Debug)]
pub struct SetupArgs {
    /// Where to install.
    /// Only administrators may be able to write there.
    #[arg(long, value_name = "DIR")]
    pub prefix: Option<PathBuf>,
    /// Leave the PATH variable alone.
    #[arg(long)]
    pub no_path: bool,
    /// Do not install the background service.
    #[arg(long)]
    pub no_service: bool,
    /// Do not record refused connections.
    #[arg(long)]
    pub no_blocked_log: bool,
}

/// `service`.
#[derive(Args, Debug)]
pub struct ServiceArgs {
    #[command(subcommand)]
    pub action: Option<ServiceCommand>,
}

impl ServiceArgs {
    /// Whether this changes anything.
    pub fn changes(&self) -> bool {
        return !matches!(self.action, None | Some(ServiceCommand::Status));
    }
}

/// What to do with the service.
#[derive(Subcommand, Debug, Clone, Copy)]
pub enum ServiceCommand {
    /// Show whether it runs (the default).
    Status,
    /// Register it with Windows.
    Install,
    /// Stop and remove it.
    Uninstall,
    /// Start it.
    Start,
    /// Stop it.
    Stop,
}

/// Incoming or outgoing.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum DirectionArg {
    /// Incoming.
    In,
    /// Outgoing.
    Out,
}

/// Allow or block.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum ActionArg {
    /// Let through.
    Allow,
    /// Refuse.
    Block,
}

/// A network type.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum ProfileArg {
    /// Work domain.
    Domain,
    /// Home or trusted.
    Private,
    /// Untrusted.
    Public,
    /// All of them.
    All,
}

/// Public or private.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum CategoryArg {
    /// Home or trusted:
    /// other devices may find this computer.
    Private,
    /// Untrusted.
    Public,
}

/// On or off.
#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum SwitchArg {
    /// On.
    On,
    /// Off.
    Off,
}

impl From<DirectionArg> for wfwc_core::model::Direction {
    fn from(value: DirectionArg) -> Self {
        return match value {
            DirectionArg::In => Self::In,
            DirectionArg::Out => Self::Out,
        };
    }
}

impl From<ActionArg> for wfwc_core::model::Action {
    fn from(value: ActionArg) -> Self {
        return match value {
            ActionArg::Allow => Self::Allow,
            ActionArg::Block => Self::Block,
        };
    }
}

/// The profile set the options name,
/// or `fallback` when none were given.
pub fn profiles_or(
    args: &[ProfileArg],
    fallback: wfwc_core::model::Profiles,
) -> wfwc_core::model::Profiles {
    use wfwc_core::model::Profiles;
    if args.is_empty() {
        return fallback;
    }
    let mut mask = 0;
    for arg in args {
        mask |= match arg {
            ProfileArg::Domain => Profiles::DOMAIN.0,
            ProfileArg::Private => Profiles::PRIVATE.0,
            ProfileArg::Public => Profiles::PUBLIC.0,
            ProfileArg::All => return Profiles::ALL,
        };
    }
    return Profiles(mask);
}
