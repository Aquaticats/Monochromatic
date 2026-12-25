//! The way back from the trash inside a Flatpak.
//!
//! The portal has none,
//! so this reads the person's trash folder (the freedesktop.org layout:
//! `files/<name>` and `info/<name>.trashinfo`),
//! which needs the permission `xdg-data/Trash` and nothing more.
//! The entry is the one that was not there before the move,
//! records the file's name,
//! and holds a file of the same size and date.
//! A file of another drive goes to that drive's trash,
//! which the sandbox cannot read:
//! no entry is found.

/// Imports the set of names the trash had before the move.
use std::collections::HashSet;
/// Imports the text type of a file name as the system stores it.
use std::ffi::OsString;
/// Imports the open file type.
/// What:
///     `File` is an open file.
/// Why:
///     The bytes are copied from one open file to another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Imports the facts of a file:
/// size,
/// date,
/// permissions.
/// What:
///     `Metadata` is what the system says about a file without reading it.
/// Why:
///     Size and date tell the entry of this file from another of the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stats } from 'node:fs';
/// ```
use std::fs::Metadata;
/// Imports the Unix bytes of a name.
/// What:
///     `OsStrExt` lends the raw bytes of a file name.
/// Why:
///     The trash records the old path with its bytes written as `%XX`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from(name)
/// ```
use std::os::unix::ffi::OsStrExt;
/// Imports the borrowed path type.
use std::path::Path;
/// Imports the owned path type.
/// What:
///     `PathBuf` owns its bytes;
/// `Path` borrows them.
/// Why:
///     An entry is kept until Undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::PathBuf;
/// Imports the moment of a file's last change.
/// What:
///     `SystemTime` is a point in time.
/// Why:
///     The file gets its own date back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Date.
/// ```
use std::time::SystemTime;

/// Imports why putting back failed,
/// declared in `lib.rs`.
use crate::PutBackFailure;

/// What:
///     A record of one entry of the trash;
///     `#[derive(..)]` writes "copy it" and "print it" for it.
/// Why:
///     Undo takes exactly this entry,
///     and only while it is still the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = Readonly<{ file: string; info: string; size: number; modified: Date }>;
/// ```
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    /// The trashed file.
    file: PathBuf,
    /// The note beside it that says where it came from.
    info: PathBuf,
    /// Its length in bytes;
    /// `u64` is an unsigned 64-bit number,
    /// the type file lengths have.
    size: u64,
    /// When its content last changed.
    modified: SystemTime,
}

/// The names in the trash's `info` folder;
/// none when the folder cannot be read.
/// A folder that is not there yet holds no names.
pub(crate) fn entry_names(trash: &Path) -> Option<HashSet<OsString>> {
    // `join` adds one name to a path; `read_dir` lists a folder.
    let listing = match std::fs::read_dir(trash.join("info")) {
        Ok(listing) => listing,
        // `Some(..)`: an empty set, not "cannot be read".
        Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => {
            return Some(HashSet::new());
        }
        Err(problem) => {
            tracing::warn!(%problem, "the trash cannot be read, so nothing can be put back");
            return None;
        }
    };
    let mut names = HashSet::new();
    // `flatten` skips the items that failed.
    for item in listing.flatten() {
        names.insert(item.file_name());
    }
    return Some(names);
}

/// The byte `%XX` at the start of `text` stands for;
/// none when it does not start with one.
/// `&[u8]` lends a run of bytes.
fn escaped_byte(text: &[u8]) -> Option<u8> {
    // `get` answers "none" past the end; `?` ends the function with "none".
    let digits = text.get(1..3)?;
    if text[0] != b'%' {
        return None;
    }
    // `ok()` turns "worked or failed" into "some or none"; `16` reads the digits as hexadecimal.
    return u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok();
}

/// Whether the byte ends a line.
fn is_a_newline(byte: &u8) -> bool {
    // `*` reads the byte behind the reference; `b'\n'` is the newline's byte.
    return *byte == b'\n';
}

/// Whether the byte parts two names of a path.
fn is_a_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///     Turns `%20` and its like back into bytes.
///     `&[u8]` lends a run of bytes;
///     `Vec<u8>` owns one.
/// Why:
///     A name may hold any byte,
///     so the result is bytes and not text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decoded = decodeURIComponent(text);
/// ```
fn percent_decoded(text: &[u8]) -> Vec<u8> {
    // `Vec::with_capacity` is an empty list with room made ahead.
    let mut bytes = Vec::with_capacity(text.len());
    let mut at = 0;
    while at < text.len() {
        let escaped = escaped_byte(&text[at..]);
        if let Some(byte) = escaped {
            bytes.push(byte);
            at += 3;
        } else {
            bytes.push(text[at]);
            at += 1;
        }
    }
    return bytes;
}

