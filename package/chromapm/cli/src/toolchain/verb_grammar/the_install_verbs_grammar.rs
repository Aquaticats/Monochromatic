//! What:
//! The command builders of the `install` and `add` verbs:
//! the tool argument,
//! the lock and resolver options,
//! and the two options that hold back only the tools that failed.
//! Why:
//! Both verbs share the same options,
//! and keeping their builders in a file of their own leaves the grammar file under its line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function installToolsArg(): Arg;
//! export function installCommand(command: Command, tools: Arg, withBackground: boolean): Command;
//! ```

/// Imports the name of the option that lets a run compile on this computer.
use super::super::compiling_on_this_computer::THE_OPTION_THAT_ALLOWS_COMPILING;
/// Imports the `--global` flag every toolchain verb accepts.
use super::global_flag;
/// Imports the parser,
/// its arguments and the actions for switches and repeated values.
use clap::{
    Arg,
    ArgAction,
    Command,
};

/// The tool arguments `install` takes:
/// the ids and requests it adds to the plan before installing.
/// Why:
/// A name selects nothing in the install that follows,
/// so the help says the reach where a reader meets the argument.
pub(super) fn install_tools_arg() -> Arg {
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

/// Define the shared install options for both `install` and `add`.
pub(super) fn install_command(
    command: Command,
    tools: Arg,
    with_background: bool,
) -> Command {
    let with_shared_options = command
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
            Arg::new("failed-tools-keep-their-rows-of")
                .long("failed-tools-keep-their-rows-of")
                .value_name("OLD_LOCK")
                .requires("write-failed-tools")
                .help("After the install, put back in the lock the row each tool that could not be installed has in OLD_LOCK (a tool OLD_LOCK does not name loses its row) while every other row stays new; needs --write-failed-tools"),
        )
        .arg(
            Arg::new("write-failed-tools")
                .long("write-failed-tools")
                .value_name("FILE")
                .requires("failed-tools-keep-their-rows-of")
                .help("Always write the failed tools and their reasons to FILE as JSON, with an empty list when nothing failed; needs --failed-tools-keep-their-rows-of"),
        )
        .arg(
            Arg::new("same-allowance-as")
                .long("same-allowance-as")
                .value_name("FOLDER")
                .help("Record that this folder may do what FOLDER may; FOLDER's folders list must be allowed on this computer"),
        )
        .arg(
            Arg::new("folder")
                .long("folder")
                .value_name("FOLDER")
                .conflicts_with("global")
                .help("Install for FOLDER instead of the checkout the command was started in"),
        )
        .arg(global_flag());
    if !with_background {
        return with_shared_options;
    }
    return with_shared_options.arg(
        Arg::new("background")
            .long("background")
            .action(ArgAction::SetTrue)
            .help("Do only local work here and download each missing locked tool in a background worker; the command returns 0 without opening a connection"),
    );
}
