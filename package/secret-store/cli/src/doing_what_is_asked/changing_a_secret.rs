//! What:
//! `secret set`,
//! `secret show` and `secret remove`.
//! Why:
//! The administrator does these,
//! so each of them is confirmed.
//! A new value is typed first and confirmed last.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function set(name: string): number; function show(name: string): number; function remove(name: string): number;
//! ```

/// What:
/// Text of the system.
/// Why:
/// What was typed is passed on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// Files.
/// Why:
/// The key and a number from the installation are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// `IsTerminal` tells whether a person is at the other end.
/// Why:
/// A value can be typed or come from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdin.isTTY`.
/// ```
use std::io::{
    self,
    IsTerminal,
    Read,
    Write,
};

/// What:
/// The type for a borrowed path.
/// Why:
/// The installed command is named by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// Real values pass through here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Writes a line of the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::say;

/// What:
/// Typing a value without showing it,
/// handing it to the administrator,
/// and what the rules say about a secret.
/// Why:
/// `secret set` needs all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ThroughSudo } from './becoming_the_administrator.ts';
/// import { readAHiddenValue } from './reading_a_hidden_value.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_a_question::{
        number_up_to,
        yes,
    },
    becoming_the_administrator::ThroughSudo,
    checking_the_store::is_read_with_a_password,
    looking_at_the_store::{
        look,
        master_keys_of_the_person,
        rule_for,
        whose_secrets,
    },
    reading_a_hidden_value::read_a_hidden_value,
};

/// What:
/// The names,
/// the key and the files of secrets.
/// Why:
/// Only one secret is ever touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfSecrets, SecretName, TheKey } from '../keeping_secrets_in_files/index.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_master_keys::{
        MasterKeyName,
        THIS_COMPUTER,
        WITH_A_COPY,
    },
    names_of_secrets::SecretName,
    one_file_for_each_secret::{
        FolderOfSecrets,
        SecretProblem,
        SetResult,
    },
    the_folder_of_master_keys::{
        FolderOfMasterKeys,
        Kind,
    },
    the_key::KeyForWriting,
};

/// What:
/// Opening the folder of a person and one master key.
/// Why:
/// Both are for the administrator alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openOne, openTheFolderOf } from '../installing/index.ts';
/// ```
use crate::installing::{
    files_of_a_person::open_the_folder_of,
    master_keys_on_this_computer::{
        Locked,
        open_one,
    },
};

/// What:
/// Where everything of a person is.
/// Why:
/// The folder is checked before anything in it is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheFolder } from '../places_on_this_computer/the_folder_of_a_person.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    the_folder_of_a_person::TheFolder,
    where_everything_is::{
        COMMAND,
        folder_files,
        folder_of,
    },
};

/// What:
/// Checking rules.
/// Why:
/// A new secret without a rule is of no use yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rules } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::Rules;

/// What:
/// Opens the folder of whoever asked the administrator.
/// Why:
/// Editing the rules needs it as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTheirFolder(): { person: Person; folder: TheFolder }
/// ```
pub fn open_their_folder() -> Result<(Person, TheFolder), String> {
    let person: Person = Person::who_asked_the_administrator()?;
    let folder: TheFolder = open_the_folder_of(&person)?;
    return Ok((person, folder));
}