/// Whether the note's `Path=` line ends in the name of `original`.
fn records_the_name_of(
    note: &[u8],
    original: &Path,
) -> bool {
    let Some(name) = original.file_name() else {
        return false;
    };
    // `split` cuts at each newline byte.
    for line in note.split(is_a_newline) {
        // `strip_prefix` answers the rest of the line, or "none" for another line.
        let Some(recorded) = line.strip_prefix(b"Path=") else {
            continue;
        };
        let decoded = percent_decoded(recorded);
        // `rsplit` cuts from the end; its first piece is the last name of the path.
        if decoded.rsplit(is_a_slash).next() == Some(name.as_bytes()) {
            return true;
        }
    }
    return false;
}

/// The entry that appeared since `before` and holds the file `facts` describes.
pub(crate) fn find_new_entry(
    trash: &Path,
    before: &HashSet<OsString>,
    original: &Path,
    facts: &Metadata,
) -> Option<Entry> {
    // `?` answers "none" when the system does not say the date.
    let modified = facts.modified().ok()?;
    for name in entry_names(trash)? {
        if before.contains(&name) {
            continue;
        }
        // `as_bytes` lends the raw name; only notes end in `.trashinfo`.
        let Some(stem) = name.as_bytes().strip_suffix(b".trashinfo") else {
            continue;
        };
        let info = trash.join("info").join(&name);
        // `OsStr::from_bytes` reads the bytes as a name again.
        let file = trash.join("files").join(std::ffi::OsStr::from_bytes(stem));
        let Ok(note) = std::fs::read(&info) else {
            continue;
        };
        let entry = Entry {
            file,
            info,
            size: facts.len(),
            modified,
        };
        if records_the_name_of(&note, original) && entry.still_holds_its_file() {
            return Some(entry);
        }
    }
    tracing::info!(path = %original.display(), "the portal's entry is not in the trash this program can read");
    return None;
}

/// What:
///     `impl` holds the methods of the record.
/// Why:
///     The check is needed when the entry is found and again at Undo,
///     when the trash may have been emptied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Entry { stillHoldsItsFile(): boolean }
/// ```
impl Entry {
    /// The entry of the file at `file` with the note at `info`,
    /// as it is now;
    /// none when the file cannot be asked.
    pub(crate) fn of(
        file: PathBuf,
        info: PathBuf,
    ) -> Option<Self> {
        // `?` ends with "none"; `ok()` turns "worked or failed" into "some or none".
        let facts = std::fs::symlink_metadata(&file).ok()?;
        let modified = facts.modified().ok()?;
        // `Some(Self {..})`: here is the record.
        return Some(Self {
            file,
            info,
            size: facts.len(),
            modified,
        });
    }

    /// Whether the entry's file is there with the size and date it was trashed with.
    fn still_holds_its_file(&self) -> bool {
        let Ok(facts) = std::fs::symlink_metadata(&self.file) else {
            return false;
        };
        // `.ok()` turns "worked or failed" into "some or none".
        return facts.len() == self.size && facts.modified().ok() == Some(self.modified);
    }
}

/// Which failure a refusal of the system is.
fn refusal(problem: std::io::Error) -> PutBackFailure {
    // `match` picks by the kind of refusal; `|` is "or".
    return match problem.kind() {
        std::io::ErrorKind::AlreadyExists => PutBackFailure::NameTaken,
        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::ReadOnlyFilesystem => {
            PutBackFailure::NotAllowed
        }
        // `to_string` turns the error into text for the log.
        _ => PutBackFailure::Other(problem.to_string()),
    };
}

/// Fills the new file `copy` with the content,
/// permissions and date of `from`.
/// `std::io::Result<()>` is "done" or the system's error.
fn fill(
    from: &Path,
    copy: &mut File,
) -> std::io::Result<()> {
    let mut source = File::open(from)?;
    let facts = source.metadata()?;
    // `io::copy` between two files asks the system to copy, which shares the blocks where the drive can.
    std::io::copy(&mut source, copy)?;
    copy.set_permissions(facts.permissions())?;
    // `FileTimes` collects the dates to set.
    copy.set_times(
        std::fs::FileTimes::new()
            .set_modified(facts.modified()?)
            .set_accessed(facts.accessed()?),
    )?;
    // Kept: the trashed file is removed next, so a power loss before this reached the drive would lose both.
    return copy.sync_all();
}

