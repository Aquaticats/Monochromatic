//! What:
//! Reads what was typed and starts the right part.
//! Why:
//! Everything that a person can type is described here once.
//! The help text comes from the same place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: @optique/run
//! ```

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
/// A connection within this computer.
/// Why:
/// One command opens it before everything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// The types for paths.
/// Why:
/// Some hidden commands take one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The command line parser.
/// `clap` is by far the most used one for Rust.
/// `Parser` and `Subcommand`,
/// written above a type,
/// make commands and options out of its parts.
/// `CommandFactory` gives the description of all of them,
/// and `ValueEnum` makes words to choose from.
/// Why:
/// A mistyped command gets an answer that says what to type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command, constant, object } from '@optique/core';
/// ```
use clap::{
    CommandFactory,
    Parser,
    Subcommand,
    ValueEnum,
};

/// What:
/// Write a line of the answer and one beside it.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark, say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::{
    remark,
    say,
};

/// What:
/// The service.
/// Why:
/// systemd starts it through a hidden command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serve, Start } from '../being_the_service/from_start_to_end.ts';
/// ```
use crate::being_the_service::from_start_to_end::{
    Start,
    serve,
};

/// What:
/// What each command does.
/// Why:
/// This file only picks one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAShell /* ... */ } from './index.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_the_service::connect,
    becoming_the_administrator::{
        continue_as_the_administrator,
        is_the_administrator,
    },
    changing_a_secret::{
        ask_and_hand_over,
        remove,
        set,
        show,
    },
    changing_the_rules::{
        change_the_rules,
        save_the_rules,
    },
    checking_the_store::check,
    giving_up_the_group::give_up_the_group,
    looking_at_the_store::{
        list,
        status,
    },
    running_a_program::{
        Asked,
        ask_about_a_program,
        run_a_program,
    },
    secrets_for_apps::{
        change_an_app_password,
        get,
    },
    settling_into_a_terminal::{
        script_for_fish,
        settle_into_fish,
    },
    starting_a_shell::start_a_shell,
};

/// What:
/// Installing and uninstalling.
/// Why:
/// The administrator does both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { install, renewCertificates, uninstall } from '../installing/index.ts';
/// ```
use crate::installing::{
    certificates_on_disk::renew_certificates,
    install::install,
    uninstall::uninstall,
};

/// What:
/// Where the installed command is.
/// Why:
/// The administrator starts that one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::COMMAND;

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
struct CommandLine {
    /// The command.
    #[command(subcommand)]
    command: Typed,
}

