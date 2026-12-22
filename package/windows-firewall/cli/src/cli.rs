//! The command tree, declared as types.
//!
//! What:   `#[derive(Parser)]` on a struct makes clap generate an argument
//!         parser from its fields; `#[derive(Subcommand)]` on an enum makes each
//!         variant a subcommand. Doc comments become the `--help` text.
//! Why:    The parser and the help output cannot drift from the types the rest
//!         of the program matches on, because they are the same declaration.
//! TS map: commander/yargs, except the command tree is a discriminated union the
//!         compiler forces you to handle exhaustively, not a builder chain whose
//!         handler signatures are unchecked.

use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "wfwc",
    version,
    about = "Manage Windows Firewall rules, and keep whole directories firewalled.",
    long_about = "wfwc manages Windows Firewall rules and continuously reconciles \
                  watched directories against them: an executable appears in a \
                  watched folder and it gets its rules; it disappears and they go away.\n\n\
                  wfwc only ever modifies rules it created (group `wfwc`). \
                  Pre-existing rules are visible via `wfwc rule list --all` but are \
                  never touched."
)]
pub struct Cli {
    /// Emit JSON instead of a human-readable table.
    ///
    /// Global rather than per-subcommand so `wfwc --json anything` works
    /// uniformly and scripts do not have to remember which commands support it.
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Inspect and manage individual firewall rules.
    #[command(subcommand)]
    Rule(RuleCmd),

    /// Firewall whole directories, and keep them firewalled.
    #[command(subcommand)]
    Watch(WatchCmd),

    /// Explain which watch owns a path, and why.
    ///
    /// With nested watches, precedence decides the outcome. This is how to see
    /// that decision rather than infer it.
    Explain(ExplainArgs),

    /// Inspect and change the firewall's default posture.
    #[command(subcommand)]
    Policy(PolicyCmd),

    /// Manage the background service that keeps watches reconciled.
    #[command(subcommand)]
    Service(ServiceCmd),

    /// Deploy wfwc itself: copy the binaries somewhere safe and add them to PATH.
    ///
    /// Run this once on a new machine, before anything else. It does NOT install
    /// the background service — that stays a separate, explicit decision.
    Setup(SetupArgs),

    /// Check wfwc's assumptions about this machine and report anything wrong.
    ///
    /// Also prints the remaining setup steps, in the order they must be done.
    /// This is the command to run when you do not know what to do next.
    Doctor,
}

#[derive(Args, Debug)]
pub struct SetupArgs {
    /// Where to install. Must be a directory only administrators can write.
    #[arg(long, value_name = "DIR")]
    pub prefix: Option<std::path::PathBuf>,

    /// Copy the binaries but leave the machine PATH alone.
    #[arg(long)]
    pub no_path: bool,
}

#[derive(Subcommand, Debug)]
pub enum ServiceCmd {
    /// Register the service with Windows (LocalSystem, automatic start).
    Install,
    /// Stop and deregister the service. Watches and rules are left alone.
    Uninstall,
    Start,
    Stop,
    /// Show whether the service is installed and running.
    Status,
}

#[derive(Subcommand, Debug)]
pub enum WatchCmd {
    /// Watch a directory: every executable in it gets rules, now and in future.
    ///
    /// Recursion is on by default. Nesting is supported and expected — watch
    /// `C:\Program Files` with `--action allow` and `C:\Program Files\Adobe`
    /// with `--action block`, and the deeper watch wins for anything under it.
    Add(WatchAddArgs),

    /// Show every watched directory.
    List(WatchListArgs),

    /// Stop watching a directory.
    Remove(WatchRemoveArgs),

    /// Reconcile watched directories against the firewall now.
    Sync(WatchSyncArgs),
}

#[derive(Args, Debug)]
pub struct WatchAddArgs {
    /// The directory to watch.
    pub dir: std::path::PathBuf,

    /// Which way traffic flows. `both` creates two rules per executable.
    #[arg(long, value_enum, value_name = "in|out|both")]
    pub direction: WatchDirectionArg,

    /// What to do with matching traffic. No default — this must be explicit.
    #[arg(long, value_enum, value_name = "allow|block")]
    pub action: ActionArg,

    /// Short name for this watch, used in messages and as a lookup key.
    #[arg(long, value_name = "NAME")]
    pub label: Option<String>,

