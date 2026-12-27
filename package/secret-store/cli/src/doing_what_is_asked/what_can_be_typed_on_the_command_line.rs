//! What:
//! The command line that a person can type.
//! Why:
//! The help text and the parser come from these types,
//! and the code that runs each command is in a file beside this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_can_be_typed_on_the_command_line.ts
//! export type Typed = { command: string /* ... */ };
//! ```

/// What:
/// The type for a path that owns its text.
/// Why:
/// Some hidden commands and build steps take one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// Text of the system.
/// Why:
/// Programs and their options are passed on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The kinds of master keys.
/// Why:
/// A person says which kind a new one is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LockTo } from '../installing/master_keys_on_this_computer.ts';
/// ```
use crate::installing::master_keys_on_this_computer::LockTo;

/// What:
/// The shells that someone has stand-ins in.
/// Why:
/// `secret init` asks which shells it should give stand-ins to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './settling_into_a_terminal.ts';
/// ```
use crate::doing_what_is_asked::settling_into_a_terminal::Shell;

/// What:
/// The command line parser.
/// `clap` is by far the most used one for Rust.
/// `Parser` and `Subcommand`,
/// written above a type,
/// make commands and options out of its parts.
/// Why:
/// A mistyped command gets an answer that says what to type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command, constant, object } from '@optique/core';
/// ```
use clap::{
    Parser,
    Subcommand,
};

/// What:
/// Everything that can be typed.
/// Why:
/// The comments above the commands become the help text.
/// This comment would too,
/// which `long_about = None` prevents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandLine = object({ command: or(shell, run, list /* ... */) });
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "secret",
    version,
    about = "Keeps each secret in its own encrypted file and gives programs stand-ins instead.",
    long_about = None,
    disable_help_subcommand = true
)]
pub(super) struct CommandLine {
    /// The command.
    #[command(subcommand)]
    pub(super) command: Typed,
}

/// What:
/// One entry for each command.
/// Why:
/// The hidden ones are typed by systemd and by this program itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Typed = 'shell' | 'list' | { run: string[] } /* ... */;
/// ```
#[derive(Debug, Subcommand)]
pub(super) enum Typed {
    /// Start a shell in which programs get stand-ins
    Shell,
    /// Start a program that needs more than a stand-in,
    /// or that ignores the service
    Run {
        /// The program and everything for it
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        program: Vec<OsString>,
    },
    /// List the secrets and where each may go
    List,
    /// Say how the service is doing
    Status,
    /// Say what is not in order and what to do about it
    Doctor,
    /// Add or change one secret,
    /// without showing the old value
    Set {
        /// Its name,
        /// which is also the name of the variable
        name: String,
        /// The master key for a new secret;
        /// without it you are asked
        #[arg(long)]
        master_key: Option<String>,
        /// The value does not belong here
        #[arg(hide = true, trailing_var_arg = true, allow_hyphen_values = true)]
        more: Vec<OsString>,
    },
    /// Show one secret
    Show {
        /// Its name
        name: String,
    },
    /// Remove one secret
    Remove {
        /// Its name
        name: String,
    },
    /// Show the master key that you keep a copy of
    Key {
        /// The name of another master key
        name: Option<String>,
    },
    /// Make another master key,
    /// besides the two that every installation has
    NewMasterKey {
        /// Its name
        name: String,
        /// It opens only on this computer
        #[arg(long, conflicts_with = "with_a_copy")]
        only_here: bool,
        /// You keep a copy of it
        #[arg(long)]
        with_a_copy: bool,
    },
    /// Type this before you update the BIOS or change its settings
    BeforeBiosUpdate,
    /// Look whether everything still opens,
    /// and what to do if not
    AfterBiosUpdate,
    /// Edit the rules
    Rules {
        /// A finished copy to save
        #[arg(long, hide = true)]
        save: Option<PathBuf>,
    },
    /// Get one secret for an app,
    /// which hands over its app password as input
    Get {
        /// The name of the secret
        name: String,
        /// The name of the app password
        #[arg(long = "with")]
        app_password: String,
    },
    /// Make a new app password and show it once
    AppPassword {
        /// Its name,
        /// as in the rules
        name: String,
        /// Remove it instead
        #[arg(long)]
        remove: bool,
    },
    /// Choose the shells that have stand-ins in every new terminal
    Init {
        /// Print the script for this shell instead
        shell: Option<Shell>,
        /// Give every shell the line,
        /// without a question
        #[arg(long, conflicts_with_all = ["shell", "no_shell"])]
        every_shell: bool,
        /// Take every line out
        #[arg(long, conflicts_with_all = ["shell", "every_shell"])]
        no_shell: bool,
        /// The number of the shell that is already running
        #[arg(long = "for", hide = true)]
        process: Option<u32>,
    },
    /// Install the command and the service for yourself
    Install {
        /// How tightly master keys are tied to this computer;
        /// without it you are asked
        #[arg(long)]
        lock_to: Option<LockTo>,
    },
    /// Remove the command and the service,
    /// and leave the secrets where they are
    Uninstall,
    /// Be the service
    #[command(hide = true)]
    Service {
        /// The folder with the rules and the secrets
        #[arg(long)]
        files: PathBuf,
        /// The home folder of the person
        #[arg(long)]
        home: String,
        /// The number of the person
        #[arg(long)]
        person: u32,
        /// The number of the group of the command
        #[arg(long)]
        group_of_the_command: u32,
    },
    /// Open the master keys for the service
    #[command(hide = true)]
    HandOverMasterKeys {
        /// The number of the person
        #[arg(long)]
        person: u32,
    },
    /// Write the list of certificates again
    #[command(hide = true)]
    RenewCertificates {
        /// The number of the person
        #[arg(long)]
        person: u32,
    },
    /// Prepare the settings of a container that gets a stand-in
    #[command(hide = true)]
    Precreate,
    /// Open the door that Podman runs as a hook inside a container
    #[command(hide = true, name = "open-the-door")]
    OpenTheDoor {
        /// The port of the service and of the door
        #[arg(long)]
        port: u16,
        /// The resolv.conf that the container got
        #[arg(long)]
        names: PathBuf,
        /// The hosts file that the container got
        #[arg(long)]
        hosts: PathBuf,
        /// The folder with the two certificate lists of this container
        #[arg(long)]
        certificates: Option<PathBuf>,
    },
}
