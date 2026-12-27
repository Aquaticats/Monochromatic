//! What:
//! The list of shells,
//! the modes without a question,
//! and the offer when no shell has a tool's hook.
//! Why:
//! Nobody should have to find the right start file and copy a line into it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function offerToEveryShell(tool: Tool, home: string): Promise<number>;
//! function everyShell(tool: Tool, home: string): number;
//! function noShell(tool: Tool, home: string): number;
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
/// The record of offers and the start files are read and written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, readFileSync, rmSync } from 'node:fs';
/// ```
use std::fs;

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
/// Its name,
/// comment and shells shape every message and change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Tool } from './a_tool_with_a_hook.ts';
/// ```
use crate::a_tool_with_a_hook::Tool;

/// What:
/// The start files of shells.
/// Why:
/// A tick adds or removes one line in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile } from './settings_files_of_shells.ts';
/// ```
use crate::settings_files_of_shells::SettingsFile;

/// What:
/// The modes that write or remove the hook without a question.
/// Why:
/// They stand in a file of their own and are offered from here,
/// so a caller finds every mode under one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { everyShell, noShell, explainTheLine, takeTheLinesBack } from './modes_without_a_question.ts';
/// ```
pub use crate::modes_without_a_question::{
    every_shell,
    explain_the_line,
    no_shell,
    take_the_lines_back,
};

/// What:
/// The installed shells,
/// what was offered,
/// and the changes of a list.
/// Why:
/// Those steps are shared by the list and by the modes without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { change, filesOfInstalledShells, recordOfOffers, rememberTheOffer, sentenceRecord, shellWords } from './installed_shells_and_their_offers.ts';
/// ```
use crate::installed_shells_and_their_offers::{
    change,
    files_of_installed_shells,
    record_of_offers,
    remember_the_offer,
    sentence_record,
    shell_words,
};

/// What:
/// The interactive list.
/// Why:
/// A person ticks the shells there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Entry, choose } from './choosing_from_a_list.ts';
/// ```
use crate::choosing_from_a_list::{
    Entry,
    choose,
};

/// What:
/// Writing lines for the person and beside the answer.
/// Why:
/// A reader that has gone away must not end the program.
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
/// Whether a person sits at a terminal and can tick something.
/// Why:
/// An installation or an agent must not wait for anybody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const somebodyIsThere = () => process.stdin.isTTY && process.stderr.isTTY;
/// ```
pub fn somebody_is_there() -> bool {
    return io::stdin().is_terminal() && io::stderr().is_terminal();
}

/// What:
/// Lets the person tick the shells that get the tool's hook in every new terminal.
/// Every shell is ticked at the start,
/// except one that was in this list before and has no line now.
/// Why:
/// Most people want it everywhere.
/// What somebody turned down is not suggested again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerToEveryShell(tool: Tool, home: string, variable: (name: string) => string | undefined): number
/// ```
pub fn offer_to_every_shell(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<i32, String> {
    if !somebody_is_there() {
        return Err(format!(
            "this list needs a person at a terminal; without one, type: {} init --every-shell",
            tool.name
        ));
    }
    let record: PathBuf = record_of_offers(tool, home, variable);
    let offered: String = fs::read_to_string(&record).unwrap_or_default();
    let mut files: Vec<(SettingsFile, bool)> = Vec::new();
    let mut entries: Vec<Entry> = Vec::new();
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
                remark(&format!(
                    "{}: {} is left out: {problem}",
                    tool.name,
                    file.shown(home)
                ));
                continue;
            }
        };
        let was_offered: bool = offered.lines().any(|line| return line == file.shell.name());
        entries.push(Entry {
            name: file.shell.name().to_owned(),
            about: file.shown(home),
            ticked: has_it || !was_offered,
        });
        files.push((file, has_it));
    }
    if files.is_empty() {
        return Err(format!(
            "there is no {} here whose settings could be changed",
            shell_words(tool)
        ));
    }
    remark(&format!(
        "Every new terminal can load the hook of {}.",
        tool.name
    ));
    remark("Tick the shells that should have it:");
    let chosen: Vec<Entry> = match choose(entries) {
        Ok(Some(chosen)) => chosen,
        Ok(None) => {
            say("Your shells stay as they were.");
            return Ok(0);
        }
        Err(problem) => return Err(format!("the terminal cannot be read: {problem}")),
    };
    remember_the_offer(tool, &record, &offered, &files);
    return change(tool, &files, &chosen, home);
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
        let written: io::Result<()> =
            fs::create_dir_all(folder).and_then(|()| return fs::write(&told, "told\n"));
        if let Err(problem) = written {
            remark(&format!(
                "{}: {} cannot be written: {problem}",
                tool.name,
                told.display()
            ));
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
/// // offering_to_every_shell.unit.test.ts
/// ```
#[cfg(test)]
#[path = "offering_to_every_shell_tests.rs"]
mod tests;
