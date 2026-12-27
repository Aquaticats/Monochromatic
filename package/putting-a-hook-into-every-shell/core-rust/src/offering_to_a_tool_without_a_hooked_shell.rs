//! What:
//! The shells that have no line of a tool,
//! and the one offer a person or an agent gets when none has it.
//! Why:
//! A tool whose hook is in no start file tells a person once and an agent with a sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function shellsWithoutTheLine(tool: Tool, home: string): SettingsFile[];
//! function offerWhenNoShellHasIt(tool: Tool, home: string): void;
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
/// A person at a terminal gets the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdin.isTTY`.
/// ```
use std::io;

/// What:
/// The types for paths.
/// Why:
/// The home folder and every start file are paths.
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
/// Its name and shells shape every message and change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Tool } from './a_tool_with_a_hook.ts';
/// ```
use crate::a_tool_with_a_hook::Tool;

/// What:
/// The start files of shells.
/// Why:
/// Each shell of this computer has one that may lack the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile } from './settings_files_of_shells.ts';
/// ```
use crate::settings_files_of_shells::SettingsFile;

/// What:
/// The installed shells and the record of offers.
/// Why:
/// A shell that is not on this computer is not listed,
/// and a shell that was offered before is not offered again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { filesOfInstalledShells, recordOfOffers, sentenceRecord } from './installed_shells_and_their_offers.ts';
/// ```
use crate::installed_shells_and_their_offers::{
    files_of_installed_shells,
    record_of_offers,
    sentence_record,
};

/// What:
/// The list and whether somebody sits at a terminal.
/// Why:
/// The offer opens the list for a person and says the words for an agent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { offerToEveryShell, somebodyIsThere } from './offering_to_every_shell.ts';
/// ```
use crate::offering_the_list_of_shells::{
    offer_to_every_shell,
    somebody_is_there,
};

/// What:
/// Writing lines for the person beside the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from './lines_for_a_person.ts';
/// ```
use crate::lines_for_a_person::remark;

/// What:
/// The shells of this computer whose start file has no current line of the tool.
/// Why:
/// A tool's `doctor` names every such shell and the command that adds the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellsWhoseFileHasNoLine(tool: Tool, home: string, variable: (name: string) => string | undefined): SettingsFile[]
/// ```
pub fn shells_whose_file_has_no_line(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<Vec<SettingsFile>, String> {
    let mut missing: Vec<SettingsFile> = Vec::new();
    // What:
    // The start files of the shells that are installed,
    // or the reason the system could not name one of them.
    // Why:
    // On Windows a shell's folder comes from the system and naming it can fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installed = filesOfInstalledShells(tool, home, variable);
    // ```
    let installed: Vec<SettingsFile> = match files_of_installed_shells(tool, home, variable) {
        Ok(found) => found,
        Err(problem) => {
            return Err(format!(
                "{}: the start file of a shell cannot be found: {problem}",
                tool.name
            ));
        }
    };
    for file in installed {
        let has_it: bool = match file.has_the_line(tool) {
            Ok(answer) => answer,
            Err(problem) => {
                return Err(format!("{} cannot be read: {problem}", file.shown(home)));
            }
        };
        if !has_it {
            missing.push(file);
        }
    }
    return Ok(missing);
}

/// What:
/// The one sentence for an agent or script that uses a tool without a hooked shell.
/// Why:
/// It is not asked a question and gets the command that needs none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sentenceWhenNoShellHasIt(tool: Tool): string
/// ```
pub fn sentence_when_no_shell_has_it(tool: &Tool) -> String {
    return format!(
        "{}: no shell has its hook yet; add it to every shell with: {} init --every-shell",
        tool.name, tool.name
    );
}

/// What:
/// Offers the list once when no shell has the tool's hook,
/// or tells a script or agent the command that does it everywhere.
/// Why:
/// A person who uses the tool learns about the hook,
/// and an agent is not asked a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWhenNoShellHasIt(tool: Tool, home: string, variable: (name: string) => string | undefined): void
/// ```
pub fn offer_when_no_shell_has_it(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) {
    for shell in &tool.shells {
        // What:
        // The start file of this shell,
        // or the reason the system could not name it.
        // Why:
        // On Windows naming the Documents folder can fail,
        // and the other shells are still asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = SettingsFile.of(shell, home, variable);
        // ```
        let file: SettingsFile = match SettingsFile::of(*shell, home, variable) {
            Ok(found) => found,
            Err(problem) => {
                remark(&format!(
                    "{}: the start file of {} cannot be found: {problem}",
                    tool.name,
                    shell.name()
                ));
                continue;
            }
        };
        if let Ok(true) = file.has_the_line(tool) {
            return;
        }
    }
    let record: PathBuf = record_of_offers(tool, home, variable);
    let offered: String = fs::read_to_string(&record).unwrap_or_default();
    if !offered.trim().is_empty() {
        return;
    }
    if somebody_is_there() {
        if let Err(problem) = offer_to_every_shell(tool, home, variable) {
            remark(&format!("{}: {problem}", tool.name));
        }
        return;
    }
    let told: PathBuf = sentence_record(tool, home, variable);
    if told.exists() {
        return;
    }
    remark(&sentence_when_no_shell_has_it(tool));
    if let Some(folder) = told.parent() {
        let written: io::Result<()> = match fs::create_dir_all(folder) {
            Ok(()) => fs::write(&told, "told\n"),
            Err(problem) => Err(problem),
        };
        if let Err(problem) = written {
            remark(&format!(
                "{}: {} cannot be written: {problem}",
                tool.name,
                told.display()
            ));
        }
    }
}
