//! Moves a file into the system's trash and puts it back under its old name.
//!
//! - Linux and Windows:
//!   the `trash` crate,
//!   which lists the trash and restores from it.
//! - macOS:
//!   `NSFileManager`'s own call,
//!   which needs no permission and says where the file went.
//!   The Finder is never asked.
//!
//! Putting back never replaces a file that has taken the old name.
//! A failure is a kind,
//! not a sentence:
//! the program that uses this crate words it for its reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const trashed = moveToTrash(path);
//! putBack(trashed);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the formatting tools.
/// What:
///     `fmt` is the standard library's module for turning a value into text.
/// Why:
///     A failure must print in a log and travel as a standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every class can have toString().
/// ```
use std::fmt;
/// Import the borrowed path type.
/// What:
///     `Path` is a read-only path;
/// its sibling `PathBuf` owns one.
/// Why:
///     The functions only look at the path they are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` owns its bytes;
/// its sibling `Path` only borrows them.
/// Why:
///     A `Trashed` outlives the call that made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::PathBuf;

/// What:
///     `#[cfg(target_os = "macos")]` compiles the next line on macOS only;
///     `#[path]` names the file of the module `system`,
///     so each system's file answers to one name.
/// Why:
///     The two functions below call `system` without asking which system this is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as system from process.platform === 'darwin' ? './mac' : './other_systems';
/// ```
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod system;

/// The same module name for Linux and Windows.
#[cfg(not(target_os = "macos"))]
#[path = "other_systems.rs"]
mod system;

/// What:
///     `mod comparable_path;` adds the file `comparable_path.rs` to this package.
/// Why:
///     Only the listing of the trash compares old paths,
///     and macOS does not list it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as comparablePath from './comparable_path';
/// ```
#[cfg(not(target_os = "macos"))]
mod comparable_path;

/// Inside a Flatpak the move goes through the desktop's trash portal,
/// in `flatpak_trash.rs`.
#[cfg(target_os = "linux")]
mod flatpak_trash;

/// The second way into the trash inside a Flatpak,
/// for a file the portal does not take,
/// in `flatpak_home_trash.rs`.
#[cfg(target_os = "linux")]
mod flatpak_home_trash;

/// The way back from the trash inside a Flatpak,
/// which the portal does not offer,
/// in `flatpak_put_back.rs`.
#[cfg(target_os = "linux")]
mod flatpak_put_back;

/// What:
///     `pub struct Trashed` is a record with private fields that other code may hold.
///     `#[derive(Clone, Debug)]` writes "make a copy" and "print for a log" for it.
/// Why:
///     Putting back needs the old name,
///     and on macOS also the place in the trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Trashed = Readonly<{ original: string; place?: string }>;
/// ```
#[derive(Clone, Debug)]
pub struct Trashed {
    /// Where the file was.
    original: PathBuf,
    /// What puts it back;
    /// `None` when the file was moved and the system did not tell enough for a way back.
    /// `Option<Place>` is "a place or none".
    place: Option<Place>,
}

/// What:
///     `type Place = ..` is another name for a type,
///     chosen per system:
///     macOS keeps where the file went,
///     the other systems look it up in the trash's own list,
///     so there is nothing to keep (`()`).
/// Why:
///     One record serves every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = string | void;
/// ```
#[cfg(target_os = "macos")]
type Place = PathBuf;

/// On Linux inside a Flatpak it is the entry found in the person's trash;
/// `None` outside one,
/// where the trash's own list knows the place.
#[cfg(target_os = "linux")]
type Place = Option<flatpak_put_back::Entry>;

/// On the other systems the trash's own list knows the place.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
type Place = ();

/// What:
///     `impl Trashed { .. }` holds the methods of the record.
/// Why:
///     A caller looks a trashed file up by its old path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Trashed { get original(): string }
/// ```
impl Trashed {
    /// Where the file was before it was moved to the trash.
    /// `&self` borrows the record and `&Path` lends the field without copying it.
    pub fn original(&self) -> &Path {
        return &self.original;
    }

    /// What:
    ///     `pub fn without_a_way_back(original: PathBuf) -> Self` is the record of a file that was moved with no
    ///     place to take it from.
    ///     `Self` is this type;
    ///     `None` is the "there is none" case of `Option`.
    /// Why:
    ///     The move worked and must not be called a failure;
    ///     only putting back is missing.
    pub fn without_a_way_back(original: PathBuf) -> Self {
        return Self {
            original,
            place: None,
        };
    }

