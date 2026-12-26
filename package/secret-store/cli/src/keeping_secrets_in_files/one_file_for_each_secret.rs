//! What:
//! The folder with the encrypted files,
//! one for each secret.
//! Why:
//! Every function here touches the file of one secret,
//! and only `what_is_there` looks at the others,
//! by name alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class FolderOfSecrets { whatIsThere(); set(name, value, key); read(name, key); remove(name); }
//! ```

/// What:
/// Pairs that are sorted by their first part.
/// Why:
/// Each secret has one master key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<SecretName, MasterKeyName>()`.
/// ```
use std::collections::BTreeMap;

/// What:
/// Import the standard library's part for turning values into text.
/// Why:
/// A problem with a file is shown to a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// Import the functions for whole files and folders.
/// Why:
/// Secrets are read,
/// listed and removed with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir, readFile, unlink } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
/// Import the standard library's part for reading and writing.
/// Why:
/// Its error says whether a file is missing or something else is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// Import the types for paths.
/// `PathBuf` owns its text and `Path` borrows it.
/// Why:
/// The folder keeps its own path,
/// and the functions only lend it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Import a wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// An opened secret should not stay in memory after its use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// The checked name of a secret.
/// Why:
/// It is safe to use in a file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SecretName } from './names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// The two halves of the key and what can go wrong with them.
/// Why:
/// Reading takes the whole key and writing only the public half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeyForWriting, OpeningProblem, TheKey } from './the_key.ts';
/// ```
use crate::keeping_secrets_in_files::the_key::{
    KeyForWriting,
    OpeningProblem,
};

/// What:
/// Something that may have the key for a secret.
/// Why:
/// The file name says which master key is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HasKeys } from './master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::master_keys::HasKeys;

/// What:
/// The checked name of a master key.
/// Why:
/// It is the middle part of a file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName } from './names_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_master_keys::MasterKeyName;

/// What:
/// Replacing a file at once,
/// and making the disk remember a folder.
/// Why:
/// An interrupted change must leave the old secret or the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, rememberTheFolder, writeInOneStep } from './writing_a_file_in_one_step.ts';
/// ```
use crate::keeping_secrets_in_files::writing_a_file_in_one_step::{
    Access,
    remember_the_folder,
    write_in_one_step,
};

/// What:
/// How every encrypted file ends.
/// Why:
/// It is the ending that the `age` program gives its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDING = '.age';
/// ```
const ENDING: &str = ".age";

/// What:
/// How a file ends that is not complete yet.
/// Why:
/// One that was left behind can be told apart from a secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNFINISHED = '.new';
/// ```
const UNFINISHED: &str = ".new";

/// What:
/// The owner may read and write,
/// and the group of the folder may read.
/// Why:
/// The folder belongs to the administrator and has the person's own group.
/// So the person's backup can copy the encrypted files,
/// and none of their programs can change them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READABLE_BY_THE_GROUP = { mode: 0o640 };
/// ```
const READABLE_BY_THE_GROUP: Access = Access {
    mode: 0o640,
    group: None,
};

/// What:
/// The folder with all secrets.
/// Why:
/// Nothing in it is kept in memory,
/// so a change by another process counts at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderOfSecrets { #path: string }
/// ```
#[derive(Clone, Debug)]
pub struct FolderOfSecrets {
    /// Where the folder is.
    path: PathBuf,
}

/// What:
/// What a look into the folder finds.
/// Why:
/// A file that does not belong there is told,
/// because it could be a secret under a name that is not allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatIsThere = { names: SecretName[]; otherFiles: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WhatIsThere {
    /// The secrets,
    /// in the order of the alphabet.
    pub names: Vec<SecretName>,
    /// The master key that each of them is locked with.
    pub locked_with: BTreeMap<SecretName, MasterKeyName>,
    /// Everything else,
    /// except unfinished files.
    pub other_files: Vec<String>,
}

