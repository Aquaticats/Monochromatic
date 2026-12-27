//! What:
//! The start file of one shell and the line of one tool in it.
//! Why:
//! A person's start file holds years of work,
//! and only our own comment and line are added or removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class SettingsFile { hasTheLine(tool: Tool): boolean; addTheLine(tool: Tool): void; removeTheLine(tool: Tool): void }
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// A variable names another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// Files.
/// Why:
/// They are read and written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, realpathSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A file that is not there yet is no failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// Who may use a file on Unix.
/// Why:
/// That stays as it was when the file is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `statSync(path).mode`.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
/// The type for a borrowed path.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The caller's home folder and the file's path are looked at.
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
/// The shells and where their start files live.
/// Why:
/// The file and the shell always go together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shell } from './the_shells.ts';
/// ```
use crate::the_shells::Shell;

/// What:
/// The tool whose line is added or removed.
/// Why:
/// Its comment and line are written,
/// and its command is recognized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Tool } from './a_tool_with_a_hook.ts';
/// ```
use crate::a_tool_with_a_hook::Tool;

/// What:
/// The text changes themselves.
/// Why:
/// They keep every other byte exactly as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addTheLine, isAnyLineOfToolThere, isTheLineThere, removeTheLine } from './changing_a_start_file.ts';
/// ```
use crate::changing_a_start_file::{
    add_the_line as add_to_text,
    is_any_line_of_tool_there,
    is_the_line_there,
    remove_the_line as remove_from_text,
};

/// What:
/// The line that the shell reads.
/// Why:
/// `line` reports the same line that a change would write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lineFor } from './the_line_of_a_shell.ts';
/// ```
use crate::the_line_of_a_shell::line_for;

/// What:
/// Replacing a file at once.
/// Why:
/// Half of such a file could keep a person from opening a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeInOneStep } from './writing_a_file_in_one_step.ts';
/// ```
use crate::writing_a_file_in_one_step::{
    Access,
    write_in_one_step,
};

/// What:
/// Who may use a file that is made here on Unix.
/// Why:
/// It is what shells and editors use for theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USUAL = 0o644;
/// ```
#[cfg(unix)]
const USUAL: u32 = 0o644;

/// What:
/// The start file of one shell.
/// Why:
/// The file and the shell always go together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettingsFile = { shell: Shell; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettingsFile {
    /// The shell that reads it.
    pub shell: Shell,
    /// Where it is.
    pub path: PathBuf,
}

/// What:
/// Finding the file and changing the line of one tool.
/// Why:
/// This is all that is ever done with a start file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SettingsFile { /* ... */ }
/// ```
impl SettingsFile {
    /// What:
    /// Where a shell looks for its start file.
    /// `variable` gives the value of a variable,
    /// and a failure says that the system could not name the folder.
    /// Why:
    /// Fish,
    /// zsh and PowerShell move their folders through variables,
    /// and on Windows the system names the Documents folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static of(shell: Shell, home: string, variable: (name: string) => string | undefined): SettingsFile
    /// ```
    pub fn of(
        shell: Shell,
        home: &Path,
        variable: impl Fn(&str) -> Option<OsString>,
    ) -> io::Result<SettingsFile> {
        return Ok(SettingsFile {
            shell,
            path: shell.start_file(home, variable)?,
        });
    }

    /// What:
    /// The path as a person writes it.
    /// Why:
    /// It is shorter with `~`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shown(home: string): string
    /// ```
    pub fn shown(
        &self,
        home: &Path,
    ) -> String {
        return match self.path.strip_prefix(home) {
            Ok(rest) => format!("~/{}", rest.display()),
            Err(_) => self.path.display().to_string(),
        };
    }

    /// What:
    /// The line for this shell and tool.
    /// Why:
    /// After an uninstallation it does nothing,
    /// and the message about a failure names it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line(tool: Tool): string
    /// ```
    pub fn line(
        &self,
        tool: &Tool,
    ) -> String {
        return line_for(tool, self.shell);
    }

    /// What:
    /// Whether the line is in the file,
    /// also when somebody wrote it in another way.
    /// Why:
    /// It must not be added twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasTheLine(tool: Tool): boolean
    /// ```
    pub fn has_the_line(
        &self,
        tool: &Tool,
    ) -> io::Result<bool> {
        let text: String = self.read()?;
        return Ok(is_the_line_there(tool, self.shell, &text));
    }

