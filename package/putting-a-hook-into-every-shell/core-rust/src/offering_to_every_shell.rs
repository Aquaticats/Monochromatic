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
/// Removing a line can fail and is told beside the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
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
use std::path::Path;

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
/// The shells.
/// Why:
/// The tool says which ones have a hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shell } from './the_shells.ts';
/// ```
use crate::the_shells::Shell;

/// What:
/// The installed shells,
/// what was offered,
/// and the changes of a list.
/// Why:
/// Those steps are shared by the modes without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { filesOfInstalledShells, recordOfOffers, sentenceRecord, shellWords } from './installed_shells_and_their_offers.ts';
/// ```
use crate::installed_shells_and_their_offers::{
    files_of_installed_shells,
    record_of_offers,
    sentence_record,
    shell_words,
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
/// Adds the line to every shell of this computer that has a hook for the tool,
/// without asking.
/// Why:
/// Agents,
/// scripts and installations put the hook there in every shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyShell(tool: Tool, home: string, variable: (name: string) => string | undefined): number
/// ```
pub fn every_shell(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<i32, String> {
    let files: Vec<SettingsFile> = files_of_installed_shells(tool, home, variable);
    if files.is_empty() {
        return Err(format!(
            "there is no {} here whose settings could be changed",
            shell_words(tool)
        ));
    }
    let mut changed: usize = 0;
    let mut failed: usize = 0;
    for file in files {
        let has_it: bool = match file.has_the_line(tool) {
            Ok(answer) => answer,
            Err(problem) => {
                failed += 1;
                remark(&format!(
                    "{}: {} cannot be changed: {problem}; it is about this line: {}",
                    tool.name,
                    file.shown(home),
                    file.line(tool)
                ));
                continue;
            }
        };
        if has_it {
            continue;
        }
        match file.add_the_line(tool) {
            Ok(()) => {
                changed += 1;
                say(&format!(
                    "{}: new terminals load its hook.",
                    file.shown(home)
                ));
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

/// What:
/// Takes the line out of every start file of the tool's shells.
/// Why:
/// `--no-shell` and removing the tool leave no line behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noShell(tool: Tool, home: string, variable: (name: string) => string | undefined): number
/// ```
pub fn no_shell(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<i32, String> {
    let mut failed: usize = 0;
    for shell in &tool.shells {
        let file: SettingsFile = SettingsFile::of(*shell, home, variable);
        let removed: io::Result<bool> = match file.has_any_line(tool) {
            Ok(true) => file.remove_the_line(tool).map(|()| return true),
            other => other,
        };
        match removed {
            Ok(true) => say(&format!("The line in {} is gone.", file.shown(home))),
            Ok(false) => {}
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
    return Ok(i32::from(failed > 0));
}

/// What:
/// Says what the line for a shell is and where it belongs.
/// Why:
/// `TOOL init fish` prints a script for fish.
/// Whoever types it by hand wants something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function explainTheLine(tool: Tool, shell: Shell, home: string, variable: (name: string) => string | undefined): number
/// ```
pub fn explain_the_line(
    tool: &Tool,
    shell: Shell,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> i32 {
    let file: SettingsFile = SettingsFile::of(shell, home, variable);
    say(&format!(
        "This is for {}, which reads it from this line in {}:",
        shell.name(),
        file.shown(home)
    ));
    say(&format!("  {}", file.line(tool)));
    say(&format!("To have it put there, type: {} init", tool.name));
    return 0;
}

/// What:
/// Takes the lines out of all start files and forgets what was offered.
/// Why:
/// Nothing of an uninstalled program should be left in them.
/// They would do no harm,
/// so a file that cannot be changed is only named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheLinesBack(tool: Tool, home: string, variable: (name: string) => string | undefined): void
/// ```
pub fn take_the_lines_back(
    tool: &Tool,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) {
    for shell in &tool.shells {
        let file: SettingsFile = SettingsFile::of(*shell, home, variable);
        let removed: io::Result<bool> = match file.has_any_line(tool) {
            Ok(true) => file.remove_the_line(tool).map(|()| return true),
            other => other,
        };
        match removed {
            Ok(true) => say(&format!("The line in {} is gone.", file.shown(home))),
            Ok(false) => {}
            Err(problem) => remark(&format!(
                "{}: a line that does nothing any more may be left in {}: {problem}",
                tool.name,
                file.shown(home)
            )),
        }
    }
    for record in [
        record_of_offers(tool, home, variable),
        sentence_record(tool, home, variable),
    ] {
        if let Err(problem) = fs::remove_file(&record)
            && problem.kind() != io::ErrorKind::NotFound
        {
            remark(&format!(
                "{}: {} is left over: {problem}",
                tool.name,
                record.display()
            ));
        }
    }
}

/// What:
/// The shells without the line,
/// the sentence for an agent,
/// and the one offer when none has it,
/// re-exported so every caller names this module.
/// Why:
/// They share the tool and the start files of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { offerWhenNoShellHasIt, sentenceWhenNoShellHasIt, shellsWhoseFileHasNoLine } from './offering_to_a_tool_without_a_hooked_shell.ts';
/// ```
pub use crate::offering_the_list_of_shells::{
    offer_to_every_shell,
    somebody_is_there,
};

/// What:
/// The shells without the line,
/// the sentence for an agent,
/// and the one offer when none has it,
/// re-exported so every caller names this module.
/// Why:
/// They share the tool and the start files of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { offerWhenNoShellHasIt, sentenceWhenNoShellHasIt, shellsWhoseFileHasNoLine } from './offering_to_a_tool_without_a_hooked_shell.ts';
/// ```
pub use crate::offering_to_a_tool_without_a_hooked_shell::{
    offer_when_no_shell_has_it,
    sentence_when_no_shell_has_it,
    shells_whose_file_has_no_line,
};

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
