//! What:
//! App passwords,
//! of which only a hash is kept.
//! Why:
//! An app proves with its password that it may have a secret.
//! Whoever reads this folder learns none of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isRight = (name: string, password: string) => hashOf(name, password) === readFileSync(`${folder}/${name}.sha256`, 'utf8').trim();
//! ```

/// What:
/// Files.
/// Why:
/// There is one with a hash for each app password.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A missing file means that there is no such app password.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// The type for a path that owns its text.
/// Why:
/// The folder keeps its own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// Randomness from the system.
/// Why:
/// Nobody can guess what is made of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomBytes } from 'node:crypto';
/// ```
use rustix::rand::{
    GetRandomFlags,
    getrandom,
};

/// What:
/// The hash.
/// `Digest` makes its functions available.
/// Why:
/// An app password has 256 random bits,
/// so a fast hash is enough.
/// The slow ones are for passwords that people think of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// The password itself exists only for a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// The checked name.
/// Why:
/// It becomes a file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SecretName } from './names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// Replacing a file at once.
/// Why:
/// An interrupted change leaves the old hash or the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rememberTheFolder, writeInOneStep } from './writing_a_file_in_one_step.ts';
/// ```
use crate::keeping_secrets_in_files::writing_a_file_in_one_step::{
    Access,
    remember_the_folder,
    write_in_one_step,
};

/// What:
/// How many random bytes an app password has.
/// Why:
/// These are 256 bits,
/// as many as the hash gives out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RANDOM_BYTES = 256 / 8;
/// ```
const RANDOM_BYTES: usize = 256 / 8;

/// What:
/// Who may use a hash file.
/// Why:
/// The service may read it,
/// and it has the group of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOR_THE_SERVICE = { mode: 0o640 };
/// ```
const FOR_THE_SERVICE: Access = Access {
    mode: 0o640,
    group: None,
};

/// What:
/// The folder with the hashes.
/// Why:
/// Nothing in it is kept in memory,
/// so a change counts at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderOfAppPasswords { #path: string }
/// ```
#[derive(Clone, Debug)]
pub struct FolderOfAppPasswords {
    /// Where the folder is.
    path: PathBuf,
}

/// What:
/// Everything that can be done with the folder.
/// Why:
/// An app password can be made,
/// checked and removed,
/// and never be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderOfAppPasswords { /* ... */ }
/// ```
impl FolderOfAppPasswords {
    /// What:
    /// Names the folder to work with.
    /// Why:
    /// Tests use a folder of their own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(path: string)
    /// ```
    pub fn at(path: PathBuf) -> FolderOfAppPasswords {
        return FolderOfAppPasswords {
            path,
        };
    }

    /// What:
    /// Makes a new app password,
    /// keeps its hash and gives the password back.
    /// An older one of the same name stops counting.
    /// Why:
    /// This is the only time it can be seen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// makeNew(name: SecretName): string
    /// ```
    pub fn make_new(
        &self,
        name: &SecretName,
    ) -> io::Result<Zeroizing<String>> {
        let mut random: Zeroizing<Vec<u8>> = Zeroizing::new(vec![0; RANDOM_BYTES]);
        let mut filled: usize = 0;
        while filled < random.len() {
            filled += getrandom(&mut random[filled..], GetRandomFlags::empty())?;
        }
        let password: Zeroizing<String> = Zeroizing::new(format!("app-{}", in_digits(&random)));
        let temporary: PathBuf = self
            .path
            .join(format!(".{name}.{}.new", std::process::id()));
        let line: String = format!("{}\n", hash_of(name, &password));
        write_in_one_step(
            &self.path_of(name),
            &temporary,
            line.as_bytes(),
            FOR_THE_SERVICE,
        )?;
        return Ok(password);
    }

    /// What:
    /// Whether this is the app password of that name.
    /// Why:
    /// Two hashes are compared.
    /// How long that takes says nothing about the password.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isRight(name: SecretName, password: string): boolean
    /// ```
    pub fn is_right(
        &self,
        name: &SecretName,
        password: &str,
    ) -> io::Result<bool> {
        return match fs::read_to_string(self.path_of(name)) {
            Ok(line) => Ok(line.trim_end() == hash_of(name, password)),
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(problem) => Err(problem),
        };
    }

    /// What:
    /// Removes an app password and says whether there was one.
    /// Why:
    /// An app that still uses it is refused from then on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remove(name: SecretName): boolean
    /// ```
    pub fn remove(
        &self,
        name: &SecretName,
    ) -> io::Result<bool> {
        let path: PathBuf = self.path_of(name);
        return match fs::remove_file(&path) {
            Ok(()) => {
                remember_the_folder(&path)?;
                Ok(true)
            }
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(problem) => Err(problem),
        };
    }

    /// What:
    /// The file with the hash of an app password.
    /// Why:
    /// The ending says what is in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #pathOf(name: SecretName): string
    /// ```
    fn path_of(
        &self,
        name: &SecretName,
    ) -> PathBuf {
        return self.path.join(format!("{name}.sha256"));
    }
}

/// What:
/// The hash of an app password together with its name.
/// Why:
/// A hash file that is renamed fits no password any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hashOf = (name: string, password: string) => createHash('sha256').update(`${name}:${password}`).digest('hex');
/// ```
fn hash_of(
    name: &SecretName,
    password: &str,
) -> String {
    let mut hash: Sha256 = Sha256::new();
    hash.update(name.as_text());
    hash.update(":");
    hash.update(password);
    return in_digits(&hash.finalize());
}

/// What:
/// Bytes as pairs of digits such as `3f`.
/// Why:
/// They can be typed and copied without any trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inDigits = (bytes: Uint8Array) => Buffer.from(bytes).toString('hex');
/// ```
fn in_digits(bytes: &[u8]) -> String {
    let mut digits: String = String::new();
    for byte in bytes {
        digits.push_str(&format!("{byte:02x}"));
    }
    return digits;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // app_passwords.unit.test.ts
/// ```
#[cfg(test)]
#[path = "app_passwords_tests.rs"]
mod tests;