/// What:
/// The shells that `secret init` knows.
/// Why:
/// Each needs a script in its own language.
/// Any other shell can use `secret shell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shell = 'fish';
/// ```
#[derive(Clone, Copy, Debug, ValueEnum)]
enum Shell {
    /// <https://fishshell.com>
    Fish,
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
enum Typed {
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
    /// Look for mistakes in the rules and for secrets that are of no use
    Check,
    /// Add or change one secret,
    /// without showing the old value
    Set {
        /// Its name,
        /// which is also the name of the variable
        name: String,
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
    /// Give every new terminal stand-ins,
    /// with one line in the settings of your shell
    Init {
        /// The shell that reads what this prints
        shell: Shell,
        /// The number of the shell that is already running
        #[arg(long = "for", hide = true)]
        process: Option<u32>,
    },
    /// Install the command and the service for yourself
    Install,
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
    /// Write the list of certificates again
    #[command(hide = true)]
    RenewCertificates {
        /// The number of the person
        #[arg(long)]
        person: u32,
    },
}

/// What:
/// Does what was typed and gives back the exit code.
/// Why:
/// Every failure ends up here as a sentence,
/// and it is told behind the name of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCli(argv: string[]): Promise<number>
/// ```
pub fn run_cli(arguments: Vec<OsString>) -> i32 {
    let typed: Typed = match CommandLine::try_parse_from(&arguments) {
        Ok(line) => line.command,
        Err(answer) => {
            // This is also how the help text and the version are shown.
            if let Err(problem) = answer.print() {
                remark(&format!("secret: {problem}"));
            }
            return answer.exit_code();
        }
    };
    return match do_it(typed, arguments.get(1..).unwrap_or_default()) {
        Ok(code) => code,
        Err(words) => {
            remark(&format!("secret: {words}"));
            1
        }
    };
}

/// What:
/// Does what was typed.
/// `arguments` is the same once more as plain text,
/// for starting this program again.
/// Why:
/// Two commands need the special group of this one.
/// What they need it for is done first,
/// and then the group is given up for everything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function doIt(typed: Typed, args: string[]): Promise<number>
/// ```
fn do_it(
    typed: Typed,
    arguments: &[OsString],
) -> Result<i32, String> {
    let asked: Option<Result<Asked, String>> = match &typed {
        Typed::Run {
            program,
        } => program.first().map(ask_about_a_program),
        _ => None,
    };
    // Who opened a connection is settled when it is opened.
    let connection: Option<Result<UnixStream, String>> = match &typed {
        Typed::Get {
            ..
        } => Some(connect()),
        _ => None,
    };
    give_up_the_group()?;
    return match typed {
        Typed::Shell => start_a_shell(),
        Typed::Run {
            program,
        } => match asked {
            Some(answer) => run_a_program(answer?, program.get(1..).unwrap_or_default()),
            None => Err(String::from("name a program")),
        },
        Typed::List => list(),
        Typed::Status => status(),
        Typed::Check => check(),
        Typed::Set {
            name,
        } if is_the_administrator() => set(&name),
        Typed::Set {
            name,
        } => ask_and_hand_over(&name, arguments),
        Typed::Show {
            name,
        } => {
            continue_as_the_administrator(Path::new(COMMAND), arguments)?;
            show(&name)
        }
        Typed::Remove {
            name,
        } => {
            continue_as_the_administrator(Path::new(COMMAND), arguments)?;
            remove(&name)
        }
        Typed::Rules {
            save: Some(copy),
        } => save_the_rules(&copy),
        Typed::Rules {
            save: None,
        } => change_the_rules(),
        Typed::Get {
            name,
            app_password,
        } => match connection {
            Some(open) => get(open?, &name, &app_password),
            None => Err(String::from("name a secret")),
        },
        Typed::AppPassword {
            name,
            remove,
        } => {
            continue_as_the_administrator(Path::new(COMMAND), arguments)?;
            change_an_app_password(&name, remove)
        }
        Typed::Init {
            shell: Shell::Fish,
            process: None,
        } => {
            say(&script_for_fish(&CommandLine::command()));
            Ok(0)
        }
        Typed::Init {
            shell: Shell::Fish,
            process: Some(process),
        } => settle_into_fish(process),
        Typed::Install => {
            continue_as_the_administrator(&this_program()?, arguments)?;
            install(&this_program()?)
        }
        Typed::Uninstall => {
            continue_as_the_administrator(&this_program()?, arguments)?;
            uninstall()
        }
        Typed::Service {
            files,
            home,
            person,
            group_of_the_command,
        } => match serve(&Start {
            files,
            home,
            person,
            group_of_the_command,
        }) {
            Ok(()) => Ok(0),
            Err(problem) => Err(problem.to_string()),
        },
        Typed::RenewCertificates {
            person,
        } => renew_certificates(person),
    };
}

/// What:
/// The file of this program.
/// Why:
/// Before the first installation it can be anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thisProgram = () => process.execPath;
/// ```
fn this_program() -> Result<PathBuf, String> {
    return match std::env::current_exe() {
        Ok(path) => Ok(path),
        Err(problem) => Err(format!("this program cannot find its own file: {problem}")),
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // command_line.unit.test.ts
/// ```
#[cfg(test)]
#[path = "command_line_tests.rs"]
mod tests;
