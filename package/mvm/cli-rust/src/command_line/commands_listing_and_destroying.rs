//! What:
//!     The `list`,
//!     `ls`,
//!     `spot-providers`,
//!     `leftovers`,
//!     `update`,
//!     `scan-a-branch`,
//!     `destroy`,
//!     `rm` commands.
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
    ArgGroup,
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
use crate::command_line::command_options::{
    all_option,
    by_option,
    destroy_prefix_option,
    flag_option,
    no_enforce_one_round_option,
    optional_argument,
    prefix_option,
    subcommand,
    value_option,
};

/// What:
///     `pub(crate) fn list_command() -> Command` builds `list` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const list_command = () => command('list', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn list_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('list', ...);
    // ```
    return subcommand("list")
        .about("Show all VMs and their state; --prefix shows only one round's own machines and counts the others without naming them")
        .arg(prefix_option())
        ;
}

/// What:
///     `pub(crate) fn spot_providers_command() -> Command` builds `spot-providers` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spot_providers_command = () => command('spot-providers', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn spot_providers_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('spot-providers', ...);
    // ```
    return subcommand("spot-providers")
        .about("Show each spot provider this computer rented from as good or naughty, with its kept and taken-away counts and its naughty window")
        ;
}

/// What:
///     `pub(crate) fn ls_command() -> Command` builds `ls` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ls_command = () => command('ls', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn ls_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('ls', ...);
    // ```
    return subcommand("ls").hide(true).arg(prefix_option());
}

/// What:
///     `pub(crate) fn leftovers_command() -> Command` builds `leftovers` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leftovers_command = () => command('leftovers', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn leftovers_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('leftovers', ...);
    // ```
    return subcommand("leftovers")
        .about("Name the folders under the account's vms directory that no machine of this backend is behind and any kept run-commit templates, each with the command that removes it, and remove nothing")
        ;
}

/// What:
///     `pub(crate) fn update_command() -> Command` builds `update` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const update_command = () => command('update', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn update_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('update', ...);
    // ```
    return subcommand("update")
        .about("Re-download and rebuild all template images, or with --only-what-changed renew only the images whose source changed")
        .arg(flag_option("only-what-changed", "Renew only what changed: download a base image only when its publisher offers other bytes, rebuild a template only when its base image or its recipe changed, and renew an aged Windows evaluation template; without this flag every image is downloaded and every template rebuilt"))
        ;
}

/// What:
///     `pub(crate) fn scan_a_branch_command() -> Command` builds `scan-a-branch` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan_a_branch_command = () => command('scan-a-branch', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn scan_a_branch_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('scan-a-branch', ...);
    // ```
    return subcommand("scan-a-branch")
        .about("Check a Git branch for machine details that must stay out of a push")
        .long_about("mvm scan-a-branch: scan what a branch adds for traces a branch may not publish")
        .after_help("Exits 0 when nothing of a refusing class is found, its own status 1 when something is, and its refusal status 2 when the branch could not be read. Each finding prints its place and its class, never the text it matched.")
        .arg(value_option("base", "ref", "what the branch is read against, origin/main when omitted").default_value("origin/main"))
        .arg(value_option("head", "ref", "the side the scan reads, HEAD when omitted").default_value("HEAD"))
        .arg(value_option("live-listing", "file", "a file of live machine names, one per line; the scan calls no provider when it is given, and prints no name from it"))
        .arg(value_option("backend", "kind", "the backend a listing is made through when no file is given, also MVM_BACKEND"))
        ;
}

/// What:
///     `pub(crate) fn destroy_command() -> Command` builds `destroy` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const destroy_command = () => command('destroy', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn destroy_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('destroy', ...);
    // ```
    return subcommand("destroy")
        .about("Stop and delete the machines one word names: on OVHcloud --by name ends every machine the listing holds under the name and --by id ends the one machine with that identifier; on Google Cloud --by run-name ends every machine a run-commit of that name made; --all ends nothing without --prefix, which ends one round's machines, or --no-enforce-one-round, which ends every managed VM")
        .arg(all_option())
        .arg(destroy_prefix_option())
        .arg(no_enforce_one_round_option())
        .arg(by_option())
        .arg(optional_argument("name", "NAME"))
        // What: the group makes clap require exactly one of `--all` and the name word.
        // Why:  clap then refuses a destroy with neither or both, naming the missing or conflicting word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.group(new ArgGroup().args(['name', 'all']).required(true).multiple(false))
        // ```
        .group(ArgGroup::new("target").args(["name", "all"]).required(true))
        ;
}

/// What:
///     `pub(crate) fn rm_command() -> Command` builds `rm` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rm_command = () => command('rm', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn rm_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('rm', ...);
    // ```
    return subcommand("rm")
        .hide(true)
        .arg(all_option())
        .arg(destroy_prefix_option())
        .arg(no_enforce_one_round_option())
        .arg(by_option())
        .arg(optional_argument("name", "NAME"))
        // What: the same exclusive group as `destroy` makes `rm` take exactly one of name and `--all`.
        // Why:  the hidden alias shares destroy's two forms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.group(new ArgGroup().args(['name', 'all']).required(true).multiple(false))
        // ```
        .group(ArgGroup::new("target").args(["name", "all"]).required(true));
}