/// What:
/// Whether a secret was there before it was set.
/// Why:
/// The answer to a person says "added" or "changed",
/// which shows a mistyped name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetResult = 'added' | 'changed';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetResult {
    /// There was none of that name.
    Added,
    /// It replaced an older value.
    Changed,
}

/// What:
/// Why something with a secret did not work.
/// Why:
/// Each kind has its own way out,
/// and the message says which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SecretProblem = { kind: 'not there' | 'other key' | 'damaged' | 'not locked' | 'file' /* ... */ };
/// ```
#[derive(Debug)]
pub enum SecretProblem {
    /// There is no secret of that name.
    NotThere(
        /// The name that was asked for.
        SecretName,
    ),
    /// The file was locked with a different key.
    OtherKey(
        /// The secret it holds.
        SecretName,
    ),
    /// It stays with the master key that it has.
    KeptWithAnother {
        /// The secret that was to be set.
        name: SecretName,
        /// The master key that it has.
        master: MasterKeyName,
    },
    /// Its master key is not at hand.
    NoMasterKey {
        /// The secret that was to be opened.
        name: SecretName,
        /// The master key that is missing.
        master: MasterKeyName,
    },
    /// The file is not what was once written.
    Damaged {
        /// The secret it held.
        name: SecretName,
        /// What the `age` library says about it.
        details: String,
    },
    /// The value could not be encrypted.
    NotLocked {
        /// The secret that was to be set.
        name: SecretName,
        /// What the `age` library says about it.
        details: String,
    },
    /// A file or folder could not be used.
    File {
        /// What was being done,
        /// such as "read".
        doing: &'static str,
        /// Which file or folder.
        path: PathBuf,
        /// What the system says about it.
        cause: io::Error,
    },
}

/// What:
/// The words for a problem with a secret.
/// Why:
/// They never hold a value,
/// so they can be shown and logged anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl fmt::Display for SecretProblem {
    /// Picks the sentence.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            SecretProblem::NotThere(name) => write!(out, "there is no secret {name}"),
            SecretProblem::OtherKey(name) => write!(
                out,
                "{name} was encrypted with another key, so it needs that key or a new value"
            ),
            SecretProblem::KeptWithAnother {
                name,
                master,
            } => write!(
                out,
                "{name} is locked with the master key {master} and stays with it; to lock it with another one, type: secret remove {name}, and then: secret set {name}"
            ),
            SecretProblem::NoMasterKey {
                name,
                master,
            } => write!(
                out,
                "{name} is locked with the master key {master}, which this computer cannot open now; to see what to do, type: secret doctor"
            ),
            SecretProblem::Damaged {
                name,
                details,
            } => write!(
                out,
                "the file of {name} is damaged, so it needs a backup or a new value ({details})"
            ),
            SecretProblem::NotLocked {
                name,
                details,
            } => {
                write!(
                    out,
                    "{name} could not be encrypted and was not changed ({details})"
                )
            }
            SecretProblem::File {
                doing,
                path,
                cause,
            } => {
                write!(out, "cannot {doing} {}: {cause}", path.display())
            }
        };
    }
}

/// What:
/// Marks the type as an error.
/// Why:
/// Code that passes on any kind of error can then pass on this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SecretProblem extends Error {}
/// ```
impl std::error::Error for SecretProblem {}

/// What:
/// Everything that can be done with the folder.
/// Why:
/// No other code knows how the files are called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderOfSecrets { /* ... */ }
/// ```
impl FolderOfSecrets {
    /// What:
    /// Names the folder to work with.
    /// Why:
    /// Tests use a folder of their own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(path: string)
    /// ```
    pub fn at(path: PathBuf) -> FolderOfSecrets {
        return FolderOfSecrets {
            path,
        };
    }

