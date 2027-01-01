//! What:
//! The folder with one file for each master key.
//! Why:
//! The ending of a file says what kind of master key it is,
//! and everyone in the group of the folder may read the names and not the files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class FolderOfMasterKeys { whatIsThere(): [MasterKeyName, Kind][] }
//! ```

/// What:
/// Listing a folder.
/// Why:
/// The files are its entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The type for a path that we own.
/// Why:
/// The folder is kept for later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::PathBuf;

/// What:
/// The checked name of a master key.
/// Why:
/// It is a file name without its ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName } from './names_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_master_keys::MasterKeyName;

/// What:
/// The kinds of master keys.
/// Why:
/// They differ in what happens when this computer is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kind = 'only here' | 'with a copy' | 'lost';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// It is locked to this computer.
    OnlyHere,
    /// Its text is in the file,
    /// so that a person can keep a copy elsewhere.
    WithACopy,
    /// It was locked to this computer and could not be opened any more.
    /// It may open again when a setting is changed back.
    Lost,
}

/// What:
/// What the name of a file ends with.
/// Why:
/// Each kind has its own ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ending = { 'only here': '.sealed', 'with a copy': '.key', lost: '.lost' };
/// ```
impl Kind {
    /// All of them.
    const ALL: [Kind; 3] = [Kind::OnlyHere, Kind::WithACopy, Kind::Lost];

    /// The ending of this one.
    fn ending(self) -> &'static str {
        return match self {
            Kind::OnlyHere => ".sealed",
            Kind::WithACopy => ".key",
            Kind::Lost => ".lost",
        };
    }
}

/// What:
/// The folder.
/// Why:
/// Tests use one of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderOfMasterKeys { #path: string }
/// ```
#[derive(Clone, Debug)]
pub struct FolderOfMasterKeys {
    /// Where it is.
    path: PathBuf,
}

/// What:
/// Looking into the folder.
/// Why:
/// Nothing here opens a key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderOfMasterKeys { /* ... */ }
/// ```
impl FolderOfMasterKeys {
    /// Names the folder to work with.
    pub fn at(path: PathBuf) -> FolderOfMasterKeys {
        return FolderOfMasterKeys {
            path,
        };
    }

    /// The master keys and their kinds,
    /// in the order of the alphabet.
    pub fn what_is_there(&self) -> Result<Vec<(MasterKeyName, Kind)>, String> {
        let cannot_read = |problem: std::io::Error| {
            return format!("{} cannot be read: {problem}", self.path.display());
        };
        let mut found: Vec<(MasterKeyName, Kind)> = Vec::new();
        for entry in fs::read_dir(&self.path).map_err(cannot_read)? {
            let file_name: String = entry
                .map_err(cannot_read)?
                .file_name()
                .to_string_lossy()
                .into_owned();
            for kind in Kind::ALL {
                if let Some(text) = file_name.strip_suffix(kind.ending())
                    && let Ok(name) = MasterKeyName::from_text(text)
                {
                    found.push((name, kind));
                }
            }
        }
        found.sort_by(|one, other| return one.0.cmp(&other.0));
        return Ok(found);
    }

    /// The names of all master keys of one kind.
    pub fn of_kind(
        &self,
        wanted: Kind,
    ) -> Result<Vec<MasterKeyName>, String> {
        let mut names: Vec<MasterKeyName> = Vec::new();
        for (name, kind) in self.what_is_there()? {
            if kind == wanted {
                names.push(name);
            }
        }
        return Ok(names);
    }

    /// The kind of one master key,
    /// or nothing if there is none of that name.
    pub fn kind_of(
        &self,
        wanted: &MasterKeyName,
    ) -> Result<Option<Kind>, String> {
        for (name, kind) in self.what_is_there()? {
            if name == *wanted {
                return Ok(Some(kind));
            }
        }
        return Ok(None);
    }

    /// The path of a file,
    /// also of one that is not there yet.
    pub fn path_of(
        &self,
        name: &MasterKeyName,
        kind: Kind,
    ) -> PathBuf {
        return self.path.join(format!("{name}{}", kind.ending()));
    }

    /// The first free name for a master key that cannot be opened any more,
    /// such as `this-computer-lost-1`.
    pub fn name_for_a_lost_one(
        &self,
        name: &MasterKeyName,
    ) -> Result<MasterKeyName, String> {
        let mut number: u32 = 1;
        loop {
            let free = MasterKeyName::from_text(&format!("{name}-lost-{number}"))?;
            if self.kind_of(&free)?.is_none() {
                return Ok(free);
            }
            number += 1;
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
/// // the_folder_of_master_keys.unit.test.ts
/// ```
#[cfg(test)]
#[path = "the_folder_of_master_keys_tests.rs"]
mod tests;
