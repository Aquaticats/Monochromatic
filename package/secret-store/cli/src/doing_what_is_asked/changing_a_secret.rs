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
    becoming_the_administrator::ThroughSudo,
    checking_the_store::is_read_with_a_password,
    looking_at_the_store::{
        look,
        rule_for,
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
    names_of_secrets::SecretName,
    one_file_for_each_secret::{
        FolderOfSecrets,
        SetResult,
    },
    the_key::TheKey,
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
    the_folder_of_a_person::{
        ADMINISTRATOR,
        TheFolder,
    },
    where_everything_is::{
        COMMAND,
        folder_files,
        folder_of,
        state_files,
        state_of,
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
    let record = state_of(person.number).join(state_files::NUMBER_OF_THE_FOLDER);
    let recorded: u64 = match fs::read_to_string(&record) {
        Ok(text) => match text.trim().parse::<u64>() {
            Ok(number) => number,
            Err(problem) => return Err(format!("{} is damaged: {problem}", record.display())),
        },
        Err(_) => {
            return Err(format!(
                "it is not installed for {} yet; type: sudo secret install",
                person.name
            ));
        }
    };
    return match TheFolder::open(&folder_of(&person), ADMINISTRATOR, Some(recorded)) {
        Ok(folder) => Ok((person, folder)),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Reads the key from the folder.
/// Why:
/// Its text is gone from memory when this returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readTheKey = (folder: TheFolder) => TheKey.fromText(readFileSync(folder.at("key")));
/// ```
fn read_the_key(folder: &TheFolder) -> Result<TheKey, String> {
    let text: Zeroizing<String> = match fs::read_to_string(folder.at(folder_files::KEY)) {
        Ok(text) => Zeroizing::new(text),
        Err(problem) => return Err(format!("the key cannot be read: {problem}")),
    };
    return match TheKey::from_text(&text) {
        Ok(key) => Ok(key),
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
/// `arguments` is what was typed after the command.
/// Why:
/// The confirmation comes last and is for something that was already said.
/// A mistyped name or an empty value shows before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askAndHandOver(typed: string, args: string[]): Promise<number>
/// ```
pub fn ask_and_hand_over(
    typed: &str,
    arguments: &[OsString],
) -> Result<i32, String> {
    let name: SecretName = read_name(typed)?;
    let administrator: ThroughSudo = ThroughSudo::prepare(Path::new(COMMAND), arguments)?;
    let is_there: bool = look()?.found.names.contains(&name);
    let value: Zeroizing<Vec<u8>> = new_value(&name)?;
    let allows: String = if is_there {
        format!("{name} gets the value you just entered, in place of its old one")
    } else {
        format!("a new secret {name} gets the value you just entered")
    };
    return administrator.wait_with_input(&allows, &value);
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
/// async function set(typed: string): Promise<number>
/// ```
pub fn set(typed: &str) -> Result<i32, String> {
    let name: SecretName = read_name(typed)?;
    let (person, folder) = open_their_folder()?;
    let key: TheKey = read_the_key(&folder)?;
    let value: Zeroizing<Vec<u8>> = new_value(&name)?;
    let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.at(folder_files::SECRETS));
    match secrets.set(&name, &value, &key.for_writing()) {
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
    let value: Zeroizing<Vec<u8>> = match secrets.read(&name, &read_the_key(&folder)?) {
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
/// Shows the key that opens every secret.
/// Why:
/// A backup of the home folder cannot have it,
/// and without a copy elsewhere all secrets are lost with this computer.
/// With `sudo cat` nobody would say what it is,
/// and `sudo` would not ask again for a while.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showTheKey(): number
/// ```
pub fn show_the_key() -> Result<i32, String> {
    let (_, folder) = open_their_folder()?;
    let key: TheKey = read_the_key(&folder)?;
    // This goes beside the answer, so that only the key gets into a file.
    remark("Whoever has this key and your encrypted secrets can open all of them.");
    remark("Keep it where you would find it without this computer, such as in a password manager.");
    say(without_the_public_half(&key.to_text()));
    return Ok(0);
}

/// What:
/// The line of a key that opens secrets.
/// Why:
/// The public half stands above it as a comment and is very long.
/// It can be made from this line at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutThePublicHalf = (text: string) => text.split('\\n').find(line => !line.startsWith('#')) ?? '';
/// ```
fn without_the_public_half(text: &str) -> &str {
    for line in text.lines() {
        if !line.starts_with('#') {
            return line;
        }
    }
    return "";
}

/// What:
/// Removes one secret.
/// Why:
/// Its rule stays,
/// and `secret check` says so.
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