    /// What:
    /// Lists the secrets by their file names.
    /// Why:
    /// It needs no key and opens nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async whatIsThere(): Promise<WhatIsThere>
    /// ```
    pub fn what_is_there(&self) -> Result<WhatIsThere, SecretProblem> {
        let mut found: WhatIsThere = WhatIsThere::default();
        for file_name in self.file_names()? {
            // A second file for the same secret is never used, so it is told with the other files.
            if let Some((name, master)) = parts_of(&file_name)
                && !found.locked_with.contains_key(&name)
            {
                found.names.push(name.clone());
                found.locked_with.insert(name, master);
                continue;
            }
            if file_name.starts_with('.') && file_name.ends_with(UNFINISHED) {
                continue;
            }
            found.other_files.push(file_name);
        }
        found.names.sort();
        found.other_files.sort();
        return Ok(found);
    }

    /// What:
    /// Encrypts a value and makes it the one that counts.
    /// It takes only the public half of the key.
    /// Why:
    /// The old value stays closed,
    /// and so does every other secret.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async set(name: SecretName, value: Uint8Array, key: KeyForWriting): Promise<SetResult>
    /// ```
    pub fn set(
        &self,
        name: &SecretName,
        value: &[u8],
        key: &KeyForWriting,
    ) -> Result<SetResult, SecretProblem> {
        // Moving to another master key would need two steps, and a power loss between them two files.
        let there_before: bool = match self.file_of(name)? {
            Some((_, master)) if master != key.master => {
                return Err(SecretProblem::KeptWithAnother {
                    name: name.clone(),
                    master,
                });
            }
            Some(_) => true,
            None => false,
        };
        let encrypted: Vec<u8> = match key.lock(value) {
            Ok(encrypted) => encrypted,
            Err(problem) => {
                return Err(SecretProblem::NotLocked {
                    name: name.clone(),
                    details: problem.to_string(),
                });
            }
        };
        self.remove_unfinished(name)?;
        let path: PathBuf = self.path_of(name, &key.master);
        // The number of this process keeps two changes at the same time apart.
        let temporary: PathBuf = self
            .path
            .join(format!(".{name}.{}{UNFINISHED}", std::process::id()));
        if let Err(cause) = write_in_one_step(&path, &temporary, &encrypted, READABLE_BY_THE_GROUP)
        {
            return Err(file_problem("write", &path, cause));
        }
        if there_before {
            return Ok(SetResult::Changed);
        }
        return Ok(SetResult::Added);
    }

    /// What:
    /// Opens the file of one secret.
    /// Why:
    /// No other file is touched,
    /// so a damaged one elsewhere does not matter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async read(name: SecretName, keys: HasKeys): Promise<Uint8Array>
    /// ```
    pub fn read(
        &self,
        name: &SecretName,
        keys: &impl HasKeys,
    ) -> Result<Zeroizing<Vec<u8>>, SecretProblem> {
        let Some((path, master)) = self.file_of(name)? else {
            return Err(SecretProblem::NotThere(name.clone()));
        };
        let Some(key) = keys.find(&master) else {
            return Err(SecretProblem::NoMasterKey {
                name: name.clone(),
                master,
            });
        };
        let encrypted: Vec<u8> = match fs::read(&path) {
            Ok(encrypted) => encrypted,
            Err(cause) if cause.kind() == io::ErrorKind::NotFound => {
                return Err(SecretProblem::NotThere(name.clone()));
            }
            Err(cause) => return Err(file_problem("read", &path, cause)),
        };
        return match key.open(&encrypted) {
            Ok(value) => Ok(value),
            Err(OpeningProblem::OtherKey) => Err(SecretProblem::OtherKey(name.clone())),
            Err(OpeningProblem::Damaged(details)) => Err(SecretProblem::Damaged {
                name: name.clone(),
                details,
            }),
        };
    }