/// What:
///     Gives `temporary` the name `original` only when nothing has it.
///     `renameat2` with `RENAME_NOREPLACE` is the system's own "rename,
///     never over another file".
/// Why:
///     A file that has taken the old name is never replaced.
///     Where the drive has no such rename (NFS),
///     an empty file is made under the name first,
///     which fails when it is taken,
///     and the copy is renamed over that empty file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renameNoReplace(temporary, original);
/// ```
pub(crate) fn name_without_replacing(
    temporary: &Path,
    original: &Path,
) -> std::io::Result<()> {
    // `CString` is text ending in a zero byte, which C functions take.
    let from = std::ffi::CString::new(temporary.as_os_str().as_bytes())?;
    let to = std::ffi::CString::new(original.as_os_str().as_bytes())?;
    // `unsafe` marks a call the compiler cannot check. Sound: both texts live past the call and end in zero.
    // `AT_FDCWD` says the paths are ordinary ones.
    let done = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if done == 0 {
        return Ok(());
    }
    let problem = std::io::Error::last_os_error();
    // `raw_os_error` is the system's error number; these three say "this drive has no such rename".
    if matches!(
        problem.raw_os_error(),
        Some(libc::EINVAL | libc::ENOSYS | libc::EOPNOTSUPP)
    ) {
        return name_over_a_placeholder(temporary, original);
    }
    return Err(problem);
}

/// The way of `name_without_replacing` on a drive with no such rename.
pub(crate) fn name_over_a_placeholder(
    temporary: &Path,
    original: &Path,
) -> std::io::Result<()> {
    // `create_new` fails when the name is taken.
    File::create_new(original)?;
    let renamed = std::fs::rename(temporary, original);
    // The empty file is ours, so it goes when the rename did not take its place.
    if renamed.is_err()
        && let Err(left) = std::fs::remove_file(original)
    {
        tracing::warn!(%left, path = %original.display(), "an empty file stays under the old name");
    }
    return renamed;
}

/// Fills `copy`,
/// the file at `temporary`,
/// from `from` and then gives it the name `original`.
fn copy_and_name(
    from: &Path,
    copy: &mut File,
    temporary: &Path,
    original: &Path,
) -> std::io::Result<()> {
    // `?` ends here with the error, so a copy that failed is never named.
    fill(from, copy)?;
    return name_without_replacing(temporary, original);
}

/// Copies the entry's file back to `original` and takes the entry out of the trash.
/// A rename is refused between two folders a sandbox is given separately,
/// so it is a copy.
pub(crate) fn put_back(
    entry: &Entry,
    original: &Path,
) -> Result<(), PutBackFailure> {
    if !entry.still_holds_its_file() {
        return Err(PutBackFailure::NotInTrash);
    }
    // Looked at first so that nothing is copied for a taken name; the rename below is what guarantees it.
    if std::fs::symlink_metadata(original).is_ok() {
        return Err(PutBackFailure::NameTaken);
    }
    // `let .. else` leaves early when there is no folder.
    let Some(folder) = original.parent() else {
        return Err(PutBackFailure::Other(
            "the old path names no file".to_string(),
        ));
    };
    // `map_err` words the failure; `?` passes it up. The old folder is made again when it is gone.
    std::fs::create_dir_all(folder).map_err(refusal)?;
    // The copy is made under a hidden name of its own, so the old name never holds half a file. The name is short,
    // whatever the file is called: a long name with more added to it is refused.
    let temporary = folder.join(format!(".putting-back-{}", std::process::id()));
    let mut copy = File::create_new(&temporary).map_err(refusal)?;
    let named = copy_and_name(&entry.file, &mut copy, &temporary, original);
    if let Err(problem) = named {
        if let Err(left) = std::fs::remove_file(&temporary) {
            tracing::warn!(%left, path = %temporary.display(), "the unfinished copy stays");
        }
        return Err(refusal(problem));
    }
    // The file is back. What stays in the trash after a failure here is a second copy, not a loss.
    // `[a, b]` is a list of two; the file goes first, as a note without a file is what trash viewers skip.
    for gone in [&entry.file, &entry.info] {
        if let Err(problem) = std::fs::remove_file(gone) {
            tracing::warn!(%problem, path = %gone.display(), "the file is back, its trash entry stays");
        }
    }
    return Ok(());
}
