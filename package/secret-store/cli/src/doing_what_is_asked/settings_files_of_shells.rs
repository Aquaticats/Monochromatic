//! What:
//! The files that shells read when a terminal opens,
//! and the one line in them that is about stand-ins.
//! Why:
//! These files belong to the person and hold a lot of other things.
//! Only our own lines are added or removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class SettingsFile { hasTheLine(): boolean; addTheLine(): void; removeTheLine(): void }
//! ```

/// What:
/// Text of the system.
/// Why:
/// Some people keep these files elsewhere,
/// and a variable says where.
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
/// Who may use a file.
/// Why:
/// That stays as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `statSync(path).mode`.
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
/// The types for paths.
/// Why:
/// Each file has one.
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
/// The shells.
/// Why:
/// Each has a file and a line of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shell } from './settling_into_a_terminal.ts';
/// ```
use crate::doing_what_is_asked::settling_into_a_terminal::Shell;

/// What:
/// Replacing a file at once.
/// Why:
/// Half of such a file could keep a person from opening a terminal.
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
/// Where the installed command is.
/// Why:
/// The line starts it by its full path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::COMMAND;

/// What:
/// The comment above the line.
/// Why:
/// Whoever finds it later learns what it does and how to change that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMENT = '# Gives every new terminal stand-ins /* ... */';
/// ```
const COMMENT: &str =
    "# Gives every new terminal stand-ins for your secrets. To change that, type: secret init";

/// What:
/// Who may use a file that is made here.
/// Why:
/// It is what shells and editors use for theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USUAL = 0o644;
/// ```
const USUAL: u32 = 0o644;

/// What:
/// The settings file of one shell.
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
/// Finding the file and changing the one line.
/// Why:
/// This is all that is ever done with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SettingsFile { /* ... */ }
/// ```
impl SettingsFile {
    /// What:
    /// Where a shell looks for its settings.
    /// `variable` gives the value of a variable.
    /// Why:
    /// fish and zsh each have one that names another folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static of(shell: Shell, home: string, variable: (name: string) => string | undefined): SettingsFile
    /// ```
    pub fn of(
        shell: Shell,
        home: &Path,
        variable: fn(&str) -> Option<OsString>,
    ) -> SettingsFile {
        let folder_in = |name: &str, usual: PathBuf| -> PathBuf {
            return match variable(name) {
                Some(folder) if !folder.is_empty() => PathBuf::from(folder),
                _ => usual,
            };
        };
        let path: PathBuf = match shell {
            Shell::Fish => folder_in("XDG_CONFIG_HOME", home.join(".config"))
                .join("fish")
                .join("config.fish"),
            Shell::Bash => home.join(".bashrc"),
            Shell::Zsh => folder_in("ZDOTDIR", home.to_path_buf()).join(".zshrc"),
            // PowerShell keeps its profile below the folder that XDG_CONFIG_HOME names on Linux.
            Shell::Pwsh => folder_in("XDG_CONFIG_HOME", home.join(".config"))
                .join("powershell")
                .join("Microsoft.PowerShell_profile.ps1"),
        };
        return SettingsFile {
            shell,
            path,
        };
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
    /// The line for this shell.
    /// Why:
    /// After an uninstallation it does nothing,
    /// and scripts do not need it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line(): string
    /// ```
    pub fn line(&self) -> String {
        let name: &str = self.shell.name();
        return match self.shell {
            Shell::Fish => format!(
                "test -x {COMMAND}; and status is-interactive; and {COMMAND} init {name} | source"
            ),
            Shell::Bash => format!(
                "if [[ $- == *i* && -x {COMMAND} ]]; then eval \"$({COMMAND} init {name})\"; fi"
            ),
            Shell::Zsh => format!(
                "if [[ -o interactive && -x {COMMAND} ]]; then eval \"$({COMMAND} init {name})\"; fi"
            ),
            // PowerShell reads the script when the profile is loaded.
            Shell::Pwsh => format!(
                "if (Test-Path -LiteralPath '{COMMAND}' -PathType Leaf) {{ Invoke-Expression (& {COMMAND} init {name}) }}"
            ),
        };
    }

    /// What:
    /// Whether the line is in the file,
    /// also when somebody wrote it in another way.
    /// Why:
    /// It must not be added twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasTheLine(): boolean
    /// ```
    pub fn has_the_line(&self) -> io::Result<bool> {
        let text: String = self.read()?;
        return Ok(text.lines().any(|line| return self.is_ours(line)));
    }

    /// What:
    /// Adds the line at the end.
    /// Why:
    /// What is set further up,
    /// such as `PATH`,
    /// is right by then.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addTheLine(): void
    /// ```
    pub fn add_the_line(&self) -> io::Result<()> {
        let mut text: String = self.read()?;
        if !text.is_empty() {
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text.push('\n');
        }
        text.push_str(&format!("{COMMENT}\n{}\n", self.line()));
        return self.write(&text);
    }

    /// What:
    /// Removes the line with its comment and the empty line above.
    /// Why:
    /// The file is then as it was before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeTheLine(): void
    /// ```
    pub fn remove_the_line(&self) -> io::Result<()> {
        let text: String = self.read()?;
        let mut kept: Vec<&str> = Vec::new();
        for line in text.split_inclusive('\n') {
            if !self.is_ours(line) {
                kept.push(line);
                continue;
            }
            if kept
                .last()
                .is_some_and(|above| return above.trim_end() == COMMENT)
            {
                kept.pop();
                if kept
                    .last()
                    .is_some_and(|above| return above.trim().is_empty())
                {
                    kept.pop();
                }
            }
        }
        return self.write(&kept.concat());
    }

    /// What:
    /// Whether a line starts our script for this shell.
    /// Why:
    /// A comment about it does not count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #isOurs(line: string): boolean
    /// ```
    fn is_ours(
        &self,
        line: &str,
    ) -> bool {
        let start: String = format!("{COMMAND} init {}", self.shell.name());
        return !line.trim_start().starts_with('#') && line.contains(&start);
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
        let mode: u32 = match fs::metadata(&real) {
            Ok(details) => details.permissions().mode() & 0o7777,
            Err(_) => USUAL,
        };
        let temporary: PathBuf = real.with_extension(format!("{}.secret-new", std::process::id()));
        let access: Access = Access {
            mode,
            group: None,
        };
        return write_in_one_step(&real, &temporary, text.as_bytes(), access);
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
/// // settings_files_of_shells.unit.test.ts
/// ```
#[cfg(test)]
#[path = "settings_files_of_shells_tests.rs"]
mod tests;
