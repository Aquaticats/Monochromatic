//! What:
//!     The `create`,
//!     `sizes`,
//!     `shell`,
//!     `exec`,
//!     `run`,
//!     `run-commit` commands.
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
    ArgAction::Append,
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
    MINIMUM_COUNT,
    MINIMUM_QUOTA_WAIT_SECONDS,
    disk_option,
    flag_option,
    from_option,
    image_option,
    keep_no_disk_option,
    location_option,
    memory_option,
    needs_vm_option,
    network_option,
    no_run_report_option,
    no_spot_option,
    quota_wait_seconds_option,
    ranged_integer_option,
    rental_option,
    repeated_argument,
    required_argument,
    screen_option,
    server_type_option,
    subcommand,
    value_option,
    vcpus_option,
};

/// What:
///     `pub(crate) fn create_command() -> Command` builds `create` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const create_command = () => command('create', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn create_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('create', ...);
    // ```
    return subcommand("create")
        .about("Create and start a new VM; a create that writes neither --vcpus nor --memory is given the default floors of 4 vCPUs and 8 GiB")
        .arg(from_option())
        .arg(image_option())
        .arg(server_type_option())
        .arg(value_option("delete-after", "DURATION", "After how long the provider deletes the machine whatever happens here, as the duration the provider's own flag takes (for example 30m or 1d2h3m4s); Google Cloud's Compute Engine machines support it, and every other backend refuses it"))
        .arg(value_option("end-with-process", "PID", "Process number on this computer the machine ends with: its record names that process with its start time before the provider is asked, so the next mvm command on that provider ends the machine and its disk once the process is gone, and the machine is kept while the process runs; works with every rented backend and auto wherever the machine lands, on local backends where the sweep exists; refused before anything is made when no such process runs; may stand beside --delete-after, and whichever comes first ends the machine"))
        .arg(location_option())
        .arg(needs_vm_option())
        .arg(network_option())
        .arg(quota_wait_seconds_option())
        .arg(rental_option())
        .arg(no_spot_option())
        .arg(screen_option())
        .arg(vcpus_option())
        .arg(memory_option())
        .arg(disk_option())
        .arg(required_argument("name", "NAME"))
        ;
}

/// What:
///     `pub(crate) fn sizes_command() -> Command` builds `sizes` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sizes_command = () => command('sizes', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn sizes_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('sizes', ...);
    // ```
    return subcommand("sizes")
        .about("Print what a create with the same arguments would take, and what it costs, without making anything; with no numbers it prints the size the default floors of 4 vCPUs and 8 GiB select")
        .arg(image_option())
        .arg(server_type_option())
        .arg(location_option())
        .arg(needs_vm_option())
        .arg(rental_option())
        .arg(no_spot_option())
        .arg(vcpus_option())
        .arg(memory_option())
        .arg(disk_option())
        ;
}

/// What:
///     `pub(crate) fn shell_command() -> Command` builds `shell` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shell_command = () => command('shell', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn shell_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('shell', ...);
    // ```
    return subcommand("shell")
        .about("Open a serial console to a running VM")
        .arg(required_argument("name", "NAME"));
}

/// What:
///     `pub(crate) fn exec_command() -> Command` builds `exec` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exec_command = () => command('exec', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn exec_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('exec', ...);
    // ```
    return subcommand("exec")
        .about("Run a command inside a named VM: one word is the whole shell line the guest reads, several words are that command's words")
        .arg(flag_option("stdin", "Hand the guest's command this process's standard input, so a command that reads its input can be given one; without it the command reads an input that is already at its end, and a command that reads its input ends at once instead of waiting for input that never comes. Over ssh only: the libvirt backend reaches its guest through the QEMU guest agent, which passes a command no input this host could write to, so that backend refuses this flag"))
        .arg(required_argument("name", "NAME"))
        .arg(repeated_argument("command", "COMMAND"))
        ;
}

/// What:
///     `pub(crate) fn run_command() -> Command` builds `run` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run_command = () => command('run', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn run_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('run', ...);
    // ```
    return subcommand("run")
        .about("Create an ephemeral VM, run a command, then destroy it")
        .arg(from_option())
        .arg(image_option())
        .arg(needs_vm_option())
        .arg(network_option())
        .arg(quota_wait_seconds_option())
        .arg(rental_option())
        .arg(no_spot_option())
        .arg(screen_option())
        .arg(vcpus_option())
        .arg(memory_option())
        .arg(no_run_report_option())
        .arg(repeated_argument("command", "COMMAND"));
}