    /// Cover only the directory itself, not its subdirectories.
    #[arg(long)]
    pub no_recursive: bool,

    /// Stop descending below this many levels.
    #[arg(long, value_name = "LEVELS")]
    pub max_depth: Option<usize>,

    /// Skip paths matching this glob, relative to the watched directory.
    ///
    /// Repeatable. Excluded files fall through to any enclosing watch, so this
    /// is how to carve an exception out of a nested policy.
    #[arg(long, value_name = "GLOB")]
    pub exclude: Vec<String>,

    /// Extensions treated as executable. Comma-separated. Defaults to `.exe`.
    #[arg(long, value_name = ".exe,.com,...", value_delimiter = ',')]
    pub ext: Vec<String>,

    /// Which network profiles the rules apply to. Defaults to all.
    #[arg(long, value_enum, value_delimiter = ',', value_name = "domain|private|public|all")]
    pub profile: Vec<ProfileArg>,

    /// Watch a directory wfwc would otherwise refuse, such as `C:\Windows`.
    #[arg(long)]
    pub force: bool,

    #[command(flatten)]
    pub apply: ApplyOptions,
}

#[derive(Args, Debug)]
pub struct WatchListArgs {
    /// Show nesting as a tree, with each watch's effective policy.
    #[arg(long)]
    pub tree: bool,
}

#[derive(Args, Debug)]
pub struct WatchRemoveArgs {
    /// The watch's id, label, or directory.
    #[arg(value_name = "ID|LABEL|DIR")]
    pub watch: String,

    /// Leave the firewall rules in place, only forgetting the watch.
    ///
    /// The rules become unmanaged and will be reported by `wfwc rule prune`.
    #[arg(long)]
    pub keep_rules: bool,

    #[command(flatten)]
    pub apply: ApplyOptions,
}

#[derive(Args, Debug)]
pub struct WatchSyncArgs {
    /// Sync only this watch. Defaults to all of them.
    #[arg(value_name = "ID|LABEL|DIR")]
    pub watch: Option<String>,

    #[command(flatten)]
    pub apply: ApplyOptions,
}

#[derive(Args, Debug)]
pub struct ExplainArgs {
    /// The file to explain. Need not exist.
    pub path: std::path::PathBuf,
}

#[derive(clap::ValueEnum, Clone, Copy, Debug)]
pub enum WatchDirectionArg {
    In,
    Out,
    Both,
}

impl WatchDirectionArg {
    pub fn directions(self) -> Vec<wfwc_core::model::Direction> {
        use wfwc_core::model::Direction;
        match self {
            Self::In => vec![Direction::In],
            Self::Out => vec![Direction::Out],
            Self::Both => vec![Direction::In, Direction::Out],
        }
    }
}

#[derive(Subcommand, Debug)]
pub enum RuleCmd {
    /// List firewall rules.
    ///
    /// By default this shows only rules wfwc created. `--all` shows every rule
    /// on the machine, which is useful for spotting an existing rule that
    /// already covers a program you were about to add.
    List(RuleListArgs),

    /// Create a rule for one executable.
    ///
    /// To cover a whole directory, and keep covering it as executables come and
    /// go, use `wfwc watch add` instead.
    Add(RuleAddArgs),

    /// Delete a rule wfwc created.
    Remove(RuleRemoveArgs),

    /// Change a rule wfwc created, keeping its id.
    Update(RuleUpdateArgs),

    /// Remove rules tagged as wfwc's that wfwc can no longer identify.
    ///
    /// These arise when a rule is renamed or its description edited in `wf.msc`.
    /// Normal operation never touches them — this is the explicit opt-in.
    Prune(ApplyOptions),
}

/// Flags shared by every mutating command.
#[derive(Args, Debug, Clone)]
pub struct ApplyOptions {
    /// Print what would change and exit without touching the firewall.
    #[arg(long)]
    pub dry_run: bool,

    /// Skip the confirmation prompt for large changes.
    #[arg(long, short = 'y')]
    pub yes: bool,
}

#[derive(Args, Debug)]
pub struct RuleAddArgs {
    /// Path to the executable this rule applies to.
    #[arg(long, value_name = "PATH")]
    pub program: std::path::PathBuf,

