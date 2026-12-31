//! What:
//! The grammar of the `fetch` verb:
//! `status [--folder <folder>]` reads a fetch record,
//! and the hidden `worker --record <file>` runs the background worker.
//! Why:
//! The synchronous face of `install --background` prints the path to this verb's status,
//! and only the worker process opens a connection for a missing tool.

/// Imports the parser,
/// its arguments and the actions for switches.
use clap::{
    Arg,
    ArgAction,
    Command,
};

/// Imports the `--global` flag from the sibling grammar module.
use super::verb_grammar::global_flag;

/// What:
/// Builds the `fetch` command grammar.
/// Why:
/// `verb_grammar` mounts it beside `install` and `list`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fetchCommand(): Command
/// ```
pub(super) fn fetch_command() -> Command {
    return Command::new("fetch")
        .about("Inspect or run background downloads")
        .subcommand_required(true)
        .subcommand(
            Command::new("status")
                .about("Report each tool a background install is fetching (read-only, offline)")
                .arg(Arg::new("folder").long("folder").value_name("FOLDER").help(
                    "The checkout folder whose fetch record is read (default: the current scope)",
                ))
                .arg(global_flag()),
        )
        .subcommand(
            Command::new("worker")
                .hide(true)
                .about("Run the background fetch worker for one record")
                .arg(
                    Arg::new("record")
                        .long("record")
                        .required(true)
                        .value_name("FILE")
                        .help("The fetch record file"),
                ),
        );
}
