//! Clap owns both the public spellings and the aliases shown by `chromapm help`.
//! Handlers receive the canonical name even when the user typed an alias.

/// The name of the option that lets a run compile on this computer.
use super::compiling_on_this_computer::THE_OPTION_THAT_ALLOWS_COMPILING;
/// The parser,
/// its arguments and the actions for switches and repeated values.
use clap::{
    Arg,
    ArgAction,
    ArgGroup,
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

/// Build the command tree once so help,
/// completions and parsing agree.
/// Both install forms share the same lock and resolver options.
/// The add form requires a request,
/// just as `pnpm add` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// program.command('install').alias('i');
/// program.command('store').command('prune');
/// ```
pub fn build_command() -> Command {
    return Command::new("chromapm")
        .bin_name("chromapm")
        .about("Install, update and inspect pinned development tools.")
        .version(env!("CARGO_PKG_VERSION"))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(install_command(
            Command::new("install").visible_alias("i").about("Install the tools in the lockfile and link their executables"),
            install_tools_arg(),
        ))
        .subcommand(install_command(
            Command::new("add").about("Add tools to the plan and install them"),
            install_tools_arg().required(true).num_args(1..),
        ))
        .subcommand(update_command())
        .subcommand(outdated_command())
        .subcommand(list_command())
        .subcommand(use_command())
        .subcommand(leaves_out_command())
        .subcommand(bin_command())
        .subcommand(init_command())
        .subcommand(doctor_command())
        .subcommand(catalog_specifiers_command())
        .subcommand(allow_command())
        .subcommand(forbid_command())
        .subcommand(setup_command())
        .subcommand(prune_command("Remove tools installed by package managers that no known lockfile needs"))
        .subcommand(
            Command::new("store")
                .about("Check downloaded archives and clean the tool store")
                .subcommand_required(true)
                .subcommand(status_command())
                .subcommand(prune_command("Delete unused tools and superseded release-archive versions from the tool store")),
        )
        .subcommand(
            Command::new("cache")
                .about("Manage the local Cargo registry cache")
                .subcommand_required(true)
                .subcommand(Command::new("delete").about("Clear superseded versions of this project's crates from the cache")),
        );
}

/// The two prune commands have the same safeguards and keep separate targets.
fn prune_command(description: &'static str) -> Command {
    return Command::new("prune")
        .about(description)
        .arg(global_flag())
        .arg(
            Arg::new("dry-run")
                .long("dry-run")
                .action(ArgAction::SetTrue)
                .help("Report what would be removed without deleting anything"),
        )
        .arg(
            Arg::new("lockfile")
                .long("lockfile")
                .value_name("FILE")
                .action(ArgAction::Append)
                .help("Keep the tools in this additional lockfile (repeatable)"),
        );
}

/// Define the shared install options for both `install` and `add`.
fn install_command(
    command: Command,
    tools: Arg,
) -> Command {
    return command
        .arg(tools)
        .arg(
            Arg::new("frozen-lockfile")
                .long("frozen-lockfile")
                .action(ArgAction::SetTrue)
                .conflicts_with("no-frozen-lockfile")
                .help("Never resolve: refuse a plan that is ahead of the lock and name `chromapm update <ids>`; with --lockfile-only, only check (the default in CI when a lock exists, like pnpm)"),
        )
        .arg(
            Arg::new(THE_OPTION_THAT_ALLOWS_COMPILING)
                .long(THE_OPTION_THAT_ALLOWS_COMPILING)
                .action(ArgAction::SetTrue)
                .help("Build from source on this computer whatever has nothing prebuilt; without it no compiler is started, the installed version of such a tool stays and the rest is installed"),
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
                .help("Only bring chromapm.lock.json up to date; install nothing"),
        )
        .arg(
            Arg::new("offline")
                .long("offline")
                .action(ArgAction::SetTrue)
                .requires("lockfile-only")
                .help("Use no network: rewrite the lock's declaration fields from the plan, keeping every resolved version; refuse an entry that needs resolving"),
        )
        .arg(
            Arg::new("same-allowance-as")
                .long("same-allowance-as")
                .value_name("FOLDER")
                .help("Record that this folder may do what FOLDER may; FOLDER's folders list must be allowed on this computer"),
        )
        .arg(global_flag());
}

/// The `update` verb:
/// resolve the plan's tools and write the lock.
fn update_command() -> Command {
    return Command::new("update").visible_aliases(["up", "upgrade"])
        .about("Resolve the plan's tools (all, or only the named ones) and write chromapm.lock.json (looks versions up on the network)")
        // What: the long help, which `--help` renders instead of the one-line summary.
        // Why: a caller that lands the lock reads the status it ends with, and the number of a run that held a tool
        //  has to be where a person looks for it; `-h` keeps the one-line summary a verb list needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.longAbout("Resolve the plan's tools ... A tool whose lookup fails is held ... ends 3 ...");
        // ```
        .long_about(
            "Resolve the plan's tools (all, or only the named ones) and write chromapm.lock.json (looks versions up on the network). A plain update, with no tool names, holds the tool whose lookup fails: the lock keeps the row it already holds for that tool (and keeps no row for a tool it has none for), every other tool moves, and the lock is written when anything moved. The report prints one line starting with `held` per held tool, saying why, and its last line counts what moved and how many tools were held. That run ends 3 (even when nothing moved, since the held tool is the news): 0 means nothing was held, 1 means nothing was written (a named update or `install` met a failed lookup, the run could resolve no tool at all, or the plan and lock disagree), and 3 means the lines that start with `held` name the tools left at their locked rows. `outdated` writes nothing and reports a failed lookup as a failure.",
        )
        .arg(tool_names_arg())
        .arg(global_flag());
}

/// The `outdated` verb:
/// report what `update` would move.
fn outdated_command() -> Command {
    return Command::new("outdated")
        .about("Report which tools `update` would move, writing and installing nothing; exits 1 when any tool is outdated, like pnpm outdated")
        .arg(tool_names_arg())
        .arg(global_flag());
}

/// The `list` verb:
/// compare the installed tools with the lock.
fn list_command() -> Command {
    return Command::new("list").visible_alias("ls")
        .about("Compare the installed tools with the lock (read-only; exits 1 on drift or when the plan and lock disagree)")
        .arg(global_flag());
}

/// The `use` verb:
/// switch one program of a tool of the lock to a build program,
/// or back to the released one.
fn use_command() -> Command {
    return Command::new("use")
        .about("Run a tool of the lock from a program you built, or switch it back to the released program")
        .arg(
            Arg::new("tool")
                .required(true)
                .help("The tool id in the lock, for example cargo:monochromatic-git-policy-cli"),
        )
        .arg(
            Arg::new("program")
                .long("program")
                .value_name("FILE")
                .action(ArgAction::Set)
                .help(
                    "Copy this program into chromapm's own folder and switch the tool's program link to it in one \
                     atomic rename; the lock and the released file do not change",
                ),
        )
        .arg(
            Arg::new("released")
                .long("released")
                .action(ArgAction::SetTrue)
                .help("Point the tool's program link back at the released program"),
        )
        .group(
            ArgGroup::new("source")
                .args(["program", "released"])
                .required(true)
                .multiple(false),
        )
        .arg(global_flag());
}

/// The `store status` verb:
/// check a download against one lock row.
fn status_command() -> Command {
    return Command::new("status")
        .about("Check a downloaded archive's SHA-256 against the lock's row for a tool on a platform (the bootstrap check)")
        .arg(Arg::new("tool").required(true).help("The tool id in the lock, for example chromapm"))
        .arg(Arg::new("file").required(true).help("The downloaded file"))
        .arg(
            Arg::new("platform")
                .long("platform")
                .help("The lock's platform id (default: this machine's, for example linux-x64)"),
        )
        .arg(global_flag());
}

/// What:
/// The `leaves-out` verb:
/// the NUL-terminated relative paths of package and build state a copy may leave out.
/// Why:
/// The Git wrapper calls it before copying a checkout,
/// and both arguments are required because chromapm asks Git for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leavesOutCommand(): Command {
///   return new Command('leaves-out').about('...').requiredOption('--folder <FOLDER>').requiredOption('--tracked-paths <FILE>')
/// }
/// ```
fn leaves_out_command() -> Command {
    return Command::new("leaves-out")
        .about("Print the NUL-terminated relative paths of package and build state a copy may leave out (read-only, offline)")
        .arg(
            Arg::new("folder")
                .long("folder")
                .required(true)
                .value_name("FOLDER")
                .help("The checkout folder whose state is judged"),
        )
        .arg(
            Arg::new("tracked-paths")
                .long("tracked-paths")
                .required(true)
                .value_name("FILE")
                .help("A file holding the tracked paths, one NUL-terminated path each (the output of `git ls-files -z --full-name`)"),
        );
}

/// The `bin` verb:
/// the exposure directory,
/// or the JSON document for the IDE launcher.
fn bin_command() -> Command {
    return Command::new("bin")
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
/// The `init` verb:
/// shows the shells to tick,
/// puts the hook into every shell without a question,
/// takes every line out,
/// or prints the hook text for one shell.
/// Why:
/// A start file loads the line that runs this verb,
/// a person ticks the shells once,
/// and an agent or installation uses `--every-shell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function initCommand(): Command {
///   return new Command('init').about('...')
///     .argument('[shell]', (arg) => arg.choices(['bash', 'fish', 'pwsh', 'zsh']))
///     .option('--every-shell').option('--no-shell')
/// }
/// ```
fn init_command() -> Command {
    return Command::new("init")
        .about("Put chromapm's hook into the start files of the shells, or print it for one shell")
        .arg(
            Arg::new("shell")
                .value_parser(["bash", "fish", "pwsh", "zsh"])
                .help("Print the hook for this shell instead: bash, fish, pwsh or zsh"),
        )
        .arg(
            Arg::new("every-shell")
                .long("every-shell")
                .action(ArgAction::SetTrue)
                .conflicts_with_all(["shell", "no-shell"])
                .help("Give every shell the line, without a question"),
        )
        .arg(
            Arg::new("no-shell")
                .long("no-shell")
                .action(ArgAction::SetTrue)
                .conflicts_with_all(["shell", "every-shell"])
                .help("Take every line out"),
        );
}

/// What:
/// The `doctor` verb:
/// names a shell whose start file has no line of `chromapm`,
/// and a line that still loads an old `.cache/path.bash` or `.cache/path.fish` file.
/// Why:
/// The hook is what puts a checkout's folders on `PATH` after `cd`,
/// so those old files are no longer needed,
/// and a shell without the line gets no folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorCommand(): Command { return new Command('doctor').about('...') }
/// ```
fn doctor_command() -> Command {
    return Command::new("doctor")
        .about("Report a shell whose start file lacks chromapm's line and a start-file line that loads an old .cache/path file");
}

/// What:
/// The `catalog-specifiers` verb:
/// judges manifest bytes from standard input against the workspace bytes the caller sends,
/// and prints one JSON finding per line.
/// Why:
/// The Git wrapper judges a commit snapshot rather than the folder's files,
/// so the folder is named here and all content comes on standard input;
/// chromapm reads pnpm-workspace.yaml and its catalog,
/// and the wrapper keeps none of that format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function catalogSpecifiersCommand(): Command {
///   return new Command('catalog-specifiers').requiredOption('--folder <FOLDER>').argument('[MANIFEST...]');
/// }
/// ```
fn catalog_specifiers_command() -> Command {
    return Command::new("catalog-specifiers")
        .about("Check package.json dependency specifiers against the workspace catalog from bytes on standard input (read-only, offline)")
        .arg(
            Arg::new("folder")
                .long("folder")
                .required(true)
                .value_name("FOLDER")
                .help("The workspace root the manifest paths are relative to; none of its files are read"),
        )
        .arg(
            Arg::new("manifest")
                .value_name("MANIFEST")
                .num_args(0..)
                .value_parser(clap::builder::ValueParser::os_string())
                .help("A candidate path to judge, in the order standard input gives its bytes: one workspace presence byte (0 absent, 1 followed by a big-endian u64 length and bytes), then for each manifest a big-endian u64 length and its bytes. Each finding prints as one JSON line with kind, path, pathBytes, section, name, specifier, detail, catalog, overridden and message"),
        );
}

/// What:
/// The `allow` verb:
/// shows a checkout's folders and asks before recording that this computer allows the list,
/// with `--yes` for scripts.
/// Why:
/// A list that came with a downloaded project is never allowed by itself,
/// and pnpm has no verb for this question,
/// so the command is named in the README beside the two files it writes and reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowCommand(): Command {
///   return new Command('allow').about('...').option('--yes').option('--global')
/// }
/// ```
fn allow_command() -> Command {
    return Command::new("allow")
        .about("Show the folders a checkout's list adds to PATH, ask, and record that this computer allows the list")
        .arg(
            Arg::new("yes")
                .long("yes")
                .action(ArgAction::SetTrue)
                .help("Record the allowance without asking, for a script"),
        )
        .arg(
            Arg::new("same-allowance-as")
                .long("same-allowance-as")
                .value_name("FOLDER")
                .help("Record that this folder may do what FOLDER may; FOLDER's folders list must be allowed on this computer"),
        )
        .arg(global_flag());
}

/// What:
/// The `forbid` verb:
/// takes back the allowance recorded for this checkout.
/// Why:
/// A person who no longer wants a checkout's folders on PATH asks this command,
/// and the machine-global scope has no checkout list to take back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forbidCommand(): Command {
///   return new Command('forbid').about('...').option('--global')
/// }
/// ```
fn forbid_command() -> Command {
    return Command::new("forbid")
        .about("Take back the allowance recorded for this checkout's folders list on this computer")
        .arg(global_flag());
}

/// The `setup` verb:
/// write the two user units that start one store's cleanup pass,
/// and enable the path unit that watches that store's marker.
/// Why:
/// The two options it takes are the two a control needs:
/// `--no-enable` writes both files and asks no manager,
/// and `--unit-directory` writes them outside the account's own folder,
/// as `cargo-shadow lean setup` does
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
fn setup_command() -> Command {
    return Command::new("setup")
        .about("Write the two systemd user units that start one store's cleanup pass when an install leaves a marker in it, and enable the path unit: one pass then runs in the journal under `chromapm-prune-repo.service` or `chromapm-prune-global.service`, with its final status; a machine whose user manager does not answer gets a sentence and a non-zero status, and nothing cleans up there")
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
