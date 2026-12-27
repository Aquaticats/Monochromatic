//! What:
//! `secret init` without the name of a shell,
//! which the installation starts as well.
//! Why:
//! Nobody should have to find the right file and copy a line into it.
//! This runs as the person and not as the administrator,
//! because the files are theirs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function offerToEveryShell(): Promise<number>; function takeTheLinesBack(): void;
//! ```

/// What:
/// Text of the system.
/// Why:
/// The names of shells are looked for in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A list to tick needs a person at a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdin.isTTY`.
/// ```
use std::io::{
    self,
    IsTerminal,
};

/// What:
/// The types for paths.
/// Why:
/// The home folder is one.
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
/// The number of the person this program runs for.
/// Why:
/// It leads to their home folder and their shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.getuid()`.
/// ```
use rustix::process::getuid;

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
/// The list,
/// the shells and their settings files.
/// Why:
/// They are put together here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { choose, SettingsFile, Shell } from './index.ts';
/// ```
use crate::doing_what_is_asked::{
    choosing_from_a_list::{
        Entry,
        choose,
    },
    settings_files_of_shells::SettingsFile,
    settling_into_a_terminal::Shell,
};

/// What:
/// A person.
/// Why:
/// Their home folder and their usual shell are needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from '../places_on_this_computer/a_person.ts';
/// ```
use crate::places_on_this_computer::a_person::Person;

/// What:
/// Looking for a program.
/// Why:
/// Only shells that are there are offered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findProgram } from '../starting_programs/finding_a_program.ts';
/// ```
use crate::starting_programs::finding_a_program::find_program;

/// What:
/// Whether a person sits at a terminal and can tick something.
/// Why:
/// An installation from a script must not wait for anybody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const somebodyIsThere = () => process.stdin.isTTY && process.stderr.isTTY;
/// ```
pub fn somebody_is_there() -> bool {
    return io::stdin().is_terminal() && io::stderr().is_terminal();
}

/// What:
/// Lets the person tick the shells that have stand-ins in every new terminal.
/// Every shell is ticked at the start,
/// except one that was in this list before and has no line now.
/// Why:
/// Most people want it everywhere.
/// What somebody turned down is not suggested again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function offerToEveryShell(): Promise<number>
/// ```
pub fn offer_to_every_shell() -> Result<i32, String> {
    if !somebody_is_there() {
        return Err(String::from(
            "this list needs a person at a terminal; for one shell the line is shown by: secret init fish",
        ));
    }
    let person: Person = Person::with_number(getuid().as_raw())?;
    let home: PathBuf = person.home.clone();
    let record: PathBuf = record_of_offers(&home);
    let offered: String = std::fs::read_to_string(&record).unwrap_or_default();
    let mut files: Vec<(SettingsFile, bool)> = Vec::new();
    let mut entries: Vec<Entry> = Vec::new();
    for file in files_of_installed_shells(&home) {
        let has_it: bool = match file.has_the_line() {
            Ok(answer) => answer,
            Err(problem) => {
                remark(&format!(
                    "secret: {} is left out: {problem}",
                    file.shown(&home)
                ));
                continue;
            }
        };
        let was_offered: bool = offered.lines().any(|line| return line == file.shell.name());
        entries.push(Entry {
            name: file.shell.name().to_owned(),
            about: file.shown(&home),
            ticked: has_it || !was_offered,
        });
        files.push((file, has_it));
    }
    if files.is_empty() {
        return Err(String::from(
            "there is no fish, bash or zsh here whose settings could be changed; any other shell can use: secret shell",
        ));
    }
    remark("Every new terminal can have stand-ins, so that you type programs as usual.");
    remark("In a terminal that has one, programs reach websites through the service of secret.");
    remark("Tick the shells that should do this:");
    let chosen: Vec<Entry> = match choose(entries) {
        Ok(Some(chosen)) => chosen,
        Ok(None) => {
            say("Your shells stay as they were.");
            return Ok(0);
        }
        Err(problem) => return Err(format!("the terminal cannot be read: {problem}")),
    };
    remember_the_offer(&record, &offered, &files);
    return change(&files, &chosen, &home);
}

/// What:
/// The file with the names of the shells that were in the list before.
/// Why:
/// It is where programs of a person keep such things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordOfOffers = (home: string) => join(process.env.XDG_STATE_HOME ?? join(home, '.local/state'), 'secret/shells-that-were-offered');
/// ```
fn record_of_offers(home: &Path) -> PathBuf {
    let folder: PathBuf = match variable("XDG_STATE_HOME") {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder),
        _ => home.join(".local").join("state"),
    };
    return folder.join("secret").join("shells-that-were-offered");
}

