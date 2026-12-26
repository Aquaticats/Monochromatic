//! What:
//! `secret rules`.
//! Why:
//! The person edits a copy with their own editor and in their own session.
//! Only saving needs the administrator,
//! who checks the copy again and shows what is different.
//! A program that changed the copy behind the back of the person shows by that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function changeTheRules(): Promise<number>; async function saveTheRules(copy: string): Promise<number>;
//! ```

/// What:
/// Files.
/// Why:
/// The copy is an ordinary file of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
    OpenOptions,
};

/// What:
/// Text of the system.
/// Why:
/// The name of the editor comes in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Questions are asked on the terminal itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline/promises';
/// ```
use std::io::{
    self,
    BufRead,
    BufReader,
    Read,
    Write,
};

/// What:
/// Parts of the standard library that exist only on Unix-like systems.
/// Why:
/// The administrator looks at who owns the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stat } from 'node:fs/promises';
/// ```
use std::os::unix::fs::{
    MetadataExt,
    OpenOptionsExt,
};

/// What:
/// The types for paths.
/// Why:
/// The copy is handed over by its path.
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
/// Another program.
/// Why:
/// It is the editor and then `sudo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitStatus,
};

/// What:
/// Ways to open something.
/// Why:
/// A link or a pipe in the place of the copy must not be followed or waited for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:fs';
/// ```
use rustix::fs::OFlags;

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
/// Who the administrator is and how to become it,
/// opening the folder and a place for the copy.
/// Why:
/// Editing needs the last and saving the first two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isTheAdministrator } from './becoming_the_administrator.ts';
/// ```
use crate::doing_what_is_asked::{
    a_place_for_a_moment::a_place_for_a_moment,
    becoming_the_administrator::{
        ThroughSudo,
        is_the_administrator,
    },
    changing_a_secret::open_their_folder,
    looking_at_the_store::whose_secrets,
};

/// What:
/// Replacing a file at once.
/// Why:
/// The service must never see half of the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeInOneStep } from '../keeping_secrets_in_files/writing_a_file_in_one_step.ts';
/// ```
use crate::keeping_secrets_in_files::writing_a_file_in_one_step::{
    Access,
    write_in_one_step,
};

/// What:
/// The secrets that are there.
/// Why:
/// A rule can name one that is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfSecrets } from '../keeping_secrets_in_files/one_file_for_each_secret.ts';
/// ```
use crate::keeping_secrets_in_files::one_file_for_each_secret::FolderOfSecrets;

/// What:
/// A person and their folder.
/// Why:
/// Everything here is about the secrets of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from '../places_on_this_computer/a_person.ts';
/// import { TheFolder } from '../places_on_this_computer/the_folder_of_a_person.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    the_folder_of_a_person::TheFolder,
};

/// What:
/// Where everything is.
/// Why:
/// The rules are in the folder of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND, folderOf } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::{
    COMMAND,
    folder_files,
    folder_of,
};

/// What:
/// Checking rules.
/// Why:
/// Rules with a mistake are not saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rules } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::Rules;

/// What:
/// The variables that name the editor of a person,
/// the more fitting one first.
/// Why:
/// It is an old agreement among programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EDITOR = ['VISUAL', 'EDITOR'];
/// ```
const EDITOR: [&str; 2] = ["VISUAL", "EDITOR"];

/// What:
/// The editors to try when none is named.
/// Why:
/// One of them is on almost every Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USUAL_EDITORS = ['nano', 'vim', 'vi'];
/// ```
const USUAL_EDITORS: &str = "nano vim vi";

/// What:
/// Lets the person edit a copy until it has no mistakes,
/// and then has it saved.
/// Why:
/// If saving fails,
/// the copy stays,
/// so the work is not lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function changeTheRules(): Promise<number>
/// ```
pub fn change_the_rules() -> Result<i32, String> {
    if is_the_administrator() {
        return Err(String::from(
            "the editor runs as yourself, so type it without sudo: secret rules",
        ));
    }
    let person: Person = whose_secrets()?;
    let path: PathBuf = folder_of(&person).join(folder_files::RULES);
    let before: String = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(problem) => {
            return Err(format!(
                "{} cannot be read ({problem}); if it is not installed yet, type: sudo secret install",
                path.display()
            ));
        }
    };
    let copy: PathBuf =
        a_place_for_a_moment()?.join(format!("secret-rules-{}.jsonc", std::process::id()));
    make_the_copy(&copy, &before)?;
    loop {
        open_the_editor(&copy)?;
        let after: String = read_the_copy(&copy, person.number)?;
        if after == before {
            remove_the_copy(&copy);
            say("Nothing was changed.");
            return Ok(0);
        }
        let Err(mistakes) = Rules::read(&after, &person.home.to_string_lossy()) else {
            break;
        };
        for mistake in mistakes {
            remark(&mistake.to_string());
        }
        if !yes("These rules have a mistake and cannot be saved. Edit them again?")? {
            remove_the_copy(&copy);
            return Err(String::from("nothing was changed"));
        }
    }
    let arguments: [OsString; 3] = [
        OsString::from("rules"),
        OsString::from("--save"),
        copy.clone().into_os_string(),
    ];
    let saved: Result<i32, String> = ThroughSudo::prepare(Path::new(COMMAND), &arguments)?
        .wait("your changes are shown to you once more, and saved only if you then answer y");
    return match saved {
        Ok(0) => {
            remove_the_copy(&copy);
            Ok(0)
        }
        Ok(_) => Err(format!(
            "the rules were not saved; your changes are still in {}",
            copy.display()
        )),
        Err(problem) => Err(format!(
            "{problem}; your changes are still in {}",
            copy.display()
        )),
    };
}

