//! Puts a file into the person's own trash by the freedesktop.org trash specification,
//! inside a Flatpak.
//!
//! This is the second way,
//! for a file the portal does not take:
//! one of a folder the person chose in the system's dialog,
//! which the sandbox sees below the document portal,
//! or one a permission of the Flatpak shows at the path it has outside
//! (the Music folder,
//! which xdg-desktop-portal 1.20.4 refuses).
//! The order is the note first (`info/<name>.trashinfo`,
//! made only when the name is free),
//! then the file under a temporary name in `files/`,
//! then its name there,
//! and only then the original is removed.
//! Whatever fails leaves the original where it was,
//! and what was made is removed again.

/// Imports the text type of a file name as the system stores it.
/// What:
///     `OsString` owns a name that need not be valid UTF-8;
/// its sibling `String` must be.
/// Why:
///     A name in the trash is made from the file's name,
/// which is bytes on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsString;
/// Imports the open file type.
/// What:
///     `File` is an open file;
/// it closes when the value goes away.
/// Why:
///     The file is copied from one open file to another and forced to the drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Imports the way to write into an open file.
/// What:
///     The trait `Write` gives a file its `write_all`.
/// Why:
///     The note is written through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fileHandle.writeFile
/// ```
use std::io::Write;
/// Imports the raw bytes of a name.
/// What:
///     `OsStrExt` lends a name's bytes;
/// `OsStringExt` makes a name from bytes.
/// Why:
///     Paths are written into the note byte by byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from(name)
/// ```
use std::os::unix::ffi::OsStrExt;
/// Imports the way back from bytes to a name,
/// the sibling of `OsStrExt`.
use std::os::unix::ffi::OsStringExt;
/// Imports the Unix permission bits for a new file.
/// What:
///     `OpenOptionsExt` adds `mode` and `custom_flags` to the options of opening a file.
/// Why:
///     The trash is the person's alone,
/// and a symbolic link must not be followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:fs';
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// Imports the borrowed path type.
use std::path::Path;
/// Imports the owned path type.
/// What:
///     `PathBuf` owns its bytes;
/// `Path` borrows them.
/// Why:
///     What was made is remembered so that it can be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::PathBuf;

/// Imports why a move failed,
/// declared in `lib.rs`.
use crate::MoveFailure;
/// Imports the record of an entry and the rename that replaces nothing,
/// this crate's `flatpak_put_back.rs`.
use crate::flatpak_put_back;

/// What:
///     The name of the extended attribute (a named note the file system keeps beside a file) in which the document
///     portal says where a file really is.
///     `&std::ffi::CStr` is fixed text ending in a zero byte;
///     `c"..."` makes one.
/// Why:
///     The note in the trash needs the path outside the sandbox.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_PATH_ATTRIBUTE = 'user.document-portal.host-path';
/// ```
pub(crate) const HOST_PATH_ATTRIBUTE: &std::ffi::CStr = c"user.document-portal.host-path";

/// Whether `path` lies below the folder where the document portal lends a folder chosen in the desktop's dialog.
/// What:
///     The portal shows the folder at `/run/flatpak/doc` inside a Flatpak,
///     and at `$XDG_RUNTIME_DIR/doc` when the runtime folder is the path's parent.
/// Why:
///     Only a file of such a folder can be missing the host path note the second way needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesBelowDocumentPortal = (path: string, runtimeDir?: string): boolean => {
///   const flatpakDoc = '/run/flatpak/doc';
///   if (path.startsWith(flatpakDoc + '/')) return true;
///   if (runtimeDir === undefined) return false;
///   const doc = join(runtimeDir, 'doc');
///   return path.startsWith(doc + '/');
/// };
/// ```
pub(crate) fn lies_below_document_portal(path: &Path) -> bool {
    // What:     `/run/flatpak/doc` is the document portal's mount inside a Flatpak.
    // Why:      A chosen folder's songs appear there, below the portal's own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inFlatpak = path.startsWith('/run/flatpak/doc/');
    // ```
    let in_flatpak: bool = path.starts_with("/run/flatpak/doc")
        && path != Path::new("/run/flatpak/doc");
    if in_flatpak {
        return true;
    }
    // What:     `var_os` reads one variable; `let Some(..) = .. else` leaves when it is absent.
    // Why:      The runtime folder names the other place a document portal mount can be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtimeDir = process.env.XDG_RUNTIME_DIR;
    // if (runtimeDir === undefined) return false;
    // ```
    let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") else {
        return false;
    };
    // What:     `join` appends `doc` as one path part; `starts_with` compares whole parts.
    // Why:      `documents` and `doc-other` are different folders, and `doc` itself is not below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const doc = join(runtimeDir, 'doc');
    // return path.startsWith(doc + '/');
    // ```
    let doc: PathBuf = PathBuf::from(runtime).join("doc");
    return path.starts_with(&doc) && path != doc;
}