    /// What:
    /// Deletes one secret,
    /// and first any unfinished file of it.
    /// Why:
    /// After this no copy of it is left in the folder.
    /// If the computer stops in between,
    /// the secret is still listed and can be removed again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async remove(name: SecretName): Promise<void>
    /// ```
    pub fn remove(
        &self,
        name: &SecretName,
    ) -> Result<(), SecretProblem> {
        self.remove_unfinished(name)?;
        let Some((path, _)) = self.file_of(name)? else {
            return Err(SecretProblem::NotThere(name.clone()));
        };
        if let Err(cause) = fs::remove_file(&path) {
            if cause.kind() == io::ErrorKind::NotFound {
                return Err(SecretProblem::NotThere(name.clone()));
            }
            return Err(file_problem("remove", &path, cause));
        }
        return match remember_the_folder(&path) {
            Ok(()) => Ok(()),
            Err(cause) => Err(file_problem("save the removal of", &path, cause)),
        };
    }

    /// What:
    /// Sets a secret whose master key is lost,
    /// with another master key.
    /// Why:
    /// Its old file can never be opened again,
    /// so nothing is lost when it goes.
    /// If the computer stops before the old file is gone,
    /// the secret has to be set again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async setInPlaceOfALostOne(name: SecretName, value: Uint8Array, key: KeyForWriting): Promise<SetResult>
    /// ```
    pub fn set_in_place_of_a_lost_one(
        &self,
        name: &SecretName,
        value: &[u8],
        key: &KeyForWriting,
    ) -> Result<SetResult, SecretProblem> {
        let Some((path, master)) = self.file_of(name)? else {
            return self.set(name, value, key);
        };
        if master != key.master
            && let Err(cause) = fs::remove_file(&path)
        {
            return Err(file_problem("remove", &path, cause));
        }
        self.set(name, value, key)?;
        return Ok(SetResult::Changed);
    }

    /// What:
    /// Gives the files of one master key the name of another one.
    /// The answer is whose files these were.
    /// Why:
    /// A lost master key gets a new name,
    /// because a new one takes over the old name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async callTheMasterKey(present: MasterKeyName, other: MasterKeyName): Promise<SecretName[]>
    /// ```
    pub fn call_the_master_key(
        &self,
        present: &MasterKeyName,
        other: &MasterKeyName,
    ) -> Result<Vec<SecretName>, SecretProblem> {
        let mut renamed: Vec<SecretName> = Vec::new();
        for (name, master) in self.what_is_there()?.locked_with {
            if master != *present {
                continue;
            }
            self.rename(&self.path_of(&name, present), &self.path_of(&name, other))?;
            renamed.push(name);
        }
        return Ok(renamed);
    }

    /// What:
    /// Adds the name of a master key to files that have none.
    /// Why:
    /// Older versions had a single key,
    /// and called a file `GH_TOKEN.age`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async nameTheMasterKeyOfOlderFiles(master: MasterKeyName): Promise<void>
    /// ```
    pub fn name_the_master_key_of_older_files(
        &self,
        master: &MasterKeyName,
    ) -> Result<(), SecretProblem> {
        for file_name in self.what_is_there()?.other_files {
            if let Some(text) = file_name.strip_suffix(ENDING)
                && let Ok(name) = SecretName::from_text(text)
            {
                self.rename(&self.path.join(&file_name), &self.path_of(&name, master))?;
            }
        }
        return Ok(());
    }

    /// Renames one file.
    fn rename(
        &self,
        from: &Path,
        to: &Path,
    ) -> Result<(), SecretProblem> {
        if let Err(cause) = fs::rename(from, to) {
            return Err(file_problem("rename", from, cause));
        }
        return match remember_the_folder(to) {
            Ok(()) => Ok(()),
            Err(cause) => Err(file_problem("save the new name of", to, cause)),
        };
    }

    /// What:
    /// The path of the file that holds a secret.
    /// Why:
    /// The name was checked,
    /// so this never leads out of the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #pathOf(name: SecretName, master: MasterKeyName): string
    /// ```
    fn path_of(
        &self,
        name: &SecretName,
        master: &MasterKeyName,
    ) -> PathBuf {
        return self.path.join(format!("{name}.{master}{ENDING}"));
    }