    /// Which way traffic flows.
    #[arg(long, value_enum, value_name = "in|out")]
    pub direction: DirectionArg,

    /// What to do with matching traffic.
    #[arg(long, value_enum, value_name = "allow|block")]
    pub action: ActionArg,

    /// Which network profiles the rule applies to. Defaults to all.
    #[arg(long, value_enum, value_delimiter = ',', value_name = "domain|private|public|all")]
    pub profile: Vec<ProfileArg>,

    /// Human-readable label used in the rule name instead of the file stem.
    #[arg(long, value_name = "NAME")]
    pub label: Option<String>,

    #[command(flatten)]
    pub apply: ApplyOptions,
}

#[derive(Args, Debug)]
// Exactly one of `<ID>` or `--program` is required, and clap enforces it. That
// matters more than it looks: elevation is now checked before a command runs, so
// validation clap does not do would mean a UAC prompt followed by a usage error.
#[group(required = true, multiple = false, id = "target")]
pub struct RuleRemoveArgs {
    /// The 12-character id shown in the ID column of `wfwc rule list`.
    #[arg(value_name = "ID", group = "target")]
    pub id: Option<String>,

    /// Remove every wfwc rule covering this executable, whatever its id.
    #[arg(long, value_name = "PATH", group = "target")]
    pub program: Option<String>,

    #[command(flatten)]
    pub apply: ApplyOptions,
}

#[derive(Args, Debug)]
pub struct RuleUpdateArgs {
    /// The 12-character id shown in the ID column of `wfwc rule list`.
    #[arg(value_name = "ID")]
    pub id: String,

    #[arg(long, value_enum, value_name = "allow|block")]
    pub action: Option<ActionArg>,

    #[arg(long, value_enum, value_name = "in|out")]
    pub direction: Option<DirectionArg>,

    #[arg(long, value_enum, value_delimiter = ',', value_name = "domain|private|public|all")]
    pub profile: Vec<ProfileArg>,

    #[command(flatten)]
    pub apply: ApplyOptions,
}

/// Wire types for the model enums.
///
/// These exist rather than deriving `ValueEnum` on the model types directly so
/// that `wfwc-core` carries no dependency on clap — the engine is used by the
/// service too, which has no command line.
#[derive(clap::ValueEnum, Clone, Copy, Debug)]
pub enum DirectionArg {
    In,
    Out,
}

#[derive(clap::ValueEnum, Clone, Copy, Debug)]
pub enum ActionArg {
    Allow,
    Block,
}

#[derive(clap::ValueEnum, Clone, Copy, Debug)]
pub enum ProfileArg {
    Domain,
    Private,
    Public,
    All,
}

impl From<DirectionArg> for wfwc_core::model::Direction {
    fn from(d: DirectionArg) -> Self {
        match d {
            DirectionArg::In => Self::In,
            DirectionArg::Out => Self::Out,
        }
    }
}

impl From<ActionArg> for wfwc_core::model::Action {
    fn from(a: ActionArg) -> Self {
        match a {
            ActionArg::Allow => Self::Allow,
            ActionArg::Block => Self::Block,
        }
    }
}