    /// The record of a file moved through the portal,
    /// with the trash entry that puts it back.
    /// `Some(Some(..))` is "there is a way back,
    /// and it is this entry".
    #[cfg(target_os = "linux")]
    pub(crate) fn with_an_entry(
        original: PathBuf,
        entry: flatpak_put_back::Entry,
    ) -> Self {
        return Self {
            original,
            place: Some(Some(entry)),
        };
    }

    /// Whether `put_back` has what it needs.
    /// `is_some()` is "there is a value".
    pub fn can_put_back(&self) -> bool {
        return self.place.is_some();
    }
}

/// What:
///     `pub enum MoveFailure` is a value that is exactly one of these cases;
///     `Other` carries the system's text.
/// Why:
///     The caller says something different for each,
///     and never shows the system's text to a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveFailure = 'gone' | 'not-allowed' | 'no-trash' | 'trash-full' | 'chosen-folder' | { other: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub enum MoveFailure {
    /// No file is at the path any more.
    Gone,
    /// The folder or the drive may not be changed.
    NotAllowed,
    /// The drive has no trash that can be used.
    NoTrash,
    /// There is no room left for the file in the trash:
    /// the drive is full or a quota is used up.
    TrashFull,
    /// A file of a folder chosen in the desktop's dialog on a system whose document portal
    /// does not say where the folder lies outside the sandbox.
    /// Neither the trash portal nor this package can move it to the trash.
    ChosenFolder,
    /// Anything else,
    /// with what the system said.
    Other(
        /// The system's own words,
        /// for a log.
        String,
    ),
}

/// What:
///     `pub enum PutBackFailure` is why a trashed file stayed where it is.
/// Why:
///     "Another file has the name" and "it left the trash" need different sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PutBackFailure = 'name-taken' | 'not-in-trash' | 'place-unknown' | 'trash-unreadable' | 'not-allowed' | { other: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub enum PutBackFailure {
    /// Something else has the old name now;
    /// it was left alone.
    NameTaken,
    /// The file is not in the trash any more.
    NotInTrash,
    /// The file was moved,
    /// and the system did not say where to.
    PlaceUnknown,
    /// The trash could not be listed.
    TrashUnreadable,
    /// The old folder,
    /// its drive or the trash may not be changed.
    NotAllowed,
    /// Anything else,
    /// with what the system said.
    Other(
        /// The system's own words,
        /// for a log.
        String,
    ),
}

/// What:
///     `impl fmt::Display for MoveFailure` is the text form of the failure;
///     `{self:?}` prints the derived debug form.
/// Why:
///     A standard error value must have a text form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string { return JSON.stringify(this); }
/// ```
impl fmt::Display for MoveFailure {
    /// What:
    ///     `&mut fmt::Formatter<'_>` is the text being written,
    ///     lent for changing;
    ///     `'_` is a lifetime the compiler works out.
    ///     `write!` appends to it and answers `fmt::Result`.
    /// Why:
    ///     Logs print this.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "not moved to the trash: {self:?}");
    }
}

/// The text form of a failure to put back.
impl fmt::Display for PutBackFailure {
    /// Writes the failure for a log.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "not put back from the trash: {self:?}");
    }
}

/// What:
///     `impl std::error::Error for .. {}` marks the type as an error value;
///     the empty braces take every default.
/// Why:
///     A caller can pass it on like any other error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MoveFailure extends Error {}
/// ```
impl std::error::Error for MoveFailure {}
/// A failure to put back is an error value too.
impl std::error::Error for PutBackFailure {}

/// What:
///     `pub fn move_to_trash(path: &Path) -> Result<Trashed, MoveFailure>` moves one file to the trash.
///     `Result` is "it worked,
///     here is the value" or "it failed,
///     here is why";
///     TS would throw instead.
/// Why:
///     The caller keeps the `Trashed` to put the file back later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveToTrash(path: string): Trashed
/// ```
pub fn move_to_trash(path: &Path) -> Result<Trashed, MoveFailure> {
    return system::move_to_trash(path);
}

/// What:
///     `pub fn put_back(trashed: &Trashed) -> Result<(), PutBackFailure>` moves the file back to its old name.
///     `()` is "nothing to hand back".
/// Why:
///     Undo.
///     A file that has the old name now is never replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putBack(trashed: Trashed): void
/// ```
pub fn put_back(trashed: &Trashed) -> Result<(), PutBackFailure> {
    // Refused before the system is asked. `Err(..)` is the failed case of `Result`.
    if !trashed.can_put_back() {
        return Err(PutBackFailure::PlaceUnknown);
    }
    return system::put_back(trashed);
}
