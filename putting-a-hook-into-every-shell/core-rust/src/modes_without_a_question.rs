//! What:
//! The ways a tool writes its hook into its shells without asking anybody:
//! every shell at once,
//! no shell at all,
//! the printed line of one shell,
//! and the clean-up of an uninstallation.
//! Why:
//! Agents,
//! scripts and installations never wait for a person,
//! and each of these modes is the same for every tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function everyShell(tool: Tool, home: string, variable: (name: string) => string | undefined): number;
//! export function noShell(tool: Tool, home: string, variable: (name: string) => string | undefined): number;
//! export function explainTheLine(tool: Tool, shell: Shell, home: string, variable: (name: string) => string | undefined): number;
//! export function takeTheLinesBack(tool: Tool, home: string, variable: (name: string) => string | undefined): void;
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
/// The record of offers is removed when the tool goes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rmSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Changing a start file can fail and is told beside the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;

/// What:
/// The borrowed path type.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The home folder and the start files are only looked at.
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
/// Each mode reads and writes the file of one shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile } from './settings_files_of_shells.ts';
/// ```
use crate::settings_files_of_shells::SettingsFile;

/// What:
/// The shells.
/// Why:
/// The printed line is for one shell.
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
/// These modes share them with the list.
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
/// Removes any line of this tool from one start file when the file has one.
/// Why:
/// Taking a line out must remove an older command's line too,
/// and both modes without a question share the step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAnyLineOfTool(file: SettingsFile, tool: Tool): boolean
/// ```
fn remove_any_line_of_tool(
    file: &SettingsFile,
    tool: &Tool,
) -> io::Result<bool> {
    // What:
    // `?` is Rust's error-propagation operator: when the call on its left answers an error,
    // the function returns that error at once, and when it answers a value the expression is that value.
    // Why:
    // Reading the start file can fail,
    // and the caller reports the failure beside the shell's name.
    // Gotcha:
    // `?` also converts the error type through `From`,
    // which works here because both sides use `io::Error`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasAny = file.hasAnyLine(tool); // throws on failure
    // ```
    let has_any: bool = file.has_any_line(tool)?;
    if !has_any {
        return Ok(false);
    }
    // The `?` returns a failure to write the file to the caller at once.
    file.remove_the_line(tool)?;
    return Ok(true);
}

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
    let files: Vec<SettingsFile> = match files_of_installed_shells(tool, home, variable) {
        Ok(found) => found,
        Err(problem) => {
            return Err(format!(
                "{}: the start file of a shell cannot be found: {problem}",
                tool.name
            ));
        }
    };
    if files.is_empty() {
        return Err(format!(
            "there is no {} here whose settings could be changed",
            shell_words(tool)
        ));
    }
    let mut changed: usize = 0;
    let mut failed: usize = 0;
    for file in files {
        // What:
        // Adding answers whether this file changed,
        // because moving a before-enter line or replacing an earlier one changes it too.
        // Why:
        // A line already there is not written a second time,
        // and a changed file is counted once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // match (file.addTheLine(tool)) { Ok(true) => changed++, Ok(false) => {}, Err(e) => failed++ }
        // ```
        match file.add_the_line(tool) {
            Ok(true) => {
                changed += 1;
                say(&format!(
                    "{}: new terminals load its hook.",
                    file.shown(home)
                ));
            }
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
    if changed > 0 {
        say("Terminals that are open now stay as they are.");
    } else if failed == 0 {
        // The tool can have changed other files of the person in the same run.
        say(&format!(
            "Every shell here already loads the hook of {}.",
            tool.name
        ));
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
        let file: SettingsFile = match SettingsFile::of(*shell, home, variable) {
            Ok(found) => found,
            Err(problem) => {
                failed += 1;
                remark(&format!(
                    "{}: the start file of {} cannot be found: {problem}",
                    tool.name,
                    shell.name()
                ));
                continue;
            }
        };
        // What:
        // Whether the file holds any line of the tool,
        // in its current form or an earlier one.
        // Why:
        // Taking the line out has to remove a line of an old command too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removed = file.hasAnyLine(tool) ? file.removeTheLine(tool) : false;
        // ```
        let removed: io::Result<bool> = remove_any_line_of_tool(&file, tool);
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
    let file: SettingsFile = match SettingsFile::of(shell, home, variable) {
        Ok(found) => found,
        Err(problem) => {
            remark(&format!(
                "{}: the start file of {} cannot be found: {problem}",
                tool.name,
                shell.name()
            ));
            return 1;
        }
    };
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
        // What:
        // Whether the file holds any line of the tool,
        // in its current form or an earlier one.
        // Why:
        // Uninstalling has to remove a line of an old command too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removed = file.hasAnyLine(tool) ? file.removeTheLine(tool) : false;
        // ```
        let removed: io::Result<bool> = remove_any_line_of_tool(&file, tool);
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