/// What:
/// Adds the names of these shells to that file.
/// Why:
/// Ctrl and C does not get here,
/// because somebody who breaks off has decided nothing.
/// Without the file the list only suggests more than it should.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberTheOffer(record: string, before: string, files: [SettingsFile, boolean][]): void
/// ```
fn remember_the_offer(
    record: &Path,
    before: &str,
    files: &[(SettingsFile, bool)],
) {
    let mut names: Vec<&str> = before.lines().collect();
    for (file, _) in files {
        if !names.contains(&file.shell.name()) {
            names.push(file.shell.name());
        }
    }
    let written: io::Result<()> = match record.parent() {
        Some(folder) => std::fs::create_dir_all(folder)
            .and_then(|()| return std::fs::write(record, names.join("\n") + "\n")),
        None => Ok(()),
    };
    if let Err(problem) = written {
        remark(&format!(
            "secret: {} cannot be written, so this list suggests every shell again: {problem}",
            record.display()
        ));
    }
}

/// What:
/// Changes the files whose tick is another one than before.
/// Why:
/// One that cannot be changed does not hold up the others,
/// and its line is shown so that the person can add it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function change(files: [SettingsFile, boolean][], chosen: Entry[], home: string): number
/// ```
fn change(
    files: &[(SettingsFile, bool)],
    chosen: &[Entry],
    home: &Path,
) -> Result<i32, String> {
    let mut changed: usize = 0;
    let mut failed: usize = 0;
    for ((file, has_it), entry) in files.iter().zip(chosen) {
        if entry.ticked == *has_it {
            continue;
        }
        let (result, done) = if entry.ticked {
            (file.add_the_line(), "new terminals have stand-ins")
        } else {
            (file.remove_the_line(), "new terminals are ordinary ones")
        };
        match result {
            Ok(()) => {
                changed += 1;
                say(&format!("{}: {done}.", file.shown(home)));
            }
            Err(problem) => {
                failed += 1;
                remark(&format!(
                    "secret: {} cannot be changed: {problem}; it is about this line: {}",
                    file.shown(home),
                    file.line()
                ));
            }
        }
    }
    if changed > 0 {
        say("Terminals that are open now stay as they are.");
    } else if failed == 0 {
        say("Your shells stay as they were.");
    }
    return Ok(i32::from(failed > 0));
}

/// What:
/// Says what the line for a shell is and where it belongs.
/// Why:
/// `secret init fish` prints a script for fish.
/// Whoever types it by hand wants something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function explainTheLine(shell: Shell): number
/// ```
pub fn explain_the_line(shell: Shell) -> Result<i32, String> {
    let person: Person = Person::with_number(getuid().as_raw())?;
    let file: SettingsFile = SettingsFile::of(shell, &person.home, variable);
    say(&format!(
        "This is for {}, which reads it from this line in {}:",
        shell.name(),
        file.shown(&person.home)
    ));
    say(&format!("  {}", file.line()));
    say("To have it put there, type: secret init");
    return Ok(0);
}

/// What:
/// Takes the lines out of all settings files.
/// Why:
/// Nothing of an uninstalled program should be left in them.
/// They would do no harm,
/// so a file that cannot be changed is only named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheLinesBack(): void
/// ```
pub fn take_the_lines_back() -> Result<(), String> {
    let person: Person = Person::with_number(getuid().as_raw())?;
    for shell in Shell::ALL {
        let file: SettingsFile = SettingsFile::of(shell, &person.home, variable);
        let removed: io::Result<bool> = match file.has_the_line() {
            Ok(true) => file.remove_the_line().map(|()| return true),
            other => other,
        };
        match removed {
            Ok(true) => say(&format!(
                "The line in {} is gone.",
                file.shown(&person.home)
            )),
            Ok(false) => {}
            Err(problem) => remark(&format!(
                "secret: a line that does nothing any more may be left in {}: {problem}",
                file.shown(&person.home)
            )),
        }
    }
    let record: PathBuf = record_of_offers(&person.home);
    if let Err(problem) = std::fs::remove_file(&record)
        && problem.kind() != io::ErrorKind::NotFound
    {
        remark(&format!(
            "secret: {} is left over: {problem}",
            record.display()
        ));
    }
    return Ok(());
}

/// What:
/// The settings files of the shells that are on this computer.
/// Why:
/// A tick for a shell that nobody has would mean nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesOfInstalledShells(home: string): SettingsFile[]
/// ```
fn files_of_installed_shells(home: &Path) -> Vec<SettingsFile> {
    let folders: OsString = std::env::var_os("PATH").unwrap_or_default();
    let mut files: Vec<SettingsFile> = Vec::new();
    for shell in Shell::ALL {
        if find_program(OsStr::new(shell.name()), &folders).is_ok() {
            files.push(SettingsFile::of(shell, home, variable));
        }
    }
    return files;
}

/// What:
/// The value of a variable of this program.
/// Why:
/// Tests give other values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variable = (name: string) => process.env[name];
/// ```
fn variable(name: &str) -> Option<OsString> {
    return std::env::var_os(name);
}