/// What:
///     `pub(crate) fn run_commit_command() -> Command` builds `run-commit` and its options,
///     positionals and sentences.
/// Why:
///     The command's help is printed from this declaration and compared with today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run_commit_command = () => command('run-commit', object({ ... }), { brief: message`...` });
/// ```
pub(crate) fn run_commit_command() -> Command {
    // What: `subcommand` starts the command with its hidden help flag.
    // Why:  every command answers `--help` the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command('run-commit', ...);
    // ```
    return subcommand("run-commit")
        .about("Run a command line on a fresh machine in a checkout of the caller's pushed commit")
        .arg(flag_option("again-when-taken-away", "Run the command again from the beginning on another machine when its provider took the machine back or it went away for a reason that is not the command's own; after a second machine is taken away the next is not spot unless --rental spot was asked, and a provider that answers only a status cannot tell the command's own 121 apart from a gone machine; a run that rents no machine and so starts no command, including when a provider did not answer, ends with 120; runs with --backend auto, --backend gcloud, --backend aws and --backend beam, and is refused on backends whose machines nobody takes away"))
        .arg(flag_option("as-normal-user", "Run the command line as a normal user account that can use sudo without a password, instead of as root; mvm's own steps before the command still run as root, and the checkout, home and temporary folders belong to the account; the default stays root"))
        .arg(value_option("commit", "REVISION", "Commit to run in the checkout, as any revision git rev-parse takes; omitted runs the worktree's HEAD and refuses uncommitted changes; the commit must be pushed to the remote"))
        .arg(value_option("image", "NAME", "Guest system a run-commit machine boots: windows makes a Windows machine under the hyper-v backend; leave out --image for a Linux machine"))
        .arg(keep_no_disk_option())
        .arg(value_option("name", "NAME", "Name the persistent template (the local libvirt qcow2 file, Beam's template or Google Cloud's kept boot disk) and the machine's words (unless --prefix also names them): the machine takes the words of --name cut to each place's limit with random digits, and a name too long for a place is shortened there from whole words and a digest of the full name, with one line saying the name it is kept under; omitted derives a stable name from the worktree's folder or branch words and canonical path"))
        .arg(value_option("location", "REGIONS", "Regions the aws backend's run-commit machine may be made in, separated by commas; omitted searches every enabled region"))
        .arg(value_option("prefix", "WORDS", "Words naming the ephemeral machine, and the derived template when --name is absent, such as fix-lint; it wins the machine's words over --name, a round's two letters such as qd still work, and omitted uses --name's words or the worktree's folder or branch words; words with no letter or digit are refused"))
        .arg(value_option("needs", "NEED", "What the machine must carry beyond what the command's words show: rust (Rust and a C compiler), npm (the repository's npm packages), android (the Android SDK and Java), android-ndk (the Android NDK), pinned-tools (the repository's pinned build tools), java (only the JDK), windows-target (the Windows Rust target and its linker), qml (the Qt QML runtime), desktop (the desktop packages), or a package folder such as package/music-player/android-app; repeat for more, what is named is added to what the command's words ask for, and an unknown name is refused with the list").action(Append))
        .arg(needs_vm_option())
        .arg(ranged_integer_option("quota-wait-seconds", "SECONDS", "Longest a Beam or Google Cloud create refused by the account's processor quota waits for room before failing, in seconds; omitted waits until the provider accepts the request or the process receives SIGINT or SIGTERM, and 0 fails at once on the refusal", MINIMUM_QUOTA_WAIT_SECONDS))
        .arg(rental_option())
        .arg(no_spot_option())
        .arg(ranged_integer_option("vcpus", "COUNT", "Fewest virtual CPUs a fresh machine may have", MINIMUM_COUNT))
        .arg(ranged_integer_option("memory", "GIB", "Least memory a fresh machine may have, in gibibytes", MINIMUM_COUNT))
        .arg(ranged_integer_option("disk-gib", "GIB", "Least disk a fresh machine may have, in gibibytes", MINIMUM_COUNT))
        .arg(value_option("write-machine-name", "FILE", "Write the ephemeral machine's name, as mvm exec takes it and nothing else, to this file: a file left from an earlier run is removed before anything is rented, the file's folder must already exist and be writable, the file appears by a rename once mvm exec can reach the machine, follows a replacement machine, and is removed when the machine is destroyed or stays when the machine is kept"))
        .arg(value_option("pull", "PATH", "Copy this guest file to the caller's working folder before the machine is destroyed; repeat for more files, and a relative path starts at the checkout root").action(Append))
        .arg(value_option("push", "PATH", "Copy this local file to the machine after the checkout and before the command starts; a bare path goes to that path below the top of the checkout, local=target writes it at the target (write = or \\ in a name as \\= or \\\\), repeat for more files, and a target outside the checkout must lie below /tmp, /var/tmp or /home/ubuntu").action(Append))
        .arg(no_run_report_option())
        .arg(repeated_argument("command", "COMMAND"))
        ;
}