/// Where the file at `path` really is,
/// when it lies below the document portal;
/// none elsewhere.
pub(crate) fn host_path(path: &Path) -> Option<PathBuf> {
    // `?` ends with "none" for a path holding a zero byte.
    let text = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // What:     `unsafe` marks a C call the compiler cannot check. A null buffer of length 0 asks only for the
    //           length; `std::ptr::null_mut()` is C's "no address".
    // Why:      The value has no fixed length. Sound: both texts end in a zero byte and outlive the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = getxattrLength(path, HOST_PATH_ATTRIBUTE);
    // ```
    let length = unsafe {
        libc::getxattr(
            text.as_ptr(),
            HOST_PATH_ATTRIBUTE.as_ptr(),
            std::ptr::null_mut(),
            0,
        )
    };
    // `try_from` fails for the -1 that means "no such attribute".
    let size = usize::try_from(length).ok()?;
    // `vec![0_u8; size]` is a run of `size` zero bytes.
    let mut value = vec![0_u8; size];
    // `as_mut_ptr().cast()` hands C the run's address. Sound: it holds `size` bytes.
    let read = unsafe {
        libc::getxattr(
            text.as_ptr(),
            HOST_PATH_ATTRIBUTE.as_ptr(),
            value.as_mut_ptr().cast(),
            size,
        )
    };
    value.truncate(usize::try_from(read).ok()?);
    if value.is_empty() {
        return None;
    }
    // `from_vec` takes the bytes as a name, whatever they are.
    return Some(PathBuf::from(OsString::from_vec(value)));
}

/// Whether `trash`,
/// a folder or a file,
/// is one the person keeps,
/// not one of the sandbox's own.
/// A sandbox may write anywhere in its home,
/// and all of it is gone when the program ends unless a folder of the person's was given:
/// then that folder is another file system than the sandbox's root.
pub(crate) fn is_the_persons(
    trash: &Path,
    sandbox_root: &Path,
) -> bool {
    // `dev()` is the number of the file system a file is on.
    let (Ok(there), Ok(own)) = (std::fs::metadata(trash), std::fs::metadata(sandbox_root)) else {
        return false;
    };
    return std::os::unix::fs::MetadataExt::dev(&there)
        != std::os::unix::fs::MetadataExt::dev(&own);
}

/// What:
///     Folders where a sandbox shows something other than the person's system does under the same name:
///     its own files and temporary files,
///     the program's and the runtime's,
///     and the sockets and document folders below `/run`.
///     `&[&str]` is a fixed list of fixed texts;
///     `Vec<String>` would be a list built while the program runs,
///     which nothing here needs.
/// Why:
///     A note that records such a path would name a place where the file never was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_ONLY: readonly string[] = ['/app', '/etc', /* ... */];
/// ```
const SANDBOX_ONLY: &[&str] = &["/app", "/etc", "/run", "/tmp", "/usr", "/var"];

/// The folders below one of `SANDBOX_ONLY` that are the person's after all,
/// under the same name in and outside:
/// removable drives,
/// and the home and mount folders of systems whose `/home` and `/mnt` are links into `/var`
/// (Fedora Silverblue).
const SHARED_BELOW_THEM: &[&str] = &[
    "/run/media",
    "/var/home",
    "/var/media",
    "/var/mnt",
    "/var/run/media",
];

/// Whether `path` starts with one of the folders of `folders`.
/// `starts_with` on a path compares whole names,
/// so `/runner` does not start with `/run`.
fn lies_below_any(
    path: &Path,
    folders: &[&str],
) -> bool {
    for folder in folders {
        if path.starts_with(folder) {
            return true;
        }
    }
    return false;
}

/// Whether a file at `path`,
/// which holds no link,
/// has this very path outside the sandbox too.
pub(crate) fn has_the_same_path_outside(path: &Path) -> bool {
    let shadowed = lies_below_any(path, SANDBOX_ONLY);
    let shared = lies_below_any(path, SHARED_BELOW_THEM);
    return shared || !shadowed;
}

/// Where a file a permission shows really is:
/// its own path with no link in it;
/// none when that is not a path of the person's system.
/// A file on the sandbox's own file system is in no folder of the person's.
pub(crate) fn path_outside(
    path: &Path,
    sandbox_root: &Path,
) -> Option<PathBuf> {
    // What:     `canonicalize` follows every link and answers the one real path; `ok()?` ends with "none" when the
    //           system cannot.
    // Why:      A link is followed outside the sandbox from where the note says, so the note records the real path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = await fs.realpath(path);
    // ```
    let real = std::fs::canonicalize(path).ok()?;
    if !has_the_same_path_outside(&real) || !is_the_persons(&real, sandbox_root) {
        return None;
    }
    // `Some(..)`: here is the path.
    return Some(real);
}

