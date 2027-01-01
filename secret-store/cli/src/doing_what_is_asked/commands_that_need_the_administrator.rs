//! What:
//! Does what was typed when the command needs the administrator.
//! Why:
//! Each of these commands says what it allows before `sudo` asks,
//! and then hands over to the command that needs the administrator.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function setFromTheCommandLine(name: string, masterKey?: string, more: string[]): Promise<number>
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
/// The sentence before `sudo` says where a value goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdout.isTTY`.
/// ```
use std::io::IsTerminal;

/// What:
/// The types for paths.
/// Why:
/// The installed command and the program's own file are named by one.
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
/// Write a line of the answer.
/// Why:
/// Installing offers the shells after the administrator's part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::say;

/// What:
/// What each administrator command does.
/// Why:
/// This file only puts them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAShell /* ... */ } from './index.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_a_question::yes,
    asking_how_tightly::how_tightly,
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
    },
    changing_master_keys::{
        after_a_bios_update,
        before_a_bios_update,
        new_master_key,
        show_a_master_key,
        which_to_show,
    },
    offering_to_every_shell::{
        every_shell,
        offer_to_every_shell,
        somebody_is_there,
        take_the_lines_back,
    },
    secrets_for_apps::change_an_app_password,
};

/// What:
/// Installing and uninstalling.
/// Why:
/// The administrator does both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { install, uninstall } from '../installing/index.ts';
/// ```
use crate::installing::{
    install::install,
    master_keys_on_this_computer::LockTo,
    uninstall::uninstall,
};

/// What:
/// The kinds of master keys.
/// Why:
/// A person says which kind a new one is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind } from '../keeping_secrets_in_files/the_folder_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::the_folder_of_master_keys::Kind;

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
/// Sets a secret from what was typed.
/// Why:
/// A value on the line shows before the administrator is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function setFromTheCommandLine(name: string, masterKey?: string, more: string[]): Promise<number>
/// ```
pub(super) fn set_from_the_command_line(
    name: String,
    master_key: Option<String>,
    more: &[OsString],
) -> Result<i32, String> {
    refuse_a_value_on_the_line(&name, more)?;
    if is_the_administrator() {
        return set(&name, master_key);
    }
    return ask_and_hand_over(&name, master_key);
}

/// What:
/// Shows one secret from what was typed.
/// Why:
/// The administrator is asked after the name was checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function showFromTheCommandLine(name: string, arguments: string[]): Promise<number>
/// ```
pub(super) fn show_from_the_command_line(
    name: String,
    arguments: &[OsString],
) -> Result<i32, String> {
    must_be_there(&name)?;
    let place: &str = if std::io::stdout().is_terminal() {
        "is shown in this terminal"
    } else {
        "is written to where the output of this command goes"
    };
    let allows: String = format!("{name} {place}");
    continue_as_the_administrator(Path::new(COMMAND), arguments, &allows)?;
    return show(&name);
}

/// What:
/// Removes one secret from what was typed.
/// Why:
/// The administrator is asked after the name was checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeFromTheCommandLine(name: string, arguments: string[]): Promise<number>
/// ```
pub(super) fn remove_from_the_command_line(
    name: String,
    arguments: &[OsString],
) -> Result<i32, String> {
    must_be_there(&name)?;
    let allows: String = format!("{name} is removed for good");
    continue_as_the_administrator(Path::new(COMMAND), arguments, &allows)?;
    return remove(&name);
}

/// What:
/// Shows one master key from what was typed.
/// Why:
/// The administrator is asked after the name was checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function keyFromTheCommandLine(name?: string, arguments: string[]): Promise<number>
/// ```
pub(super) fn key_from_the_command_line(
    name: Option<String>,
    arguments: &[OsString],
) -> Result<i32, String> {
    let shown = which_to_show(name.as_deref())?;
    let place: &str = if std::io::stdout().is_terminal() {
        "is shown in this terminal"
    } else {
        "is written to where the output of this command goes"
    };
    let allows: String = format!("the master key {shown} {place}");
    continue_as_the_administrator(Path::new(COMMAND), arguments, &allows)?;
    return show_a_master_key(name.as_deref());
}

