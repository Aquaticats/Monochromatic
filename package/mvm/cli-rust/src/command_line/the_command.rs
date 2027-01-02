//! What:
//!     The root `mvm` command with its brief,
//!     footer and every subcommand.
//! Why:
//!     `main.rs` asks this declaration for help,
//!     and the comparison test reads the same declaration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-parsers.ts: export const parser = or(createCmd, shellCmd, ...);
//! ```

/// Import clap's two builder types and the help action.
/// What:
///     `Arg` describes one option and `Command` describes a command line.
///     Their sibling `ArgMatches` holds parsed values,
/// which this program never reads.
/// Why:
///     The root declaration and its `--help` option are built with these calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flag } from '@optique/core/primitives';
/// import { or } from '@optique/core/constructs';
/// ```
use clap::{
    Arg,
    ArgAction::Help,
    Command,
};

/// Import the footer sentence shared by every command's help.
/// What:
///     `HELP_FOOTER` is the sentence naming `--verbose`,
/// `--backend` and the branch scan's exception.
/// Why:
///     Both the root help and this builder use it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HELP_FOOTER } from './help-footer.ts';
/// ```
use crate::command_line::command_options::HELP_FOOTER;

/// Import every subcommand builder,
/// one function per command.
/// What:
///     Each returns the `Command` for one word of `mvm`.
/// Why:
///     The root command lists every one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createCmd, shellCmd, ... } from './index-parsers*.ts';
/// ```
use crate::command_line::commands_listing_and_destroying::*;
/// Import more names from the shared module.
use crate::command_line::commands_making_and_running::*;
/// Import more names from the shared module.
use crate::command_line::commands_transfer_and_maintenance::*;
/// Import the shutdown command.
use crate::command_line::commands_shutdown::shutdown_command;

/// What:
///     `pub fn command() -> Command` returns the root command with its brief,
///     footer,
///     visible `--help` option and every subcommand.
/// Why:
///     `main.rs` asks this help answer,
///     and the comparison test reads the same description.
///     `Command::new` is clap's constructor for one command description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const parser = or(createCmd, shellCmd, ...);
/// ```
pub fn command() -> Command {
    // What: `Command::new("mvm")` starts the root description; each method adds a setting or a subcommand.
    // Why:  the root help prints this brief and footer, and knows every command through these subcommands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return or(createCmd, shellCmd, ...);
    // ```
    return Command::new("mvm")
        .about("mvm - ephemeral VM manager")
        .after_help(HELP_FOOTER)
        .disable_help_flag(true)
        .disable_help_subcommand(true)
        .disable_version_flag(true)
        .subcommand_required(true)
        .arg(
            Arg::new("help")
                .long("help")
                .action(Help)
                .help("Show help information."),
        )
        .subcommand(bake_dev_tools_image_command())
        .subcommand(bake_dev_tools_template_command())
        .subcommand(bake_stored_image_command())
        .subcommand(bake_windows_dev_tools_command())
        .subcommand(create_command())
        .subcommand(destroy_command())
        .subcommand(exec_command())
        .subcommand(leftovers_command())
        .subcommand(list_command())
        .subcommand(ls_command())
        .subcommand(pull_command())
        .subcommand(push_command())
        .subcommand(remove_image_command())
        .subcommand(remove_network_command())
        .subcommand(remove_template_command())
        .subcommand(rm_command())
        .subcommand(run_command())
        .subcommand(run_commit_command())
        .subcommand(scan_a_branch_command())
        .subcommand(screenshot_command())
        .subcommand(shell_command())
        .subcommand(shutdown_command())
        .subcommand(sizes_command())
        .subcommand(spot_providers_command())
        .subcommand(update_command());
}
