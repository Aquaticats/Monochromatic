//! What:
//! The shells that are on this computer,
//! the record of what was offered before,
//! and the changes of one list.
//! Why:
//! Offering a list and changing the files are separate steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function filesOfInstalledShells(tool: Tool, home: string): SettingsFile[];
//! function recordOfOffers(tool: Tool, home: string): string;
//! function change(tool: Tool, files, chosen, home: string): number;
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// A variable names a folder or a list of folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// Files.
/// Why:
/// The record of offers is read and written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Writing the record can fail and is told beside the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;

/// What:
/// Who may use a file on Unix.
/// Why:
/// A folder holds a program only when the program may be started on Unix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `statSync(path).mode`.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
/// The types for paths.
/// Why:
/// The home folder and every record are paths.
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
/// The tool whose hooks are offered.
/// Why:
/// Its name names the record and its shells fill the lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Tool } from './a_tool_with_a_hook.ts';
/// ```
use crate::a_tool_with_a_hook::Tool;

/// What:
/// The interactive list entries.
/// Why:
/// A changed tick says which files to change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Entry } from './choosing_from_a_list.ts';
/// ```
use crate::choosing_from_a_list::Entry;

/// What:
/// Writing lines for the person and beside the answer.
/// Why:
/// Every changed or failed file gets its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark, say } from './lines_for_a_person.ts';
/// ```
use crate::lines_for_a_person::{
    remark,
    say,
};

/// What:
/// The start files of shells.
/// Why:
/// Each installed shell has one to offer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile } from './settings_files_of_shells.ts';
/// ```
use crate::settings_files_of_shells::SettingsFile;

/// What:
/// The two systems on which a program on `PATH` is looked for differently.
/// `Unix` covers Linux and macOS;
/// its sibling `Windows` looks for program endings such as `.exe`.
/// Why:
/// A test on Linux must be able to check the rule of Windows as a plain value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperatingSystem = 'unix' | 'windows';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OperatingSystem {
    /// What:
    /// Unix and macOS,
    /// where a program is a file that may be started.
    /// Why:
    /// This is the rule this machine's tests run under.
    Unix,
    /// What:
    /// Windows,
    /// where a program carries an ending such as `.exe` or `.cmd`.
    /// Why:
    /// The endings are named by `PATHEXT` on Windows.
    Windows,
}

/// What:
/// The system this binary was built for.
/// Why:
/// The rule is chosen once here,
/// while the tests can still name either system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const operatingSystemOfThisProcess = (): OperatingSystem => process.platform === 'win32' ? 'windows' : 'unix';
/// ```
pub(crate) fn operating_system_of_this_process() -> OperatingSystem {
    if cfg!(windows) {
        return OperatingSystem::Windows;
    }
    return OperatingSystem::Unix;
}

/// What:
/// The folders in a value of `PATH` as the named system writes them.
/// Why:
/// Unix separates folders with `:` and Windows with `;`,
/// and a test on Linux has to split a Windows value the Windows way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foldersOn = (system: OperatingSystem, value: string): string[] => value.split(system === 'windows' ? ';' : ':');
/// ```
fn folders_on(
    operating_system: OperatingSystem,
    value: &OsString,
) -> Vec<PathBuf> {
    if operating_system == operating_system_of_this_process() {
        return std::env::split_paths(value).collect();
    }
    let separator: char = match operating_system {
        OperatingSystem::Unix => ':',
        OperatingSystem::Windows => ';',
    };
    let text: String = value.to_string_lossy().into_owned();
    let mut folders: Vec<PathBuf> = Vec::new();
    for folder in text.split(separator) {
        if !folder.is_empty() {
            folders.push(PathBuf::from(folder));
        }
    }
    return folders;
}