    /// What:
    /// Whether the file holds any line of the tool,
    /// in its current form or an earlier one.
    /// Why:
    /// Taking the line out has to remove an old line too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasAnyLine(tool: Tool): boolean
    /// ```
    pub fn has_any_line(
        &self,
        tool: &Tool,
    ) -> io::Result<bool> {
        let text: String = self.read()?;
        return Ok(is_any_line_of_tool_there(tool, self.shell, &text));
    }

    /// What:
    /// Adds the comment and line to the file,
    /// and says whether the file changed.
    /// It does nothing when the line is already there,
    /// except for before-enter,
    /// whose line is moved to the end when it stands earlier.
    /// Why:
    /// What is set further up,
    /// such as `PATH`,
    /// is right by the time it is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addTheLine(tool: Tool): boolean
    /// ```
    pub fn add_the_line(
        &self,
        tool: &Tool,
    ) -> io::Result<bool> {
        let text: String = self.read()?;
        let changed: String = add_to_text(tool, self.shell, &text);
        if changed == text {
            return Ok(false);
        }
        self.write(&changed)?;
        return Ok(true);
    }

    /// What:
    /// Removes the line with its comment and the empty line above it.
    /// A line that somebody put into a block of their own stays,
    /// and the answer is then an error that says so.
    /// Why:
    /// The file is then as it was before,
    /// and a person who hears that the line is gone can rely on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeTheLine(tool: Tool): void
    /// ```
    pub fn remove_the_line(
        &self,
        tool: &Tool,
    ) -> io::Result<()> {
        let text: String = self.read()?;
        let changed: String = remove_from_text(tool, self.shell, &text);
        if changed != text {
            self.write(&changed)?;
        }
        if is_any_line_of_tool_there(tool, self.shell, &changed) {
            return Err(io::Error::other(
                "it stands inside of a block that somebody wrote, which could be empty without it, so please take it out by hand",
            ));
        }
        return Ok(());
    }

    /// What:
    /// The text of the file.
    /// Why:
    /// One that is not there yet is empty.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #read(): string
    /// ```
    fn read(&self) -> io::Result<String> {
        return match fs::read_to_string(&self.path) {
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(String::new()),
            other => other,
        };
    }

    /// What:
    /// Writes the whole file at once.
    /// Why:
    /// Many people keep these files elsewhere and have a link in this place.
    /// The link stays,
    /// and the file behind it changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #write(text: string): void
    /// ```
    fn write(
        &self,
        text: &str,
    ) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let real: PathBuf = match fs::canonicalize(&self.path) {
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => self.path.clone(),
            other => other?,
        };
        let access: Access = access_of(&real)?;
        let temporary: PathBuf = real.with_extension(format!("{}.hook-new", std::process::id()));
        return write_in_one_step(&real, &temporary, text.as_bytes(), access);
    }
}

/// What:
/// Who may use the file at `path` on Unix,
/// and the usual rights when it is not there yet.
/// Why:
/// The rights of a person's start file stay when it is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accessOf(path: string): Access {
///   const stat = statSync(path, { throwIfNoEntry: false });
///   return { mode: (stat?.mode ?? 0o644) & 0o7777 };
/// }
/// ```
#[cfg(unix)]
fn access_of(path: &Path) -> io::Result<Access> {
    // What:
    // `fs::metadata` reads the mode of the file,
    // and a file that is not there takes the usual rights.
    // Why:
    // A new file gets the usual rights,
    // and an error other than a missing file is told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return { mode: statSync(path).mode & 0o7777 }; }
    // catch (e) { if (e.code === 'ENOENT') return { mode: 0o644 }; throw e; }
    // ```
    let mode: u32 = match fs::metadata(path) {
        Ok(details) => details.permissions().mode() & 0o7777,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => USUAL,
        Err(problem) => return Err(problem),
    };
    return Ok(Access {
        mode,
        group: None,
    });
}

/// What:
/// The Windows value that carries no mode and no group.
/// Why:
/// `write_in_one_step` keeps the access list of the existing file itself on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accessOf(path: string): Access { return {}; }
/// ```
#[cfg(not(unix))]
fn access_of(_path: &Path) -> io::Result<Access> {
    return Ok(Access {});
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // settings_files_of_shells.unit.test.ts
/// ```
#[cfg(test)]
#[path = "settings_files_of_shells_tests.rs"]
mod tests;
