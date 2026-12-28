//! What:
//! Reads what was typed and starts the right part.
//! Why:
//! Everything that a person can type is described here once.
//! The help text comes from the same place.
//! What each command does is in two sibling files,
//! one for those that need the administrator and one for the rest.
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
/// The type for a path that owns its text.
/// Why:
/// The other name of this program is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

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
};

/// What:
/// The commands and options that a person can type.
/// Why:
/// The parser types and their values live in a file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Typed } from './what_can_be_typed_on_the_command_line.ts';
/// ```
use crate::doing_what_is_asked::what_can_be_typed_on_the_command_line::{
    CommandLine,
    Typed,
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
/// What each command does.
/// Why:
/// This file only picks one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAShell /* ... */ } from './index.ts';
/// import { setFromTheCommandLine } from './commands_that_need_the_administrator.ts';
/// import { rulesFromTheCommandLine } from './commands_that_need_no_administrator.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_the_service::connect,
    checking_the_store::check,
    commands_that_need_no_administrator::{
        be_the_service_from_the_command_line,
        get_from_the_command_line,
        hand_over_master_keys_from_the_command_line,
        renew_certificates_from_the_command_line,
        rules_from_the_command_line,
    },
    commands_that_need_the_administrator::{
        after_bios_update_from_the_command_line,
        app_password_from_the_command_line,
        before_bios_update_from_the_command_line,
        install_from_the_command_line,
        key_from_the_command_line,
        new_master_key_from_the_command_line,
        remove_from_the_command_line,
        set_from_the_command_line,
        show_from_the_command_line,
        uninstall_from_the_command_line,
    },
    giving_up_the_group::give_up_the_group,
    looking_at_the_store::{
        list,
        status,
    },
    offering_to_every_shell::{
        every_shell,
        explain_the_line,
        no_shell,
        offer_to_every_shell,
        offer_when_a_person_uses_a_command,
    },
    preparing_a_container::precreate_from_the_command_line,
    running_a_program::{
        Asked,
        ask_about_a_program,
        run_a_program,
    },
    settling_into_a_terminal::{
        script_for,
        settle_into,
    },
    starting_a_shell::start_a_shell,
};

/// What:
/// Does the work of a step of a build when this program is started under another name,
/// and becomes the real runtime.
/// Why:
/// The other name is a link to this program,
/// which a build names as its runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calledByAnotherName = (argv: string[]) => basename(argv[0]) !== 'secret';
/// ```
fn called_by_another_name(arguments: &[OsString]) -> bool {
    let Some(first) = arguments.first() else {
        return false;
    };
    let name = PathBuf::from(first);
    return name.file_name().and_then(|one| return one.to_str()) != Some("secret");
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
    if called_by_another_name(&arguments) {
        if let Err(problem) = give_up_the_group() {
            remark(&format!("secret: {problem}"));
            return 1;
        }
        return match crate::preparing_containers::a_build_step_runtime::become_the_runtime(
            arguments.get(1..).unwrap_or_default(),
        ) {
            Ok(code) => code,
            Err(words) => {
                remark(&format!("secret: {words}"));
                1
            }
        };
    }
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
    if let Err(problem) = offer_when_a_person_uses_a_command(arguments) {
        remark(&format!("secret: {problem}"));
    }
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
        Typed::Doctor => check(),
        Typed::Set {
            name,
            master_key,
            more,
        } => set_from_the_command_line(name, master_key, &more),
        Typed::Show {
            name,
        } => show_from_the_command_line(name, arguments),
        Typed::Remove {
            name,
        } => remove_from_the_command_line(name, arguments),
        Typed::Key {
            name,
        } => key_from_the_command_line(name, arguments),
        Typed::NewMasterKey {
            name,
            only_here,
            with_a_copy,
        } => new_master_key_from_the_command_line(name, only_here, with_a_copy, arguments),
        Typed::BeforeBiosUpdate => before_bios_update_from_the_command_line(arguments),
        Typed::AfterBiosUpdate => after_bios_update_from_the_command_line(arguments),
        Typed::Rules {
            save,
        } => rules_from_the_command_line(save),
        Typed::Get {
            name,
            app_password,
        } => get_from_the_command_line(connection, name, app_password),
        Typed::AppPassword {
            name,
            remove,
        } => app_password_from_the_command_line(name, remove, arguments),
        Typed::Init {
            shell: None,
            every_shell: true,
            ..
        } => every_shell(),
        Typed::Init {
            shell: None,
            no_shell: true,
            ..
        } => no_shell(),
        Typed::Init {
            shell: None,
            ..
        } => offer_to_every_shell(),
        Typed::Init {
            shell: Some(shell),
            process: Some(process),
            ..
        } => settle_into(shell, process),
        // A person who reads this has typed what belongs into a file.
        Typed::Init {
            shell: Some(shell),
            process: None,
            ..
        } if std::io::stdout().is_terminal() => explain_the_line(shell),
        Typed::Init {
            shell: Some(shell),
            process: None,
            ..
        } => {
            say(&script_for(shell, &CommandLine::command()));
            Ok(0)
        }
        Typed::Install {
            lock_to,
        } => install_from_the_command_line(lock_to, arguments),
        Typed::Uninstall => uninstall_from_the_command_line(arguments),
        Typed::Service {
            files,
            home,
            person,
            group_of_the_command,
        } => be_the_service_from_the_command_line(files, home, person, group_of_the_command),
        Typed::HandOverMasterKeys {
            person,
        } => hand_over_master_keys_from_the_command_line(person),
        Typed::RenewCertificates {
            person,
        } => renew_certificates_from_the_command_line(person),
        Typed::Precreate => precreate_from_the_command_line(),
        Typed::OpenTheDoor {
            port,
            names,
            hosts,
            certificates,
        } => match crate::starting_programs::a_door_into_a_containers_network::open_the_door(
            port,
            &names,
            &hosts,
            certificates.as_deref(),
        ) {
            Ok(()) => Ok(0),
            Err(problem) => Err(problem),
        },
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