/// What:
/// The endings Windows tries after a program name that has none.
/// `PATHEXT` of the person names them,
/// and `.exe` is tried as well as Windows itself does.
/// Why:
/// PowerShell is `pwsh.exe` on Windows,
/// and a computer can also hold programs with other endings such as `.cmd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programNamesOnWindows = (name: string, endings: string | undefined): string[]
/// ```
fn program_names_on_windows(
    name: &str,
    endings: Option<OsString>,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    if name.contains('.') {
        names.push(name.to_owned());
        return names;
    }
    let mut endings_text: String = String::from(".exe");
    if let Some(given) = endings
        && !given.is_empty()
    {
        endings_text = given.to_string_lossy().into_owned();
    }
    for ending in endings_text.split(';') {
        let trimmed: &str = ending.trim();
        if trimmed.is_empty() {
            continue;
        }
        names.push(format!("{name}{}", trimmed.to_ascii_lowercase()));
    }
    let with_exe: String = format!("{name}.exe");
    if !names.contains(&with_exe) {
        names.push(with_exe);
    }
    return names;
}

/// What:
/// Whether a program of this name is in one of the folders of `PATH`.
/// `folders` is the value of `PATH` and `endings` the value of `PATHEXT`.
/// Why:
/// A shell that is not on this computer is not offered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programIsThereOn(system: OperatingSystem, name: string, folders: string | undefined, endings: string | undefined): boolean
/// ```
fn program_is_there_on(
    operating_system: OperatingSystem,
    name: &str,
    folders: Option<OsString>,
    endings: Option<OsString>,
) -> bool {
    let Some(found) = folders else {
        return false;
    };
    let names: Vec<String> = match operating_system {
        OperatingSystem::Unix => vec![name.to_owned()],
        OperatingSystem::Windows => program_names_on_windows(name, endings),
    };
    for folder in folders_on(operating_system, &found) {
        for candidate in &names {
            if is_a_program_on(operating_system, &folder.join(candidate)) {
                return true;
            }
        }
    }
    return false;
}

/// What:
/// Whether there is a file here that the named system may start.
/// Why:
/// On Unix a text with the same name is not a program,
/// while Windows knows a program by its ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAProgramOn = (system: OperatingSystem, path: string): boolean =>
///   statSync(path, { throwIfNoEntry: false })?.isFile() === true &&
///   (system === 'windows' || (mode & 0o111) !== 0);
/// ```
fn is_a_program_on(
    operating_system: OperatingSystem,
    path: &Path,
) -> bool {
    let Ok(details) = fs::metadata(path) else {
        return false;
    };
    if !details.is_file() {
        return false;
    }
    return match operating_system {
        OperatingSystem::Windows => true,
        OperatingSystem::Unix => is_executable(&details),
    };
}

/// What:
/// Whether a file on Unix carries a mark that lets somebody start it.
/// Why:
/// Unix starts a text with that mark and refuses one without it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isExecutable = (details: Stats): boolean => (details.mode & 0o111) !== 0;
/// ```
#[cfg(unix)]
fn is_executable(details: &fs::Metadata) -> bool {
    return details.permissions().mode() & 0o111 != 0;
}

/// What:
/// The answer for a Windows build,
/// which has no mode bits to ask.
/// Why:
/// A Windows build compiles the Unix rule as a value for tests,
/// and every file there counts as startable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isExecutable = (_details: Stats): boolean => true;
/// ```
#[cfg(not(unix))]
fn is_executable(_details: &fs::Metadata) -> bool {
    return true;
}

/// What:
/// The file with the names of the shells that were in a list before.
/// Why:
/// A shell that somebody turned down is not suggested again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordOfOffers = (tool: Tool, home: string) =>
///   join(process.env.XDG_STATE_HOME ?? join(home, '.local/state'), tool.name, 'shells-that-were-offered');
/// ```
pub(crate) fn record_of_offers(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> PathBuf {
    let folder: PathBuf = match variable("XDG_STATE_HOME") {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder),
        _ => home.join(".local").join("state"),
    };
    return folder
        .join(tool.name.as_str())
        .join("shells-that-were-offered");
}

