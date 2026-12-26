//! What:
//! What can go wrong with a secret and the words that tell it.
//! Why:
//! Each kind has its own way out,
//! and the words never hold a value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SecretProblem = { kind: 'not there' | 'other key' | 'damaged' | 'not locked' | 'file' /* ... */ };
//! ```

/// What:
/// The standard library's part for turning values into text.
/// Why:
/// A problem with a file is shown to a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A file failure keeps the system's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// The types for paths.
/// `PathBuf` owns its text and `Path` borrows it.
/// Why:
/// A problem names the file or folder it came from.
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
/// The checked name of a secret.
/// Why:
/// A problem names the secret it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from './names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// The checked name of a master key.
/// Why:
/// A problem names the master key that is missing or in use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName } from './names_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_master_keys::MasterKeyName;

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