/// What:
/// Writes the copy.
/// Nobody else can read it,
/// and it fails when there is a file already.
/// Why:
/// Somebody else could have put one there to change it later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(copy, text, { flag: 'wx', mode: 0o600 });
/// ```
fn make_the_copy(
    copy: &Path,
    text: &str,
) -> Result<(), String> {
    let made: io::Result<File> = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(copy);
    let written: io::Result<()> = match made {
        Ok(mut file) => file.write_all(text.as_bytes()),
        Err(problem) => Err(problem),
    };
    return match written {
        Ok(()) => Ok(()),
        Err(problem) => Err(format!("{} cannot be written: {problem}", copy.display())),
    };
}

/// What:
/// Removes the copy.
/// Why:
/// It holds no secret,
/// so a failure is only worth a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(copy);
/// ```
fn remove_the_copy(copy: &Path) {
    if let Err(problem) = fs::remove_file(copy) {
        remark(&format!(
            "secret: {} is left over: {problem}",
            copy.display()
        ));
    }
}

/// What:
/// Opens the editor and waits until it is closed.
/// A shell starts it,
/// because the variable can hold options as well,
/// as in `code --wait`.
/// Why:
/// The path is handed over apart from the command,
/// so no sign in it can mean anything to the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync('sh', ['-c', `${editor} "$1"`, 'sh', copy], { stdio: 'inherit' });
/// ```
fn open_the_editor(copy: &Path) -> Result<(), String> {
    let mut chosen: Option<OsString> = None;
    for name in EDITOR {
        if chosen.is_none() {
            chosen = std::env::var_os(name).filter(|value| return !value.is_empty());
        }
    }
    let mut script: OsString = match chosen {
        Some(editor) => editor,
        None => OsString::from(format!(
            "$(for one in {USUAL_EDITORS}; do command -v $one && break; done)"
        )),
    };
    script.push(" \"$1\"");
    let ended: io::Result<ExitStatus> = Command::new("sh")
        .arg("-c")
        .arg(&script)
        .arg("sh")
        .arg(copy)
        .status();
    return match ended {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!(
            "the editor ended with a problem ({status}); your changes are still in {}",
            copy.display()
        )),
        Err(problem) => Err(format!("the editor cannot be started: {problem}")),
    };
}

/// What:
/// Reads the copy,
/// if it is an ordinary file of the person.
/// Why:
/// The administrator could read every file.
/// With a link in its place,
/// a program of the person could get to see one that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheCopy(copy: string, person: number): string
/// ```
fn read_the_copy(
    copy: &Path,
    person: u32,
) -> Result<String, String> {
    let flags: OFlags = OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let opened: io::Result<File> = OpenOptions::new()
        .read(true)
        .custom_flags(flags.bits().cast_signed())
        .open(copy);
    let mut file: File = match opened {
        Ok(file) => file,
        Err(problem) => return Err(format!("{} cannot be read: {problem}", copy.display())),
    };
    let is_theirs: bool = match file.metadata() {
        Ok(details) => details.is_file() && details.uid() == person,
        Err(problem) => return Err(format!("{} cannot be read: {problem}", copy.display())),
    };
    if !is_theirs {
        return Err(format!("{} is not your own file", copy.display()));
    }
    let mut text: String = String::new();
    return match file.read_to_string(&mut text) {
        Ok(_) => Ok(text),
        Err(problem) => Err(format!("{} cannot be read: {problem}", copy.display())),
    };
}

