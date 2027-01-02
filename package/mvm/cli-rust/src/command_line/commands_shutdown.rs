//! What:
//!     The `shutdown` command.
//! Why:
//!     Its brief lives here once and clap turns it into the root help and the command's own help.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-parsers-shutdown.ts: const shutdownCmd = command('shutdown', ..., { brief: message`...` });
//! ```

/// Import clap's command builder type.
/// What:
///     `Command` describes one command line.
///     Its sibling `Arg` describes one option or positional.
/// Why:
///     `shutdown_command` returns one `Command` the root declaration adds as its subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'clap';
/// ```
use clap::Command;

/// Import the shared subcommand starter.
/// What:
///     `subcommand` starts a command with clap's generated help flags turned off and one hidden `--help` flag added.
///     Its sibling is every option builder in that file.
/// Why:
///     Every command answers `--help` the same way and takes no options of its own here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { subcommand } from './command-options.js';
/// ```
use crate::command_line::command_options::subcommand;

/// What:
///     `pub(crate) fn shutdown_command() -> Command` builds `shutdown` with its brief and no options.
/// Why:
///     The root help names `shutdown`,
///     its own help prints the brief,
///     and a word that has no meaning for it is refused by this declaration or the dispatcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shutdownCommand = () => command('shutdown', object({}), { brief: message`End the account's server: it finishes any command it is running, takes no new command and then ends` });
/// ```
pub(crate) fn shutdown_command() -> Command {
    // What: `subcommand("shutdown")` starts the command, and `.about(...)` sets its one sentence.
    // Why:  the brief is compared with today's parser and printed by both help pages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return subcommand('shutdown').about('End the account\'s server: ...');
    // ```
    return subcommand("shutdown")
        .about("End the account's server: it finishes any command it is running, takes no new command and then ends");
}
