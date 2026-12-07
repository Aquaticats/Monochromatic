//! What:
//! The declared grammar of every toolchain verb:
//! the name `clap` parses,
//! the visible aliases it also accepts,
//! and the function that attaches the verb's arguments.
//! Why:
//! The command source in `commands.rs` runs the verbs and dispatches them;
//! keeping the `clap` builder data here lets one declaration feed both the
//! grammar that is built and the help test that checks it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export interface Verb { name: string; aliases: string[]; build: (verb: Verb) => Command }
//! export const VERBS: Verb[]
//! ```

/// Imports the `clap` types for describing arguments and commands.
use clap::{
    Arg,
    ArgAction,
    Command,
};

/// The `--global` flag every toolchain verb accepts:
/// act on the machine-global plan and lock.
fn global_flag() -> Arg {
    return Arg::new("global")
        .long("global")
        .short('g')
        .action(ArgAction::SetTrue)
        .help("Act on the machine-global toolchain (the plan and lock under the per-user config directory)");
}

/// The tool arguments `install` takes:
/// the ids and requests it adds to the plan before installing.
/// Why:
/// A name selects nothing in the install that follows,
/// so the help says the reach where a reader meets the argument.
fn install_tools_arg() -> Arg {
    return Arg::new("tool")
        .num_args(0..)
        .value_name("TOOL")
        .help(
            "A tool to install: a tool id the plan already holds, or a request the command adds to the plan first \
             (`cargo:<crate>`, `npm:<package>`, `go:<module>`, each with an optional `@<version>`; the newest when none is \
             given). Several tools are allowed. A name never narrows the install: every locked tool this host \
             applies to is converged either way, and a row that fails and was not named still makes the command exit 1",
        );
}

/// What:
/// One toolchain verb as the grammar declares it:
/// the name `clap` parses,
/// the visible aliases it also accepts,
/// and the function that attaches the verb's arguments.
/// Why:
/// The verb surface is data:
/// `commands::subcommands` builds one `clap` command per entry,
/// and the help test reads the same entries,
/// so a verb or an alias cannot be added in only one place.
pub struct Verb {
    /// The name typed to run the verb.
    pub name: &'static str,
    /// Other names `clap` accepts;
    /// `--help` renders them beside the verb.
    pub aliases: &'static [&'static str],
    /// Attaches the verb's own arguments and returns its command.
    pub build: fn(&Verb) -> Command,
}

/// What:
/// The toolchain verbs `mpm-shadow --help` lists,
/// in render order.
/// Why:
/// `commands::subcommands` and the help test both read this table,
/// so a new verb (or alias) is covered by the grammar and the guard together.
pub const VERBS: &[Verb] = &[
    Verb {
        name: "install",
        aliases: &["i"],
        build: install_command,
    },
    // pnpm's own aliases for `update` ("Aliases: up, upgrade", https://pnpm.io/cli/update, read 2026-11-03).
    Verb {
        name: "update",
        aliases: &["up", "upgrade"],
        build: update_command,
    },
    Verb {
        name: "outdated",
        aliases: &[],
        build: outdated_command,
    },
    Verb {
        name: "list",
        aliases: &["ls"],
        build: list_command,
    },
    Verb {
        name: "verify-archive",
        aliases: &[],
        build: verify_archive_command,
    },
    Verb {
        name: "bin",
        aliases: &[],
        build: bin_command,
    },
    // What: the command that writes and enables the two user units which start the cleanup pass.
    // Why: the owner's answer of 2026-12-04 puts that command on the tool, and the verb table is the one owner of the
    //  words a person types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { name: 'service-install', aliases: [], build: service_install_command }
    // ```
    Verb {
        name: "service-install",
        aliases: &[],
        build: service_install_command,
    },
];

/// What:
/// The `clap` command of a declared verb.
/// Why:
/// Both the toolchain verbs and the root `prune` verb start from their declaration,
/// so the parsed name and the visible aliases have one owner.
impl Verb {
    /// Starts the command this verb declares,
    /// with its parsed name and visible aliases.
    pub(crate) fn command(&self) -> Command {
        let mut command: Command = Command::new(self.name);
        for alias in self.aliases {
            command = command.visible_alias(*alias);
        }
        return command;
    }
}

/// The `install` verb:
/// every locked tool to its locked version,
/// then the exposure directory,
/// or the tools the command line names added to the plan first.
fn install_command(verb: &Verb) -> Command {
    return verb
        .command()
        .about("Install every locked tool this host applies to that is not at its locked version, then rebuild the exposure directory; a plan entry the lock lacks is resolved and locked alone first, unless frozen; each TOOL is an id the plan holds or a request to add to the plan first, and the install that follows converges every locked tool either way")
        .arg(install_tools_arg())
        .arg(
            Arg::new("frozen-lockfile")
                .long("frozen-lockfile")
                .action(ArgAction::SetTrue)
                .conflicts_with("no-frozen-lockfile")
                .help("Never resolve: refuse a plan that is ahead of the lock and name `mpm-shadow update <ids>`; with --lockfile-only, only check (the default in CI when a lock exists, like pnpm)"),
        )
        .arg(
            Arg::new("no-frozen-lockfile")
                .long("no-frozen-lockfile")
                .action(ArgAction::SetTrue)
                .help("Resolve a plan that is ahead of the lock even in CI"),
        )
        .arg(
            Arg::new("lockfile-only")
                .long("lockfile-only")
                .action(ArgAction::SetTrue)
                .help("Only bring toolchain.lock.json up to date; install nothing"),
        )
        .arg(
            Arg::new("offline")
                .long("offline")
                .action(ArgAction::SetTrue)
                .requires("lockfile-only")
                .help("Use no network: rewrite the lock's declaration fields from the plan, keeping every resolved version; refuse an entry that needs resolving"),
        )
        .arg(global_flag());
}

