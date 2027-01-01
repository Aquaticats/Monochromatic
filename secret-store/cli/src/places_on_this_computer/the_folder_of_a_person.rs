//! What:
//! Opens the folder with the secrets of a person,
//! and makes sure that it is the right one.
//! Why:
//! The folder belongs to the administrator,
//! but the one around it belongs to the person.
//! Any program of theirs could move it away and put another in its place,
//! with rules that send every secret to a stranger.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function openTheFolder(path: string, owner: number, recorded: number | undefined): TheFolder
//! ```

/// What:
/// The standard library's part for turning values into text.
/// Why:
/// A wrong folder is explained to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// Files.
/// Why:
/// The folder is kept open while something in it is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::fs::{
    File,
    Metadata,
    OpenOptions,
};

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// The folder can be missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// Parts of the standard library that exist only on Unix-like systems.
/// Why:
/// They tell who owns a folder and what number it has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stat } from 'node:fs/promises';
/// ```
use std::os::{
    fd::AsRawFd,
    unix::fs::{
        MetadataExt,
        OpenOptionsExt,
    },
};

/// What:
/// The types for paths.
/// Why:
/// The folder is found by one and used by another.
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
/// Ways to open something.
/// Why:
/// A link in the place of the folder must not be followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:fs';
/// ```
use rustix::fs::OFlags;

/// What:
/// The number of the administrator.
/// Why:
/// It is 0 on every Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADMINISTRATOR = 0;
/// ```
pub const ADMINISTRATOR: u32 = 0;

/// What:
/// What would let somebody else than the owner change a folder.
/// Why:
/// These are the two marks for writing,
/// one for the group and one for everyone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITING_BY_OTHERS = 0o022;
/// ```
const WRITING_BY_OTHERS: u32 = 0o022;

/// What:
/// The folder,
/// open and checked.
/// Why:
/// As long as this value exists it stays the same folder,
/// whatever happens to its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheFolder { #open: FileHandle; number: number }
/// ```
#[derive(Debug)]
pub struct TheFolder {
    /// The open folder.
    open: File,
    /// The number that it has on its disk.
    number: u64,
}

/// What:
/// Why a folder is not used.
/// Why:
/// A swapped folder can be an attack,
/// so the words say that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderProblem = 'missing' | 'not by the administrator' | 'another one';
/// ```
#[derive(Debug)]
pub enum FolderProblem {
    /// It cannot be opened,
    /// or something else is in its place.
    CannotOpen {
        /// Where it should be.
        path: PathBuf,
        /// What the system says about it.
        cause: io::Error,
    },
    /// Somebody else than the administrator made it or can change it.
    NotOnlyByTheAdministrator(
        /// Where it is.
        PathBuf,
    ),
    /// It is not the folder that was there at the installation.
    AnotherOne(
        /// Where it is.
        PathBuf,
    ),
}

/// What:
/// The words for a folder that is not used.
/// Why:
/// They say what a person can do about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl fmt::Display for FolderProblem {
    /// Picks the sentence.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            FolderProblem::CannotOpen {
                path,
                cause,
            } => write!(out, "the folder {} cannot be used: {cause}", path.display()),
            FolderProblem::NotOnlyByTheAdministrator(path) => write!(
                out,
                "{} was not made by the administrator, or others can change it; a program may have put it there to change your rules, so nothing in it is used",
                path.display()
            ),
            FolderProblem::AnotherOne(path) => write!(
                out,
                "{} is not the folder from the installation; if you moved or restored it yourself, look at the rules in it and type: sudo secret install",
                path.display()
            ),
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
/// class FolderProblem extends Error {}
/// ```
impl std::error::Error for FolderProblem {}

/// What:
/// Opening the folder and finding things in it.
/// Why:
/// There is no way to get one that was not checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheFolder { /* ... */ }
/// ```
impl TheFolder {
    /// What:
    /// Opens the folder and checks it.
    /// `owner` is the administrator,
    /// and the tests put themselves in that place.
    /// `recorded` is the number from the installation,
    /// which the installation itself does not have yet.
    /// Why:
    /// What was opened is checked and not what the name leads to,
    /// so nothing can be swapped in between.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(path: string, owner: number, recorded?: number): TheFolder // throws FolderProblem
    /// ```
    pub fn open(
        path: &Path,
        owner: u32,
        recorded: Option<u64>,
    ) -> Result<TheFolder, FolderProblem> {
        let flags: OFlags = OFlags::DIRECTORY | OFlags::NOFOLLOW;
        let opened: io::Result<File> = OpenOptions::new()
            .read(true)
            .custom_flags(flags.bits().cast_signed())
            .open(path);
        let open: File = match opened {
            Ok(open) => open,
            Err(cause) => return Err(cannot_open(path, cause)),
        };
        let details: Metadata = match open.metadata() {
            Ok(details) => details,
            Err(cause) => return Err(cannot_open(path, cause)),
        };
        if details.uid() != owner || details.mode() & WRITING_BY_OTHERS != 0 {
            return Err(FolderProblem::NotOnlyByTheAdministrator(path.to_path_buf()));
        }
        let number: u64 = details.ino();
        if let Some(expected) = recorded
            && expected != number
        {
            return Err(FolderProblem::AnotherOne(path.to_path_buf()));
        }
        return Ok(TheFolder {
            open,
            number,
        });
    }

    /// What:
    /// A path to something in the folder,
    /// by way of the number of the open folder.
    /// Why:
    /// It leads into the checked folder even if its name now leads elsewhere.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// at(name: string) { return `/proc/self/fd/${this.#open.fd}/${name}`; }
    /// ```
    pub fn at(
        &self,
        name: &str,
    ) -> PathBuf {
        return PathBuf::from(format!("/proc/self/fd/{}", self.open.as_raw_fd())).join(name);
    }

    /// What:
    /// The number that the folder has on its disk.
    /// Why:
    /// The installation writes it down.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get number(): number
    /// ```
    pub fn number(&self) -> u64 {
        return self.number;
    }
}

/// What:
/// The problem of a folder that cannot be opened.
/// Why:
/// It can happen in two places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cannotOpen = (path: string, cause: Error) => new FolderProblem(path, cause);
/// ```
fn cannot_open(
    path: &Path,
    cause: io::Error,
) -> FolderProblem {
    return FolderProblem::CannotOpen {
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
/// // the_folder_of_a_person.unit.test.ts
/// ```
#[cfg(test)]
#[path = "the_folder_of_a_person_tests.rs"]
mod tests;