/// What:
/// Makes another master key from what was typed.
/// Why:
/// The administrator is asked before the key exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function newMasterKeyFromTheCommandLine(name: string, onlyHere: boolean, withACopy: boolean, arguments: string[]): Promise<number>
/// ```
pub(super) fn new_master_key_from_the_command_line(
    name: String,
    only_here: bool,
    with_a_copy: bool,
    arguments: &[OsString],
) -> Result<i32, String> {
    let mut for_sudo: Vec<OsString> = arguments.to_vec();
    let is_only_here: bool = if only_here || with_a_copy {
        only_here
    } else {
        let answer: bool = yes(&format!(
            "Should {name} open only on this computer? Then nobody can use it from a backup, and you cannot either."
        ))?;
        let option: &str = if answer {
            "--only-here"
        } else {
            "--with-a-copy"
        };
        for_sudo.push(OsString::from(option));
        answer
    };
    let kind: Kind = if is_only_here {
        Kind::OnlyHere
    } else {
        Kind::WithACopy
    };
    let allows: String = format!("a new master key {name} is made");
    continue_as_the_administrator(Path::new(COMMAND), &for_sudo, &allows)?;
    return new_master_key(&name, kind);
}

/// What:
/// Leaves the security chip out before a BIOS update.
/// Why:
/// The administrator is asked first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function beforeBiosUpdateFromTheCommandLine(arguments: string[]): Promise<number>
/// ```
pub(super) fn before_bios_update_from_the_command_line(
    arguments: &[OsString]
) -> Result<i32, String> {
    continue_as_the_administrator(
        Path::new(COMMAND),
        arguments,
        "your master keys open without the security chip until the next start of this computer",
    )?;
    return before_a_bios_update();
}

/// What:
/// Brings master keys back after a BIOS update.
/// Why:
/// The administrator is asked first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function afterBiosUpdateFromTheCommandLine(arguments: string[]): Promise<number>
/// ```
pub(super) fn after_bios_update_from_the_command_line(
    arguments: &[OsString]
) -> Result<i32, String> {
    continue_as_the_administrator(
        Path::new(COMMAND),
        arguments,
        "secret tries your master keys, and asks you before it changes anything",
    )?;
    return after_a_bios_update();
}

/// What:
/// Changes or removes an app password.
/// Why:
/// The administrator is asked first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function appPasswordFromTheCommandLine(name: string, remove: boolean, arguments: string[]): Promise<number>
/// ```
pub(super) fn app_password_from_the_command_line(
    name: String,
    remove: bool,
    arguments: &[OsString],
) -> Result<i32, String> {
    let allows: String = if remove {
        format!("the app password {name} is removed, and its apps get nothing any more")
    } else {
        format!("a new app password {name} is made and shown once, and an old one stops working")
    };
    continue_as_the_administrator(Path::new(COMMAND), arguments, &allows)?;
    return change_an_app_password(&name, remove);
}

/// What:
/// Installs the command and the service.
/// Why:
/// The administrator is asked unless this run already is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function installFromTheCommandLine(lockTo?: LockTo, arguments: string[]): Promise<number>
/// ```
pub(super) fn install_from_the_command_line(
    lock_to: Option<LockTo>,
    arguments: &[OsString],
) -> Result<i32, String> {
    if is_the_administrator() {
        return install(&this_program()?, how_tightly(lock_to)?);
    }
    let mut for_sudo: Vec<OsString> = arguments.to_vec();
    if lock_to.is_none()
        && let Some(chosen) = how_tightly(None)?
    {
        for_sudo.extend(["--lock-to", chosen.as_text()].map(OsString::from));
    }
    let allows: &str = if Path::new(COMMAND).exists() {
        "this version of secret takes the place of the installed one; your secrets and the rules stay as they are"
    } else {
        "secret is installed, which is the command, its service, settings for sudo and Podman and the folder ~/.config/secret"
    };
    let code: i32 = ThroughSudo::prepare(&this_program()?, &for_sudo)?.wait(allows)?;
    if code != 0 {
        return Ok(code);
    }
    if !somebody_is_there() {
        return every_shell();
    }
    say("");
    return offer_to_every_shell();
}

/// What:
/// Removes the command and the service.
/// Why:
/// The administrator is asked unless this run already is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function uninstallFromTheCommandLine(arguments: string[]): Promise<number>
/// ```
pub(super) fn uninstall_from_the_command_line(arguments: &[OsString]) -> Result<i32, String> {
    if is_the_administrator() {
        return uninstall();
    }
    let code: i32 = ThroughSudo::prepare(&this_program()?, arguments)?.wait(
        "secret is taken off this computer; your secrets, the rules and the master keys stay in ~/.config/secret",
    )?;
    if code == 0 {
        take_the_lines_back()?;
    }
    return Ok(code);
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