/// The master key that a secret is locked with,
/// or nothing if there is no such secret.
fn master_key_of(
    secrets: &FolderOfSecrets,
    name: &SecretName,
) -> Result<Option<MasterKeyName>, String> {
    return match secrets.what_is_there() {
        Ok(mut found) => Ok(found.locked_with.remove(name)),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Checks a name that was typed.
/// Why:
/// All three commands take one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readName = (typed: string) => SecretName.fromText(typed);
/// ```
fn read_name(typed: &str) -> Result<SecretName, String> {
    return match SecretName::from_text(typed) {
        Ok(name) => Ok(name),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Refuses a value that was typed behind the name,
/// or behind an equals sign in it.
/// The message does not repeat it.
/// Why:
/// A shell keeps every line in its history,
/// where any program can read the value.
/// It also stands in the list of running programs for a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseAValueOnTheLine(name: string, more: string[]): void
/// ```
pub fn refuse_a_value_on_the_line(
    name: &str,
    more: &[OsString],
) -> Result<(), String> {
    if more.is_empty() && !name.contains('=') {
        return Ok(());
    }
    let only_the_name: &str = name.split('=').next().unwrap_or_default();
    return Err(format!(
        "nothing was set, because a value does not belong on this line: your shell keeps the line in its history, where any program can read it. If that was a real key, take the line out of the history and better make a new key. Then type only: secret set {only_the_name}"
    ));
}

/// What:
/// Asks for a new value and hands it to the administrator,
/// who then runs `set`.
/// `chosen` is the name of a master key that was typed.
/// Why:
/// The confirmation comes last and is for something that was already said.
/// A mistyped name or an empty value shows before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askAndHandOver(typed: string, chosen?: string): Promise<number>
/// ```
pub fn ask_and_hand_over(
    typed: &str,
    chosen: Option<String>,
) -> Result<i32, String> {
    let name: SecretName = read_name(typed)?;
    let present: Option<MasterKeyName> = look()?.found.locked_with.remove(&name);
    let keys: FolderOfMasterKeys = master_keys_of_the_person()?;
    let is_new: bool = present.is_none();
    let has_none: bool = is_lost(&keys, present.as_ref())?;
    let needed: Option<MasterKeyName> = match chosen {
        Some(text) => Some(MasterKeyName::from_text(&text)?),
        None if has_none => Some(choose_a_master_key(&name, &keys)?),
        None => None,
    };
    if let (Some(wanted), Some(same)) = (&needed, present)
        && !has_none
        && same != *wanted
    {
        return Err(SecretProblem::KeptWithAnother {
            name,
            master: same,
        }
        .to_string());
    }
    let mut arguments: Vec<OsString> = vec![OsString::from("set")];
    if let Some(master) = &needed {
        arguments.extend(["--master-key", master.as_text()].map(OsString::from));
    }
    arguments.push(OsString::from(name.as_text()));
    let administrator: ThroughSudo = ThroughSudo::prepare(Path::new(COMMAND), &arguments)?;
    let value: Zeroizing<Vec<u8>> = new_value(&name)?;
    let allows: String = if is_new {
        format!("a new secret {name} gets the value you just entered")
    } else {
        format!("{name} gets the value you just entered, in place of its old one")
    };
    return administrator.wait_with_input(&allows, &value);
}

/// What:
/// Whether a secret needs another master key,
/// because it has none or a lost one.
/// Why:
/// Only then there is something to choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLost(keys: FolderOfMasterKeys, present?: MasterKeyName): boolean
/// ```
fn is_lost(
    keys: &FolderOfMasterKeys,
    present: Option<&MasterKeyName>,
) -> Result<bool, String> {
    let Some(master) = present else {
        return Ok(true);
    };
    return Ok(matches!(keys.kind_of(master)?, None | Some(Kind::Lost)));
}

/// What:
/// What a choice means for the person from now on.
/// Why:
/// A BIOS update only matters when the security chip is a part of the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatThatMeans(master: MasterKeyName, kind: Kind): string
/// ```
fn what_that_means(
    master: &MasterKeyName,
    kind: Kind,
) -> Result<String, String> {
    if kind == Kind::WithACopy {
        let command: String = if *master == MasterKeyName::with_a_copy() {
            String::from("secret key")
        } else {
            format!("secret key {master}")
        };
        return Ok(format!(
            "Then you need a copy of its master key, which you keep elsewhere. To see it, type: {command}"
        ));
    }
    let how_locked = folder_of(&whose_secrets()?).join(folder_files::HOW_LOCKED);
    if Locked::read(&how_locked).is_some_and(Locked::uses_the_chip) {
        return Ok(String::from(
            "Then it opens only on this computer. Before a BIOS update, type: secret before-bios-update",
        ));
    }
    return Ok(String::from("Then it opens only on this computer."));
}

/// What:
/// Asks which master key a new secret gets.
/// Why:
/// The question is about the life of the person and not about keys,
/// so nobody has to know the difference in advance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function chooseAMasterKey(name: SecretName, keys: FolderOfMasterKeys): Promise<MasterKeyName>
/// ```
fn choose_a_master_key(
    name: &SecretName,
    keys: &FolderOfMasterKeys,
) -> Result<MasterKeyName, String> {
    if !io::stdin().is_terminal() {
        return Err(format!(
            "{name} is new, so say how to keep it. If you could simply get a new one, type: secret set --master-key {THIS_COMPUTER} {name}. If not, type: secret set --master-key {WITH_A_COPY} {name}"
        ));
    }
    let can_be_got_again: bool = yes(&format!(
        "If this computer were gone, could you simply get a new {name}?"
    ))?;
    let kind: Kind = if can_be_got_again {
        Kind::OnlyHere
    } else {
        Kind::WithACopy
    };
    let mut names: Vec<MasterKeyName> = keys.of_kind(kind)?;
    if names.is_empty() {
        return Err(String::from(
            "the master key for that is missing; to have it made, type: secret install",
        ));
    }
    let mut number: usize = 1;
    if names.len() > number {
        for (place, own) in names.iter().enumerate() {
            say(&format!("  {}  {own}", place + 1));
        }
        number = number_up_to("Which master key?", names.len(), number)?;
    }
    let master: MasterKeyName = names.swap_remove(number - 1);
    say(&what_that_means(&master, kind)?);
    return Ok(master);
}

/// What:
/// Makes sure that there is a secret with this name,
/// before the administrator is needed.
/// Why:
/// Nobody should confirm something that then fails because of a typing mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mustBeThere(typed: string): void
/// ```
pub fn must_be_there(typed: &str) -> Result<(), String> {
    let name: SecretName = read_name(typed)?;
    if look()?.found.names.contains(&name) {
        return Ok(());
    }
    return Err(format!(
        "there is no secret {name}; to see their names, type: secret list"
    ));
}

/// What:
/// Sets a secret to a new value.
/// The old value is neither shown nor opened.
/// Why:
/// The answer says whether there was one of this name.
/// A mistyped name shows by that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function set(typed: string, chosen?: string): Promise<number>
/// ```
pub fn set(
    typed: &str,
    chosen: Option<String>,
) -> Result<i32, String> {
    let name: SecretName = read_name(typed)?;
    let (person, folder) = open_their_folder()?;
    let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.at(folder_files::SECRETS));
    let present: Option<MasterKeyName> = master_key_of(&secrets, &name)?;
    let is_lost: bool = is_lost(&master_keys_of_the_person()?, present.as_ref())?;
    let master: MasterKeyName = match (chosen, present) {
        (Some(text), _) => MasterKeyName::from_text(&text)?,
        (None, Some(same)) if !is_lost => same,
        (None, _) => choose_a_master_key(&name, &master_keys_of_the_person()?)?,
    };
    let key: KeyForWriting = open_one(&folder, &master)?.for_writing_as(master);
    let value: Zeroizing<Vec<u8>> = new_value(&name)?;
    let result: Result<SetResult, SecretProblem> = if is_lost {
        secrets.set_in_place_of_a_lost_one(&name, &value, &key)
    } else {
        secrets.set(&name, &value, &key)
    };
    match result {
        Ok(SetResult::Added) => say(&format!("{name} was added.")),
        Ok(SetResult::Changed) => say(&format!(
            "{name} was changed. The old value was not opened."
        )),
        Err(problem) => return Err(problem.to_string()),
    }
    if no_rule_names_it(&folder, &person, &name) {
        say("No rule names it yet, so no program gets it. To write one, type: secret rules");
    }
    return Ok(0);
}

/// What:
/// Whether the rules are right and say nothing about a secret.
/// Why:
/// Then the next step is still missing.
/// Rules with a mistake are told about elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noRuleNamesIt(folder: TheFolder, person: Person, name: SecretName): boolean
/// ```
fn no_rule_names_it(
    folder: &TheFolder,
    person: &Person,
    name: &SecretName,
) -> bool {
    let Ok(text) = fs::read_to_string(folder.at(folder_files::RULES)) else {
        return false;
    };
    return match Rules::read(&text, &person.home.to_string_lossy()) {
        Ok(rules) => rule_for(&rules, name).is_none() && !is_read_with_a_password(&rules, name),
        Err(_) => false,
    };
}

/// What:
/// Gets the new value from a person or from a file.
/// Why:
/// A person types it and nobody sees it.
/// A file is needed for values with several lines.
/// An empty value is almost always a mistake,
/// such as a copy that did not work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function newValue(name: SecretName): Promise<Uint8Array>
/// ```
fn new_value(name: &SecretName) -> Result<Zeroizing<Vec<u8>>, String> {
    let read: io::Result<Zeroizing<Vec<u8>>> = if io::stdin().is_terminal() {
        read_a_hidden_value(&format!("New value for {name}, which is not shown: "))
    } else {
        everything_from(io::stdin().lock())
    };
    return match read {
        Ok(value) if value.is_empty() => Err(format!(
            "the new value for {name} is empty, so nothing was changed"
        )),
        Ok(value) => Ok(value),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Reads a value that comes from a file or from another program.
/// Why:
/// The administrator gets a typed value in this way too.
/// Doing this twice changes nothing more than doing it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function everythingFrom(source: Readable): Promise<Uint8Array>
/// ```
fn everything_from(mut source: impl Read) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut value: Zeroizing<Vec<u8>> = Zeroizing::new(Vec::new());
    source.read_to_end(&mut value)?;
    remove_the_added_line_break(&mut value);
    return Ok(value);
}

/// What:
/// Removes the line break at the end of a value that has only one line.
/// Why:
/// `echo` and most editors add one,
/// and no site accepts a key with it.
/// A value with several lines keeps all of them,
/// because keys for SSH need the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removeTheAddedLineBreak = (value: string) => value.split('\\n').length === 2 ? value.replace(/\\r?\\n$/, '') : value;
/// ```
fn remove_the_added_line_break(value: &mut Vec<u8>) {
    let line_breaks: usize = value.iter().filter(|byte| return **byte == b'\n').count();
    if line_breaks != 1 || value.last() != Some(&b'\n') {
        return;
    }
    value.pop();
    if value.last() == Some(&b'\r') {
        value.pop();
    }
}

/// What:
/// Shows one secret.
/// Nothing is added to the value when it goes into a file.
/// Why:
/// This is the only command that shows a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function show(typed: string): number
/// ```
pub fn show(typed: &str) -> Result<i32, String> {
    let name: SecretName = read_name(typed)?;
    let (_, folder) = open_their_folder()?;
    let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.at(folder_files::SECRETS));
    let Some(master) = master_key_of(&secrets, &name)? else {
        return Err(SecretProblem::NotThere(name).to_string());
    };
    let value: Zeroizing<Vec<u8>> = match secrets.read(&name, &open_one(&folder, &master)?) {
        Ok(value) => value,
        Err(problem) => return Err(problem.to_string()),
    };
    let mut out: io::StdoutLock<'_> = io::stdout().lock();
    let needs_a_line_break: bool = out.is_terminal() && value.last() != Some(&b'\n');
    let ending: &[u8] = if needs_a_line_break { b"\n" } else { b"" };
    if let Err(problem) = out
        .write_all(&value)
        .and_then(|()| return out.write_all(ending))
    {
        return Err(format!("{name} could not be written: {problem}"));
    }
    return Ok(0);
}

/// What:
/// Removes one secret.
/// Why:
/// Its rule stays,
/// and `secret doctor` says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remove(typed: string): number
/// ```
pub fn remove(typed: &str) -> Result<i32, String> {
    let name: SecretName = read_name(typed)?;
    let (_, folder) = open_their_folder()?;
    let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.at(folder_files::SECRETS));
    return match secrets.remove(&name) {
        Ok(()) => {
            say(&format!("{name} was removed."));
            Ok(0)
        }
        Err(problem) => Err(problem.to_string()),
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
/// // changing_a_secret.unit.test.ts
/// ```
#[cfg(test)]
#[path = "changing_a_secret_tests.rs"]
mod tests;
