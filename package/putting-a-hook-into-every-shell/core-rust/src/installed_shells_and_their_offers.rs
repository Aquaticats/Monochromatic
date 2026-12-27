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
/// Who may use a file.
/// Why:
/// A folder holds a program only when the program may be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `statSync(path).mode`.
/// ```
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
/// Whether a program is in one of the folders named by `folders`.
/// Why:
/// A shell that is not on this computer is not offered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programIsThere(name: string, folders: string | undefined): boolean
/// ```
fn program_is_there(
    name: &str,
    folders: Option<OsString>,
) -> bool {
    let Some(found) = folders else {
        return false;
    };
    for folder in std::env::split_paths(&found) {
        let candidate: PathBuf = folder.join(name);
        if is_a_program(&candidate) {
            return true;
        }
        if cfg!(windows) && is_a_program(&folder.join(format!("{name}.exe"))) {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether there is a file here that may be started.
/// Why:
/// A text with the same name is not a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAProgram = (path: string): boolean =>
///   statSync(path, { throwIfNoEntry: false })?.isFile() === true &&
///   (process.platform === 'win32' || (mode & 0o111) !== 0);
/// ```
fn is_a_program(path: &Path) -> bool {
    return match fs::metadata(path) {
        Ok(details) => {
            details.is_file() && (cfg!(windows) || details.permissions().mode() & 0o111 != 0)
        }
        Err(_) => false,
    };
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
/// Why:
/// A tick for a shell that nobody has would mean nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesOfInstalledShells(tool: Tool, home: string, variable: (name: string) => string | undefined): SettingsFile[]
/// ```
pub(crate) fn files_of_installed_shells(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Vec<SettingsFile> {
    let folders: Option<OsString> = variable("PATH");
    let mut files: Vec<SettingsFile> = Vec::new();
    for shell in &tool.shells {
        if program_is_there(shell.name(), folders.clone()) {
            files.push(SettingsFile::of(*shell, home, variable));
        }
    }
    return files;
}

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
    let names: Vec<&str> = tool
        .shells
        .iter()
        .map(|shell| return shell.name())
        .collect();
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
        Some(folder) => fs::create_dir_all(folder)
            .and_then(|()| return fs::write(record, names.join("\n") + "\n")),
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