impl Command {
    /// The operation name, if running this will need Administrator.
    ///
    /// Checked in `main` *before* the command runs, so a command that needs
    /// elevation re-runs under sudo having produced no output. The alternative —
    /// discovering it partway through — meant printing the entire plan, then
    /// elevating, then printing the whole plan again with freshly generated rule
    /// ids that looked like different rules. For a twelve-rule directory that was
    /// forty lines of confusing duplication.
    ///
    /// A dry run mutates nothing and so needs nothing.
    pub fn elevation_required(&self) -> Option<&'static str> {
        match self {
            Self::Rule(RuleCmd::Add(a)) => (!a.apply.dry_run).then_some("adding a firewall rule"),
            Self::Rule(RuleCmd::Remove(a)) => {
                (!a.apply.dry_run).then_some("removing a firewall rule")
            }
            Self::Rule(RuleCmd::Update(a)) => {
                (!a.apply.dry_run).then_some("updating a firewall rule")
            }
            Self::Rule(RuleCmd::Prune(a)) => (!a.dry_run).then_some("pruning orphaned rules"),

            Self::Watch(WatchCmd::Add(a)) => (!a.apply.dry_run).then_some("adding a watch"),
            Self::Watch(WatchCmd::Remove(a)) => (!a.apply.dry_run).then_some("removing a watch"),
            Self::Watch(WatchCmd::Sync(a)) => (!a.apply.dry_run).then_some("syncing watches"),

            Self::Policy(PolicyCmd::Bootstrap(a)) => {
                (!a.dry_run).then_some("creating bootstrap rules")
            }
            Self::Policy(PolicyCmd::SetDefault(a)) => {
                (!a.apply.dry_run).then_some("changing the firewall default action")
            }
            Self::Policy(PolicyCmd::Restore(a)) => {
                (!a.dry_run).then_some("restoring the firewall defaults")
            }

            Self::Service(ServiceCmd::Install) => Some("installing the wfwc service"),
            Self::Service(ServiceCmd::Uninstall) => Some("uninstalling the wfwc service"),
            Self::Service(ServiceCmd::Start) => Some("starting the wfwc service"),
            Self::Service(ServiceCmd::Stop) => Some("stopping the wfwc service"),

            Self::Setup(_) => Some("setting up wfwc"),

            // Everything else reads only.
            Self::Rule(RuleCmd::List(_))
            | Self::Watch(WatchCmd::List(_))
            | Self::Explain(_)
            | Self::Policy(PolicyCmd::Show)
            | Self::Service(ServiceCmd::Status)
            | Self::Doctor => None,
        }
    }
}

/// Combine `--profile` values into a mask. An empty list means all profiles,
/// which is the sane default for a program-scoped rule: a user who has not
/// thought about profiles almost never wants the rule to apply on only some
/// networks.
pub fn profiles_from(args: &[ProfileArg]) -> wfwc_core::model::Profiles {
    use wfwc_core::model::Profiles;
    if args.is_empty() || args.iter().any(|p| matches!(p, ProfileArg::All)) {
        return Profiles::ALL;
    }
    let mut mask = 0;
    for p in args {
        mask |= match p {
            ProfileArg::Domain => Profiles::DOMAIN.0,
            ProfileArg::Private => Profiles::PRIVATE.0,
            ProfileArg::Public => Profiles::PUBLIC.0,
            ProfileArg::All => Profiles::ALL.0,
        };
    }
    Profiles(mask)
}

#[derive(Args, Debug)]
pub struct RuleListArgs {
    /// Include rules wfwc did not create.
    #[arg(long)]
    pub all: bool,

    /// Only show rules whose name or program path contains this substring.
    ///
    /// Case-insensitive. Applied after `--all`, so `--all --filter chrome`
    /// searches the whole machine.
    #[arg(long, value_name = "TEXT")]
    pub filter: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum PolicyCmd {
    /// Show the firewall's enabled state and default actions, per profile.
    ///
    /// This is the command to run before building an outbound allowlist: an
    /// allow rule does nothing while DefaultOutboundAction is already Allow.
    Show,

    /// Create the allow rules Windows needs to survive default-deny outbound.
    ///
    /// DHCP, DNS, and time sync all run inside svchost.exe and would otherwise
    /// be blocked. Run this BEFORE `set-default`, not after — once DNS is gone,
    /// diagnosing the machine is much harder.
    Bootstrap(ApplyOptions),

    /// Change a default action. This is the risky one.
    SetDefault(PolicySetDefaultArgs),

    /// Put the defaults back as they were before wfwc first changed them.
    Restore(ApplyOptions),
}

#[derive(Args, Debug)]
pub struct PolicySetDefaultArgs {
    #[arg(long, value_enum, value_name = "in|out")]
    pub direction: DirectionArg,

    #[arg(long, value_enum, value_name = "allow|block")]
    pub action: ActionArg,

    /// Which profiles to change. Defaults to all three.
    #[arg(long, value_enum, value_delimiter = ',', value_name = "domain|private|public|all")]
    pub profile: Vec<ProfileArg>,

    /// Proceed even though wfwc thinks the machine is not ready.
    ///
    /// Read what it said first. The usual reason to see this is that nothing is
    /// allowlisted yet, which means every program loses the network.
    #[arg(long)]
    pub force: bool,

    #[command(flatten)]
    pub apply: ApplyOptions,
}