/// Why writing into the trash failed.
/// A full drive and a used-up quota are the reasons a person can mend.
/// `std::io::Error` is the standard library's system error.
pub(crate) fn trash_failure(problem: std::io::Error) -> MoveFailure {
    // `match` picks by the kind of refusal; `|` is "or".
    return match problem.kind() {
        std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => {
            MoveFailure::TrashFull
        }
        // `format!` builds text; `{problem}` puts the error into it.
        _ => MoveFailure::Other(format!(
            "the file could not be written into the trash: {problem}"
        )),
    };
}

/// Writes `path` as the note wants it:
/// every byte but letters,
/// digits,
/// `-_.~` and `/` as `%XX`.
/// `String` is owned text.
fn percent_encoded(path: &Path) -> String {
    let mut text = String::new();
    // `bytes` is the path's raw run of bytes; `&byte` in the loop copies each one out.
    for &byte in path.as_os_str().as_bytes() {
        // `b'-'` is the byte of a character; `matches!` asks whether it is one of the list.
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/') {
            text.push(char::from(byte));
        } else {
            // `{byte:02X}` is two capital hexadecimal digits.
            text.push_str(&format!("%{byte:02X}"));
        }
    }
    return text;
}

/// The time now where the person is,
/// as `DeletionDate=` takes it;
/// none when the system cannot say.
fn local_time_now() -> Option<String> {
    // What:     `time(null)` is the seconds since 1970; `localtime_r` splits them into the local calendar.
    //           `zeroed` makes an all-zero record for it to fill, which is a valid `tm`.
    // Why:      The specification asks for local time, which the standard library does not know.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = new Date();
    // ```
    let seconds = unsafe { libc::time(std::ptr::null_mut()) };
    let mut parts: libc::tm = unsafe { std::mem::zeroed() };
    // `&raw` and `&raw mut` hand C the addresses of the two values. Sound: both live past the call.
    if unsafe { libc::localtime_r(&raw const seconds, &raw mut parts) }.is_null() {
        return None;
    }
    // `{:02}` pads to two digits.
    return Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        parts.tm_year + 1900,
        parts.tm_mon + 1,
        parts.tm_mday,
        parts.tm_hour,
        parts.tm_min,
        parts.tm_sec
    ));
}

/// The `number`th name to try for a file called `name`,
/// with at most `cut` bytes left off the end of its stem.
/// The first is the name itself;
/// later ones carry the number before the extension,
/// as `a.2.flac`.
fn candidate(
    name: &[u8],
    number: u32,
    cut: usize,
) -> OsString {
    // `rposition` finds the last dot; a name starting with its only dot has no extension.
    let dot = match name.iter().rposition(is_a_dot) {
        Some(at) if at > 0 => at,
        _ => name.len(),
    };
    // `saturating_sub` stops at 0 instead of going below it.
    let mut bytes = name[..dot.saturating_sub(cut)].to_vec();
    if number > 1 {
        bytes.extend_from_slice(format!(".{number}").as_bytes());
    }
    bytes.extend_from_slice(&name[dot..]);
    return OsString::from_vec(bytes);
}

/// Whether the byte is a dot.
fn is_a_dot(byte: &u8) -> bool {
    return *byte == b'.';
}

/// Makes the note of a name that is free in both folders,
/// and answers the name,
/// the note's path and the open note.
/// `(OsString, PathBuf, File)` is a group of three values.
fn reserve(
    trash: &Path,
    name: &[u8],
) -> std::io::Result<(OsString, PathBuf, File)> {
    let mut number = 1_u32;
    let mut cut = 0_usize;
    // `loop` runs until a `return`.
    loop {
        let chosen = candidate(name, number, cut);
        let mut note_name = chosen.clone();
        // `push` adds to the end of the name.
        note_name.push(".trashinfo");
        let note_path = trash.join("info").join(&note_name);
        // `create_new` is `O_EXCL`: it fails when the name is taken, so two programs never share a note.
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&note_path)
        {
            // `symlink_metadata` succeeding means a file without a note already has the name.
            Ok(note) => {
                if std::fs::symlink_metadata(trash.join("files").join(&chosen)).is_err() {
                    return Ok((chosen, note_path, note));
                }
                std::fs::remove_file(&note_path)?;
                number += 1;
            }
            Err(problem) if problem.kind() == std::io::ErrorKind::AlreadyExists => number += 1,
            // The system says when a name is too long, so no length is written here; the stem loses a byte.
            Err(problem)
                if problem.kind() == std::io::ErrorKind::InvalidFilename && cut < name.len() =>
            {
                cut += 1
            }
            Err(problem) => return Err(problem),
        }
    }
}