/// The `update` verb:
/// resolve the plan's tools and write the lock.
fn update_command(verb: &Verb) -> Command {
    return verb
        .command()
        .about("Resolve the plan's tools (all, or only the named ones) and write toolchain.lock.json (looks versions up on the network)")
        // What: the long help, which `--help` renders instead of the one-line summary.
        // Why: a caller that lands the lock reads the status it ends with, and the number of a run that held a tool
        //  has to be where a person looks for it; `-h` keeps the one-line summary a verb list needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.longAbout("Resolve the plan's tools ... A tool whose lookup fails is held ... ends 3 ...");
        // ```
        .long_about(
            "Resolve the plan's tools (all, or only the named ones) and write toolchain.lock.json (looks versions up on the network). A plain update, with no tool names, holds the tool whose lookup fails: the lock keeps the row it already holds for that tool (and keeps no row for a tool it has none for), every other tool moves, and the lock is written when anything moved. The report prints one line starting with `held` per held tool, saying why, and its last line counts what moved and how many tools were held. That run ends 3 (even when nothing moved, since the held tool is the news): 0 means nothing was held, 1 means nothing was written (a named update or `install` met a failed lookup, the run could resolve no tool at all, or the plan and lock disagree), and 3 means the lines that start with `held` name the tools left at their locked rows. `outdated` writes nothing and reports a failed lookup as a failure.",
        )
        .arg(tool_names_arg())
        .arg(global_flag());
}

/// The `outdated` verb:
/// report what `update` would move.
fn outdated_command(verb: &Verb) -> Command {
    return verb
        .command()
        .about("Report which tools `update` would move, writing and installing nothing; exits 1 when any tool is outdated, like pnpm outdated")
        .arg(tool_names_arg())
        .arg(global_flag());
}

/// The `list` verb:
/// compare the installed tools with the lock.
fn list_command(verb: &Verb) -> Command {
    return verb
        .command()
        .about("Compare the installed tools with the lock (read-only; exits 1 on drift or when the plan and lock disagree)")
        .arg(global_flag());
}

/// The `verify-archive` verb:
/// check a download against one lock row.
fn verify_archive_command(verb: &Verb) -> Command {
    return verb
        .command()
        .about("Check a downloaded archive's SHA-256 against the lock's row for a tool on a platform (the bootstrap check)")
        .arg(Arg::new("tool").required(true).help("The tool id in the lock, for example cargo:monochromatic-mpm-shadow"))
        .arg(Arg::new("file").required(true).help("The downloaded file"))
        .arg(
            Arg::new("platform")
                .long("platform")
                .help("The lock's platform id (default: this machine's, for example linux-x64)"),
        )
        .arg(global_flag());
}

/// The `bin` verb:
/// the exposure directory,
/// or the JSON document for the IDE launcher.
fn bin_command(verb: &Verb) -> Command {
    return verb
        .command()
        .about("Print the directory the toolchain's executables are linked into (read-only, offline)")
        .arg(
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .help("Print the program directories and exposed binaries as JSON instead (for the IDE launcher)"),
        )
        .arg(global_flag());
}

/// What:
/// The `service-install` verb:
/// write the two user units that start one store's cleanup pass,
/// and enable the path unit that watches that store's marker.
/// Why:
/// The two options it takes are the two a control needs:
/// `--no-enable` writes both files and asks no manager,
/// and `--unit-directory` writes them outside the account's own folder,
/// as `cargo-shadow lean service-install` does
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// lines 8350 to 8360,
/// and `package/cargo-shadow/cli/src/lean_service_units.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceInstallCommand(verb: Verb): Command {
///   return verb.command()
///     .about('Write the two systemd user units that start one store\'s cleanup pass when an install leaves the marker in it, and enable the path unit')
///     .arg(flag('no-enable'))
///     .arg(value('unit-directory'))
///     .arg(global_flag())
/// }
/// ```
fn service_install_command(verb: &Verb) -> Command {
    return verb
        .command()
        .about("Write the two systemd user units that start one store's cleanup pass when an install leaves a marker in it, and enable the path unit: one pass then runs in the journal under `mpm-shadow-prune-repo.service` or `mpm-shadow-prune-global.service`, with its final status; a machine whose user manager does not answer gets a sentence and a non-zero status, and nothing cleans up there")
        .arg(
            Arg::new("no-enable")
                .long("no-enable")
                .action(ArgAction::SetTrue)
                .help("Write the two unit files and ask the user manager for nothing"),
        )
        .arg(
            Arg::new("unit-directory")
                .long("unit-directory")
                .value_name("FOLDER")
                .help("Write the units into FOLDER instead of `$XDG_CONFIG_HOME/systemd/user` (`~/.config/systemd/user` when that variable is unset); a manager reads its own folder, so this is for a test or a copy"),
        )
        .arg(global_flag());
}

/// The tool-id patterns `update` and `outdated` take.
fn tool_names_arg() -> Arg {
    return Arg::new("tool")
        .num_args(0..)
        .value_name("TOOL")
        .help("Tool ids of the plan, `*` matches any run of characters and a leading `!` excludes (default: every tool); the other rows keep their versions");
}
