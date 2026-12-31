//! What:
//!     The `push`,
//!     `pull`,
//!     `screenshot`,
//!     `remove-template`,
//!     `remove-network`,
//!     `remove-image`,
//!     `bake-stored-image`,
//!     `bake-windows-dev-tools`,
//!     `bake-dev-tools-image`,
//!     `bake-dev-tools-template` commands.
//! Why:
//!     Each command's options,
//!     value names and sentences live here once,
//!     and clap turns them into its help.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-parsers*.ts: one optique command per word.
//! ```

/// Import clap's builders and actions the command declarations use.
/// What:
///     `Arg` is one option or positional,
/// `Command` is one command line,
/// and each action names a shape.
///     Their sibling `ArgMatches` holds parsed values,
/// which this program never reads.
/// Why:
///     Every command below is written as clap method calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { argument, command, flag, option } from '@optique/core/primitives';
/// ```
use clap::{
    Arg,
    ArgAction::{
        Append,
        Help,
        SetTrue,
    },
    Command,
};

/// Import the builders and shared options declared in `command_options.rs`.
/// What:
///     These functions return the `Arg` or `Command` each declaration adds.
/// Why:
///     Shared options keep one sentence and value name across the commands that take them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fromOption, imageOption, ... } from './command_options.ts';
/// ```
use crate::command_options::{
    choice_option,
    flag_option,
    optional_argument,
    repeated_argument,
    required_argument,
    subcommand,
    value_option,
};

/// What:
///     `pub(crate) fn push_command() -> Command` builds `push` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const push_command = () => command('push', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn push_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('push', ...);
    // ```
    return subcommand("push")
        .about("Copy a file from the host into a running VM; a Google Cloud path below /root is written as root")
        .arg(required_argument("name", "NAME"))
        .arg(required_argument("host_path", "PATH"))
        .arg(required_argument("guest_path", "PATH"))
        ;
}

/// What:
///     `pub(crate) fn pull_command() -> Command` builds `pull` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pull_command = () => command('pull', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn pull_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('pull', ...);
    // ```
    return subcommand("pull")
        .about("Copy a file from a running VM to the host; a Google Cloud path below /root is read as root")
        .arg(required_argument("name", "NAME"))
        .arg(required_argument("guest_path", "PATH"))
        .arg(required_argument("host_path", "PATH"))
        ;
}

/// What:
///     `pub(crate) fn screenshot_command() -> Command` builds `screenshot` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const screenshot_command = () => command('screenshot', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn screenshot_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('screenshot', ...);
    // ```
    return subcommand("screenshot")
        .about("Save a picture of a local guest's screen or a Hyper-V machine's screen to FILE; a guest made with --screen off, and a rented machine, have none")
        .arg(required_argument("name", "NAME"))
        .arg(required_argument("file", "FILE"))
        ;
}

/// What:
///     `pub(crate) fn remove_template_command() -> Command` builds `remove-template` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remove_template_command = () => command('remove-template', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn remove_template_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('remove-template', ...);
    // ```
    return subcommand("remove-template")
        .about("Remove one kept run-commit template that no machine uses, naming what was removed and exiting nonzero when it removed nothing")
        .arg(required_argument("name", "NAME"))
        ;
}

/// What:
///     `pub(crate) fn remove_network_command() -> Command` builds `remove-network` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remove_network_command = () => command('remove-network', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn remove_network_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('remove-network', ...);
    // ```
    return subcommand("remove-network")
        .about("Remove one kept Cloud Router and Cloud NAT pair that mvm made, naming what was removed and exiting nonzero when it removed nothing")
        .arg(required_argument("name", "NAME"))
        ;
}

/// What:
///     `pub(crate) fn remove_image_command() -> Command` builds `remove-image` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remove_image_command = () => command('remove-image', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn remove_image_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('remove-image', ...);
    // ```
    return subcommand("remove-image")
        .about("Remove one stored dev-tools image mvm made, refusing an image without mvm's label")
        .arg(required_argument("name", "NAME"));
}

/// What:
///     `pub(crate) fn bake_stored_image_command() -> Command` builds `bake-stored-image` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bake_stored_image_command = () => command('bake-stored-image', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn bake_stored_image_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('bake-stored-image', ...);
    // ```
    return subcommand("bake-stored-image")
        .about("Bake one stored dev-tools image in a backend that keeps one")
        .hide(true);
}

/// What:
///     `pub(crate) fn bake_windows_dev_tools_command() -> Command` builds `bake-windows-dev-tools` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bake_windows_dev_tools_command = () => command('bake-windows-dev-tools', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn bake_windows_dev_tools_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('bake-windows-dev-tools', ...);
    // ```
    return subcommand("bake-windows-dev-tools")
        .about("Bake one Windows dev-tools layer template beside the create that started it")
        .hide(true);
}

/// What:
///     `pub(crate) fn bake_dev_tools_image_command() -> Command` builds `bake-dev-tools-image` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bake_dev_tools_image_command = () => command('bake-dev-tools-image', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn bake_dev_tools_image_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('bake-dev-tools-image', ...);
    // ```
    return subcommand("bake-dev-tools-image")
        .about("Bake one local Podman dev-tools image in the background unit a create starts")
        .hide(true)
        .arg(
            choice_option(
                "system",
                "SYSTEM",
                &["ubuntu", "cachyos"],
                "System the baked image prepares: ubuntu, the default, or cachyos",
            )
            .default_value("ubuntu"),
        );
}

/// What:
///     `pub(crate) fn bake_dev_tools_template_command() -> Command` builds `bake-dev-tools-template` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bake_dev_tools_template_command = () => command('bake-dev-tools-template', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn bake_dev_tools_template_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('bake-dev-tools-template', ...);
    // ```
    return subcommand("bake-dev-tools-template")
        .about("Bake one local dev-tools template in the background unit a create starts")
        .hide(true);
}