/// What:
/// Saves a copy as the new rules.
/// The administrator does this.
/// Why:
/// The text is read once and that text is checked,
/// shown and saved.
/// Changing the copy in the meantime has no effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function saveTheRules(copy: string): Promise<number>
/// ```
pub fn save_the_rules(copy: &Path) -> Result<i32, String> {
    let (person, folder) = open_their_folder()?;
    let path: PathBuf = folder.at(folder_files::RULES);
    let before: String = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(problem) => return Err(format!("the rules cannot be read: {problem}")),
    };
    let after: String = read_the_copy(copy, person.number)?;
    if let Err(mistakes) = Rules::read(&after, &person.home.to_string_lossy()) {
        return Err(format!("the rules have a mistake: {}", mistakes[0]));
    }
    for line in what_is_different(&before, &after) {
        say(&line);
    }
    if !yes("Save these changes?")? {
        return Err(String::from("nothing was changed"));
    }
    let temporary: PathBuf = folder.at(&format!(".rules.{}.new", std::process::id()));
    let everyone_may_read: Access = Access {
        mode: 0o644,
        group: None,
    };
    return match write_in_one_step(&path, &temporary, after.as_bytes(), everyone_may_read) {
        Ok(()) => {
            say("Saved. The new rules count from now on.");
            for name in without_a_secret(&folder, &after, &person) {
                say(&format!(
                    "There is no secret {name} yet. To add it, type: secret set {name}"
                ));
            }
            Ok(0)
        }
        Err(problem) => Err(format!("the rules could not be saved: {problem}")),
    };
}

/// What:
/// The names in the rules that no secret has.
/// Why:
/// Many write the rule first,
/// and the next step is still missing then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutASecret(folder: TheFolder, rules: string, person: Person): string[]
/// ```
fn without_a_secret(
    folder: &TheFolder,
    rules: &str,
    person: &Person,
) -> Vec<String> {
    let mut missing: Vec<String> = Vec::new();
    let there = FolderOfSecrets::at(folder.at(folder_files::SECRETS)).what_is_there();
    if let (Ok(read), Ok(found)) = (Rules::read(rules, &person.home.to_string_lossy()), there) {
        for rule in &read.secrets {
            if !found.names.contains(&rule.name) {
                missing.push(rule.name.as_text().to_owned());
            }
        }
    }
    return missing;
}

/// What:
/// Whether a sign is shown as it is,
/// although Rust would put a backslash in front of it.
/// Why:
/// Rules are full of quotes,
/// and a person has to read what they are about to save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staysAsItIs = (sign: string) => ['"', "'", '\\', '\t'].includes(sign);
/// ```
fn stays_as_it_is(sign: char) -> bool {
    return matches!(sign, '"' | '\'' | '\\' | '\t');
}

/// What:
/// A line in which every sign that cannot be seen is spelled out.
/// Why:
/// A terminal acts on some of them,
/// and could be made to hide a line that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withNothingHidden = (line: string) => line.replace(/\p{C}/gu, spelledOut);
/// ```
fn with_nothing_hidden(line: &str) -> String {
    let mut shown: String = String::new();
    for piece in line.split_inclusive(stays_as_it_is) {
        let plain: &str = piece.trim_end_matches(stays_as_it_is);
        shown.extend(plain.escape_debug());
        shown.push_str(&piece[plain.len()..]);
    }
    return shown;
}

/// What:
/// The lines that are different.
/// Those that went away start with `-` and the new ones with `+`.
/// Why:
/// Everything that is the same at the start and at the end is left out.
/// If only the middle changed,
/// the person sees only that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatIsDifferent(before: string, after: string): string[]
/// ```
fn what_is_different(
    before: &str,
    after: &str,
) -> Vec<String> {
    let old: Vec<&str> = before.lines().collect();
    let new: Vec<&str> = after.lines().collect();
    let shorter: usize = old.len().min(new.len());
    let mut same_start: usize = 0;
    while same_start < shorter && old[same_start] == new[same_start] {
        same_start += 1;
    }
    let mut same_end: usize = 0;
    while same_end < shorter - same_start
        && old[old.len() - 1 - same_end] == new[new.len() - 1 - same_end]
    {
        same_end += 1;
    }
    let mut lines: Vec<String> = Vec::new();
    for line in &old[same_start..old.len() - same_end] {
        lines.push(format!("- {}", with_nothing_hidden(line)));
    }
    for line in &new[same_start..new.len() - same_end] {
        lines.push(format!("+ {}", with_nothing_hidden(line)));
    }
    return lines;
}

/// What:
/// Asks a question that is answered with yes or no.
/// Why:
/// It asks on the terminal itself.
/// An answer that a program put into the input beforehand does not count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function yes(question: string): Promise<boolean>
/// ```
fn yes(question: &str) -> Result<bool, String> {
    let mut terminal: File = match OpenOptions::new().read(true).write(true).open("/dev/tty") {
        Ok(terminal) => terminal,
        Err(problem) => return Err(format!("this needs a person at a terminal: {problem}")),
    };
    loop {
        let mut typed: String = String::new();
        let asked: io::Result<usize> = write!(terminal, "{question} (y or n) ")
            .and_then(|()| return BufReader::new(&terminal).read_line(&mut typed));
        match asked {
            Ok(0) => return Ok(false),
            Ok(_) => {}
            Err(problem) => return Err(format!("the terminal cannot be read: {problem}")),
        }
        match typed.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => {}
        }
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // changing_the_rules.unit.test.ts
/// ```
#[cfg(test)]
#[path = "changing_the_rules_tests.rs"]
mod tests;
