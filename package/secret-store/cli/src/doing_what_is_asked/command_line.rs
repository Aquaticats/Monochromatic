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
/// Whether a person sees what this program writes.
/// Why:
/// A script for a shell is of no use to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdout.isTTY`.
/// ```
use std::io::IsTerminal;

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
/// `CommandFactory` gives the description of all of them.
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
        ThroughSudo,
        continue_as_the_administrator,
        is_the_administrator,
    },
    changing_a_secret::{
        ask_and_hand_over,
        must_be_there,
        refuse_a_value_on_the_line,
        remove,
        set,
        show,
        show_the_key,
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
    offering_to_every_shell::{
        explain_the_line,
        offer_to_every_shell,
        somebody_is_there,
        take_the_lines_back,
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
        Shell,
        script_for,
        settle_into,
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
    /// Show the key that opens all secrets,
    /// to keep a copy of it elsewhere
    Key,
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
            more,
        } => {
            refuse_a_value_on_the_line(&name, &more)?;
            if is_the_administrator() {
                return set(&name);
            }
            ask_and_hand_over(&name, arguments)
        }
        Typed::Show {
            name,
        } => {
            must_be_there(&name)?;
            let place: &str = if std::io::stdout().is_terminal() {
                "is shown in this terminal"
            } else {
                "is written to where the output of this command goes"
            };
            let allows: String = format!("{name} {place}");
            continue_as_the_administrator(Path::new(COMMAND), arguments, &allows)?;
            show(&name)
        }
        Typed::Remove {
            name,
        } => {
            must_be_there(&name)?;
            let allows: String = format!("{name} is removed for good");
            continue_as_the_administrator(Path::new(COMMAND), arguments, &allows)?;
            remove(&name)
        }
        Typed::Key => {
            let place: &str = if std::io::stdout().is_terminal() {
                "is shown in this terminal"
            } else {
                "is written to where the output of this command goes"
            };
            let allows: String = format!("the key that opens all your secrets {place}");
            continue_as_the_administrator(Path::new(COMMAND), arguments, &allows)?;
            show_the_key()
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
            let allows: String = if remove {
                format!("the app password {name} is removed, and its apps get nothing any more")
            } else {
                format!(
                    "a new app password {name} is made and shown once, and an old one stops working"
                )
            };
            continue_as_the_administrator(Path::new(COMMAND), arguments, &allows)?;
            change_an_app_password(&name, remove)
        }
        Typed::Init {
            shell: None,
            ..
        } => offer_to_every_shell(),
        Typed::Init {
            shell: Some(shell),
            process: Some(process),
        } => settle_into(shell, process),
        // A person who reads this has typed what belongs into a file.
        Typed::Init {
            shell: Some(shell),
            process: None,
        } if std::io::stdout().is_terminal() => explain_the_line(shell),
        Typed::Init {
            shell: Some(shell),
            process: None,
        } => {
            say(&script_for(shell, &CommandLine::command()));
            Ok(0)
        }
        Typed::Install if is_the_administrator() => install(&this_program()?),
        Typed::Install => {
            let allows: &str = if Path::new(COMMAND).exists() {
                "this version of secret takes the place of the installed one; your secrets, the rules and the key stay as they are"
            } else {
                "secret is installed, which is the command, its service, a setting for sudo and the folder ~/.config/secret"
            };
            let code: i32 = ThroughSudo::prepare(&this_program()?, arguments)?.wait(allows)?;
            if code != 0 || !somebody_is_there() {
                return Ok(code);
            }
            say("");
            offer_to_every_shell()
        }
        Typed::Uninstall if is_the_administrator() => uninstall(),
        Typed::Uninstall => {
            let code: i32 = ThroughSudo::prepare(&this_program()?, arguments)?.wait(
                "secret is taken off this computer; your secrets, the rules and the key stay in ~/.config/secret",
            )?;
            if code == 0 {
                take_the_lines_back()?;
            }
            Ok(code)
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