    /// What:
    /// The file of a secret that is there,
    /// and the master key that it is locked with.
    /// Why:
    /// Only the name of the file says which master key that is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #fileOf(name: SecretName): [string, MasterKeyName] | undefined
    /// ```
    fn file_of(
        &self,
        name: &SecretName,
    ) -> Result<Option<(PathBuf, MasterKeyName)>, SecretProblem> {
        for file_name in self.file_names()? {
            if let Some((own_name, master)) = parts_of(&file_name)
                && own_name == *name
            {
                return Ok(Some((self.path.join(&file_name), master)));
            }
        }
        return Ok(None);
    }

    /// What:
    /// Deletes what an interrupted change of this secret left behind.
    /// Why:
    /// It is an encrypted copy of a value that nobody keeps track of.
    /// If another process is writing it right now,
    /// that one fails with a message and the secret keeps its older value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async #removeUnfinished(name: SecretName): Promise<void>
    /// ```
    fn remove_unfinished(
        &self,
        name: &SecretName,
    ) -> Result<(), SecretProblem> {
        let start: String = format!(".{name}.");
        for file_name in self.file_names()? {
            if !file_name.starts_with(&start) || !file_name.ends_with(UNFINISHED) {
                continue;
            }
            let path: PathBuf = self.path.join(&file_name);
            match fs::remove_file(&path) {
                Ok(()) => {}
                // Another process was faster,
                // and that is just as good.
                Err(cause) if cause.kind() == io::ErrorKind::NotFound => {}
                Err(cause) => return Err(file_problem("remove", &path, cause)),
            }
        }
        return Ok(());
    }

    /// What:
    /// The names of all files in the folder.
    /// Why:
    /// Listing and cleaning up both start from them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async #fileNames(): Promise<string[]>
    /// ```
    fn file_names(&self) -> Result<Vec<String>, SecretProblem> {
        let entries: fs::ReadDir = match fs::read_dir(&self.path) {
            Ok(entries) => entries,
            Err(cause) => return Err(file_problem("list", &self.path, cause)),
        };
        let mut names: Vec<String> = Vec::new();
        for entry in entries {
            match entry {
                // What:
                // `to_string_lossy` replaces bytes that are no text with a sign for that,
                // and `into_owned` makes it a text of its own.
                // Why:
                // Such a file is none of ours.
                // It ends up among the other files instead of stopping the list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // names.push(entry.name);
                // ```
                Ok(found) => names.push(found.file_name().to_string_lossy().into_owned()),
                Err(cause) => return Err(file_problem("list", &self.path, cause)),
            }
        }
        // With two files for one secret everybody has to take the same one.
        names.sort();
        return Ok(names);
    }
}

/// What:
/// Takes a file name such as `GH_TOKEN.with-a-copy.age` apart.
/// `split_once` cuts at the first dot,
/// and the name of a secret has none.
/// Why:
/// Listing secrets and finding one must read file names in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partsOf(fileName: string): [SecretName, MasterKeyName] | undefined
/// ```
fn parts_of(file_name: &str) -> Option<(SecretName, MasterKeyName)> {
    let (name, master) = file_name.strip_suffix(ENDING)?.split_once('.')?;
    return match (
        SecretName::from_text(name),
        MasterKeyName::from_text(master),
    ) {
        (Ok(secret), Ok(key)) => Some((secret, key)),
        _ => None,
    };
}

/// What:
/// Puts together what was being done,
/// where,
/// and what the system said.
/// Why:
/// Every function in this file reports a file problem the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileProblem(doing: string, path: string, cause: Error): SecretProblem
/// ```
fn file_problem(
    doing: &'static str,
    path: &Path,
    cause: io::Error,
) -> SecretProblem {
    return SecretProblem::File {
        doing,
        path: path.to_path_buf(),
        cause,
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // one_file_for_each_secret.unit.test.ts
/// ```
#[cfg(test)]
#[path = "one_file_for_each_secret_tests.rs"]
mod tests;