/// Copies `source` into the new file `partial` and makes it safe to be the only copy.
fn copy_whole(
    source: &mut File,
    partial: &Path,
) -> std::io::Result<()> {
    let mut copy = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(partial)?;
    // `io::copy` answers how many bytes it moved.
    let written = std::io::copy(source, &mut copy)?;
    // Asked again after the copy, so a file that changed meanwhile is noticed.
    let facts = source.metadata()?;
    if written != facts.len() {
        return Err(std::io::Error::other(
            "the copy and the file differ in size",
        ));
    }
    copy.set_permissions(facts.permissions())?;
    // `FileTimes` collects the dates to set.
    copy.set_times(
        std::fs::FileTimes::new()
            .set_modified(facts.modified()?)
            .set_accessed(facts.accessed()?),
    )?;
    // Kept (FSY): this copy is about to be the only one, and the original is removed next.
    return copy.sync_all();
}

/// Writes the note and the copy.
/// Every path made is added to `made`,
/// so the caller can remove it.
fn write_entry(
    trash: &Path,
    source: &mut File,
    name: &[u8],
    host: &Path,
    made: &mut Vec<PathBuf>,
) -> std::io::Result<(PathBuf, PathBuf)> {
    // `DirBuilder` makes folders with permissions of one's choice; `recursive` accepts ones that are there.
    let mut builder = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.recursive(true);
    builder.create(trash.join("files"))?;
    builder.create(trash.join("info"))?;
    let (chosen, note_path, mut note) = reserve(trash, name)?;
    made.push(note_path.clone());
    // `unwrap_or_default` gives an empty date when the system cannot say; the entry is still a good one.
    let date = local_time_now().unwrap_or_default();
    note.write_all(
        format!(
            "[Trash Info]\nPath={}\nDeletionDate={date}\n",
            percent_encoded(host)
        )
        .as_bytes(),
    )?;
    // Kept (FSY): without the note on the drive the only copy would be one nothing can put back.
    note.sync_all()?;
    // A short hidden name of its own: `std::process::id()` tells two programs apart.
    let partial = trash
        .join("files")
        .join(format!(".partial-{}", std::process::id()));
    // A leftover of the same number from a program that was killed holds nothing anybody waits for.
    if std::fs::remove_file(&partial).is_ok() {
        tracing::info!("removed an unfinished copy left in the trash");
    }
    made.push(partial.clone());
    copy_whole(source, &partial)?;
    let file = trash.join("files").join(chosen);
    flatpak_put_back::name_without_replacing(&partial, &file)?;
    made.push(file.clone());
    // Kept (FSY): the names are what a power loss would take, and the original is removed next.
    File::open(trash.join("files"))?.sync_all()?;
    File::open(trash.join("info"))?.sync_all()?;
    return Ok((file, note_path));
}

/// Removes what `write_entry` made,
/// newest first.
/// A path that is gone already is as wished.
fn take_back(made: &[PathBuf]) {
    // `rev()` walks the list from its end.
    for path in made.iter().rev() {
        if let Err(problem) = std::fs::remove_file(path)
            && problem.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(%problem, path = %path.display(), "an unfinished part of a trash entry stays");
        }
    }
}

/// Moves `path`,
/// which is `host` outside the sandbox,
/// into the trash folder `trash`.
pub(crate) fn move_into(
    trash: &Path,
    path: &Path,
    host: &Path,
) -> Result<flatpak_put_back::Entry, MoveFailure> {
    // `file_name` is "a name or none"; `let .. else` leaves early on "none".
    let Some(name) = host.file_name() else {
        return Err(MoveFailure::Other(
            "the file's path outside the sandbox names no file".to_string(),
        ));
    };
    // `O_NOFOLLOW` refuses a symbolic link.
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path);
    let mut source = match opened {
        Ok(source) => source,
        Err(problem) => {
            return Err(MoveFailure::Other(format!(
                "the file could not be read: {problem}"
            )));
        }
    };
    // `Vec::new()` is an empty list, filled by `write_entry`.
    let mut made = Vec::new();
    let written = write_entry(trash, &mut source, name.as_bytes(), host, &mut made);
    let (file, note) = match written {
        Ok(paths) => paths,
        Err(problem) => {
            take_back(&made);
            return Err(trash_failure(problem));
        }
    };
    // The entry is described before the original goes, so nothing can fail between the two that would lose it.
    let Some(entry) = flatpak_put_back::Entry::of(file, note) else {
        take_back(&made);
        return Err(MoveFailure::Other(
            "the copy in the trash could not be looked at".to_string(),
        ));
    };
    if let Err(problem) = std::fs::remove_file(path) {
        take_back(&made);
        return Err(match problem.kind() {
            std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::ReadOnlyFilesystem => {
                MoveFailure::NotAllowed
            }
            _ => MoveFailure::Other(format!(
                "the file is in no trash and could not be removed: {problem}"
            )),
        });
    }
    return Ok(entry);
}