/// What:
/// The mark that an agent or script was already told about `--every-shell`.
/// Why:
/// The sentence is said once while no shell has the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentenceRecord = (tool: Tool, home: string) =>
///   join(process.env.XDG_STATE_HOME ?? join(home, '.local/state'), tool.name, 'told-about-every-shell');
/// ```
pub(crate) fn sentence_record(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> PathBuf {
    let folder: PathBuf = match variable("XDG_STATE_HOME") {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder),
        _ => home.join(".local").join("state"),
    };
    return folder
        .join(tool.name.as_str())
        .join("told-about-every-shell");
}

/// What:
/// The settings files of the shells that are on this computer,
/// among those the tool has a hook for.
/// A failure says that the system could not name the folder of one shell.
/// Why:
/// A tick for a shell that nobody has would mean nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesOfInstalledShells(tool: Tool, home: string, variable: (name: string) => string | undefined): SettingsFile[]
/// ```
pub fn files_of_installed_shells(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> io::Result<Vec<SettingsFile>> {
    let folders: Option<OsString> = variable("PATH");
    let endings: Option<OsString> = variable("PATHEXT");
    let operating_system: OperatingSystem = operating_system_of_this_process();
    let mut files: Vec<SettingsFile> = Vec::new();
    for shell in &tool.shells {
        if program_is_there_on(
            operating_system,
            shell.name(),
            folders.clone(),
            endings.clone(),
        ) {
            files.push(SettingsFile::of(*shell, home, variable)?);
        }
    }
    return Ok(files);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // installed_shells_and_their_offers.unit.test.ts
/// ```
#[cfg(test)]
#[path = "installed_shells_and_their_offers_tests.rs"]
mod tests;

/// What:
/// The names of the tool's shells as words in a sentence.
/// Why:
/// An error says which shells a computer could have had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellWords = (tool: Tool): string => tool.shells.map((s) => s.name()).join(', ');
/// ```
pub(crate) fn shell_words(tool: &Tool) -> String {
    let mut names: Vec<&str> = Vec::new();
    for shell in &tool.shells {
        names.push(shell.name());
    }
    return match names.split_last() {
        Some((last, rest)) if rest.is_empty() => (*last).to_owned(),
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
        None => String::from("shell"),
    };
}

/// What:
/// Adds the names of these shells to the record.
/// Why:
/// Ctrl and C does not get here,
/// because somebody who breaks off has decided nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberTheOffer(tool: Tool, record: string, before: string, files: [SettingsFile, boolean][]): void
/// ```
pub(crate) fn remember_the_offer(
    tool: &Tool,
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
        Some(folder) => match fs::create_dir_all(folder) {
            Ok(()) => fs::write(record, names.join("\n") + "\n"),
            Err(problem) => Err(problem),
        },
        None => Ok(()),
    };
    if let Err(problem) = written {
        remark(&format!(
            "{}: {} cannot be written, so this list suggests every shell again: {problem}",
            tool.name,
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
/// function change(tool: Tool, files: [SettingsFile, boolean][], chosen: Entry[], home: string): number
/// ```
pub(crate) fn change(
    tool: &Tool,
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
        let result: io::Result<()> = if entry.ticked {
            match file.add_the_line(tool) {
                Ok(_changed) => Ok(()),
                Err(problem) => Err(problem),
            }
        } else {
            file.remove_the_line(tool)
        };
        let done: &str = if entry.ticked {
            "new terminals load its hook"
        } else {
            "new terminals no longer load its hook"
        };
        match result {
            Ok(()) => {
                changed += 1;
                say(&format!("{}: {done}.", file.shown(home)));
            }
            Err(problem) => {
                failed += 1;
                remark(&format!(
                    "{}: {} cannot be changed: {problem}; it is about this line: {}",
                    tool.name,
                    file.shown(home),
                    file.line(tool)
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
