//! What:
//!     The settings file:
//!     where it is,
//!     when it changed,
//!     and what is wrong with it.
//! Why:
//!     A person can write the file while the program runs.
//!     A file with a mistake is never written over,
//!     because it holds what the person just typed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class SettingsFile {
//!   look(): Settings | undefined;
//!   save(settings: Settings): void;
//!   problem(): string | undefined;
//! }
//! ```

/// What is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSettings, type Settings } from './settings.ts';
/// ```
use crate::settings::{
    Settings,
    read_settings,
};
/// The text of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settingsText } from './settings_text.ts';
/// ```
use crate::settings_text::settings_text;
/// What:
///     Files and folders,
///     and who may read a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs::{
    self,
    Permissions,
};
/// What:
///     `Write` is the trait with `write_all`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A method of the file handle.
/// ```
use std::io::{
    self,
    Write,
};
/// What:
///     The traits with the numbers only Linux and its relatives have:
///     who may read a file,
///     and the number of the file on its disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Fields of `fs.Stats`.
/// ```
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
/// What:
///     `Path` is a path someone else owns,
///     `PathBuf` one of our own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A moment on the clock of the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SystemTime = Date;
/// ```
use std::time::SystemTime;
/// What:
///     Makes a file with a name nobody uses yet.
/// Why:
///     The new text is complete before it takes the place of the old one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtemp } from 'node:fs/promises';
/// ```
use tempfile::Builder;

/// Where the file is inside the folder of all settings.
const PLACE: &str = "monochromatic-dev/system-monitor/settings.jsonc";

/// What:
///     A folder for one kind of file of the person who started the program:
///     the one a variable names,
///     or else the usual one below the home folder.
///     `None` is the answer for a person without a home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderOfThisPerson = ({ variable, belowHome }: Args): string | undefined => ...;
/// ```
pub fn folder_of_this_person(
    variable: &str,
    below_home: &str,
) -> Option<PathBuf> {
    // The standard asks for a whole path and says to ignore any other.
    if let Some(text) = std::env::var_os(variable) {
        let folder: PathBuf = PathBuf::from(text);
        if folder.is_absolute() {
            return Some(folder);
        }
    }
    return Some(std::env::home_dir()?.join(below_home));
}

/// What:
///     What tells one state of the file from the next:
///     its number,
///     its size and the time of its last change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    /// The number of the file on its disk.
    number: u64,
    /// The size in bytes.
    size: u64,
    /// The time of the last change.
    changed: SystemTime,
}

/// The state of the file at this path,
/// or `None` when there is none.
fn stamp_of(path: &Path) -> Option<Stamp> {
    let facts = fs::metadata(path).ok()?;
    return Some(Stamp {
        number: facts.ino(),
        size: facts.len(),
        changed: facts.modified().ok()?,
    });
}

/// What:
///     Writes the file in one step:
///     whoever reads it meanwhile sees the old text or the new one,
///     never half of it.
fn write(
    path: &Path,
    text: &str,
) -> io::Result<()> {
    // A person can keep the file somewhere else and have a link here, which stays a link this way.
    let target: PathBuf = fs::canonicalize(path).unwrap_or(path.to_path_buf());
    let folder: &Path = target.parent().unwrap_or(Path::new("/"));
    fs::create_dir_all(folder)?;
    // `0o666` lets everyone read and write, and the system takes away what the person's own setting forbids.
    let mut file = Builder::new()
        .permissions(Permissions::from_mode(0o666))
        .tempfile_in(folder)?;
    file.write_all(text.as_bytes())?;
    if let Ok(old) = fs::metadata(&target) {
        file.as_file().set_permissions(old.permissions())?;
    }
    // Without this, a power cut right after the next line can leave an empty file.
    file.as_file().sync_all()?;
    file.persist(&target)?;
    return Ok(());
}

/// The settings file.
#[derive(Debug, Default)]
pub struct SettingsFile {
    /// Where it is,
    /// or `None` when the person has no home folder.
    path: Option<PathBuf>,
    /// The last text of it that had a meaning.
    text: String,
    /// The state it was in when it was last looked at.
    stamp: Option<Stamp>,
    /// What is wrong in it.
    mistake: Option<String>,
    /// Why it could not be written.
    failure: Option<String>,
}

/// The methods of the settings file.
impl SettingsFile {
    /// A settings file at this path,
    /// which does not have to be there.
    pub fn new(path: Option<PathBuf>) -> Self {
        return Self {
            path,
            ..Self::default()
        };
    }

    /// What:
    ///     The settings file of the person who started the program.
    ///     `$XDG_CONFIG_HOME` is where a person can move all settings to,
    ///     and only counts when it is a full path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static ofThisPerson(): SettingsFile
    /// ```
    pub fn of_this_person() -> Self {
        return match folder_of_this_person("XDG_CONFIG_HOME", ".config") {
            Some(folder) => Self::new(Some(folder.join(PLACE))),
            None => Self::new(None),
        };
    }

    /// Where the file is,
    /// for a person to read.
    pub fn shown_path(&self) -> String {
        let Some(path) = &self.path else {
            return String::new();
        };
        if let Some(home) = std::env::home_dir()
            && let Ok(rest) = path.strip_prefix(home)
        {
            return format!("~/{}", rest.display());
        }
        return path.display().to_string();
    }

    /// What:
    ///     The settings of the file when someone else changed it since the last look,
    ///     and `None` when nobody did or the new text has a mistake.
    /// Why:
    ///     This is asked every second.
    ///     Asking for the time of the last change takes about a millionth of one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// look(): Settings | undefined
    /// ```
    pub fn look(&mut self) -> Option<Settings> {
        let path: &Path = self.path.as_deref()?;
        let stamp: Option<Stamp> = stamp_of(path);
        if stamp == self.stamp {
            return None;
        }
        self.stamp = stamp;
        self.mistake = None;
        if stamp.is_none() {
            // Someone deleted it. The window stays as it is, and the next change makes a new file.
            self.text.clear();
            return None;
        }
        let message: String = match fs::read_to_string(path) {
            Ok(text) => match read_settings(&text) {
                Ok(settings) => {
                    self.text = text;
                    return Some(settings);
                }
                Err(mistake) => mistake,
            },
            Err(error) => error.to_string(),
        };
        self.mistake = Some(message);
        return None;
    }

    /// What:
    ///     Saves the settings,
    ///     unless the file has a mistake in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// save(settings: Settings): void
    /// ```
    pub fn save(
        &mut self,
        settings: &Settings,
    ) {
        let Some(path) = &self.path else {
            return;
        };
        if self.mistake.is_some() {
            return;
        }
        let text: String = settings_text(settings, &self.text);
        if text == self.text {
            return;
        }
        match write(path, &text) {
            Ok(()) => {
                self.stamp = stamp_of(path);
                self.text = text;
                self.failure = None;
            }
            Err(error) => self.failure = Some(error.to_string()),
        }
    }

    /// What:
    ///     What a person has to know about the file,
    ///     or `None` when all is well.
    pub fn problem(&self) -> Option<String> {
        if let Some(mistake) = &self.mistake {
            return Some(format!(
                "The settings file has a mistake, so changes are not saved until it is fixed.\n{}\n{mistake}",
                self.shown_path()
            ));
        }
        // `?` leaves the function with `None` when there was no failure.
        let failure: &String = self.failure.as_ref()?;
        return Some(format!(
            "The settings could not be saved.\n{}\n{failure}",
            self.shown_path()
        ));
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "settings_file_tests.rs"]
mod tests;
