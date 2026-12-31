//! What:
//!     The root `mvm` command before the commands are declared.
//! Why:
//!     This red step proves the comparison test sees today's commands missing.

/// Import clap's builders.
/// What:
///     `Arg` and `Command` describe the root command line.
/// Why:
///     The comparison test reads this description.
use clap::{
    Arg,
    ArgAction::Help,
    Command,
};

/// Build the root command with no subcommand yet.
///
/// What:
///     `pub fn command() -> Command` returns a root command holding only `--help`.
/// Why:
///     The comparison test must find today's commands missing from clap.
pub fn command() -> Command {
    return Command::new("mvm")
        .about("mvm - ephemeral VM manager")
        .after_help("stub")
        .disable_help_flag(true)
        .disable_help_subcommand(true)
        .disable_version_flag(true)
        .subcommand_required(true)
        .arg(
            Arg::new("help")
                .long("help")
                .action(Help)
                .help("Show help information."),
        );
}
