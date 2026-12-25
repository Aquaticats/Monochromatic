//! Closes every file this process holds open on a card or drive that is about to be taken away.
//! Android's volume service ends a process that still holds such a file,
//! and about two thirds of a second lie between its announcement and that.
//!
//! The files are found where the system lists them (`/proc/self/fd`),
//! so it does not matter who opened one:
//! the player,
//! the measuring,
//! a header read or a library of the platform.
//! None is closed outright,
//! because its owner would later close a number that by then names something else.
//! Each number is pointed at a stand-in that can neither be read nor written,
//! so its owner gets an error from then on and closes the stand-in in its own time.
//!
//! One window is left.
//! A number is looked at and then replaced,
//! and in between its owner may close it and the system may give the number to a file of somewhere else.
//! At worst that other file's number is replaced:
//! its next read or write fails.
//! The app's own records are then written again at the next flush,
//! having been kept in memory;
//! anything that does not try again reports that failure and nothing is damaged on a drive,
//! because the stand-in accepts no byte.

/// Import the standard library's file type and the builder that says how one is opened.
/// What:
///     `std::fs` is Rust's file module.
///     `File` is one open file and `OpenOptions` collects the choices for opening one.
/// Why:
///     The stand-in is a file opened with a flag that `File::open` cannot ask for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from "node:fs/promises";
/// ```
use std::fs::{
    File,
    OpenOptions,
};
/// Import the number of an open file and the way to read it from a `File`.
/// What:
///     `RawFd` is the plain integer the system knows an open file by,
///     and `AsRawFd` gives a `File` the method that answers it.
/// Why:
///     The list of open files is a list of those numbers,
/// and the system call takes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fileHandle.fd`
/// ```
use std::os::fd::{
    AsRawFd,
    RawFd,
};
/// Import the Unix-only options for opening a file.
/// What:
///     `OpenOptionsExt` adds `custom_flags` to `OpenOptions`.
/// Why:
///     The flag that makes the stand-in unreadable and unwritable exists only there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from "node:fs";
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// Import the two path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` one that owns its text,
/// like `str` and `String`.
/// Why:
///     Folders are compared part by part,
/// so `/storage/AB` is not taken for `/storage/ABCD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from "node:path";
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the handle of a started thread.
/// What:
///     `JoinHandle` is what starting a thread gives back;
/// joining it waits for the thread.
/// Why:
///     Each file is closed on a thread of its own,
/// and a test waits for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: the Promise a started task returns
/// ```
use std::thread::JoinHandle;

/// Where the system lists this process's open files,
/// one link per number.
const OPEN_FILES: &str = "/proc/self/fd";

/// What one pass over the open files did.
pub(crate) struct Closing {
    /// How many open files lay under the folders.
    pub(crate) files: usize,
    /// The threads that are closing them.
    /// The app never waits for them:
    /// closing a file of a drive that does not answer can take any time.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) threads: Vec<JoinHandle<()>>,
}

/// Points every open file under one of `roots` at the stand-in,
/// each on a thread of its own,
/// and returns at once.
pub(crate) fn close_files_under(roots: &[PathBuf]) -> Closing {
    let found = open_files_under(roots);
    // `Vec::with_capacity` makes an empty list with room for that many.
    let mut threads = Vec::with_capacity(found.len());
    for number in &found {
        // `*number` copies the integer out of the borrowed list; `to_vec` gives the thread its own copy of the
        // folders, because it can outlive this call.
        let (file_number, searched) = (*number, roots.to_vec());
        let spawned = std::thread::Builder::new()
            .name("close-volume-file".to_owned())
            // `move || ...` is an arrow function that takes what it uses with it.
            .spawn(move || return close_one(file_number, &searched));
        match spawned {
            Ok(thread) => threads.push(thread),
            Err(error) => tracing::warn!(cause = %error, file_number, "no thread to close a file of a leaving volume"),
        }
    }
    return Closing {
        files: found.len(),
        threads,
    };
}

/// The numbers of the open files that lie under one of `roots`.
fn open_files_under(roots: &[PathBuf]) -> Vec<RawFd> {
    // `let Ok(x) = ... else` takes the value out of a success and leaves on a failure.
    let Ok(entries) = std::fs::read_dir(OPEN_FILES) else {
        tracing::warn!("the open files could not be listed");
        return Vec::new();
    };
    let mut found = Vec::new();
    // `flatten` passes over entries that could not be read.
    for entry in entries.flatten() {
        // What:     `let ... else` leaves this entry when its name is not text; `parse` then reads the number.
        // Why:      `/proc/self/fd` names each open file by its number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = entry.name; if (!text) continue;
        // const number = Number.parseInt(text); if (Number.isNaN(number)) continue;
        // ```
        let name = entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        let Ok(number) = text.parse::<RawFd>() else {
            continue;
        };
        if lies_under(number, roots) {
            found.push(number);
        }
    }
    return found;
}

/// Whether the file open under `number` lies under one of `roots`.
pub(crate) fn lies_under(
    number: RawFd,
    roots: &[PathBuf],
) -> bool {
    // What:     `let ... else` leaves when the file has no target path; the loops then ask each root.
    // Why:      A closed file has no target, so its number lies under none of the roots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = targetOf(number); if (!target) return false;
    // return roots.some((root) => isOnVolume(target, root));
    // ```
    let Some(target) = target_of(number) else {
        return false;
    };
    for root in roots {
        if is_on_volume(&target, root) {
            return true;
        }
    }
    return false;
}

/// Whether `target` is a file of the volume mounted at `root`.
/// Android shows one card under more than one path:
/// the system listed a file of the app as `/mnt/user/0/<name>/…` while others stood under `/storage/<name>/…`.
/// So for a root under `/storage`,
/// any path under `/mnt` with a part of the volume's name counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOnVolume(target: string, root: string): boolean
/// ```
pub(crate) fn is_on_volume(
    target: &Path,
    root: &Path,
) -> bool {
    if target.starts_with(root) {
        return true;
    }
    // `file_name` is the last part of the path; a root ending in `..` has none.
    let Some(name) = root.file_name() else {
        return false;
    };
    if root.parent() != Some(Path::new("/storage")) || !target.starts_with("/mnt") {
        return false;
    }
    // What:     `for` visits each part of the path and answers true when one is the volume's name.
    // Why:      The system's `/mnt/user/0/<name>` path holds the same volume name as `/storage/<name>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of pathParts(target)) if (part === name) return true;
    // return false;
    // ```
    for part in target.components() {
        if part.as_os_str() == name {
            return true;
        }
    }
    return false;
}

/// The path the system gives for the file open under `number`;
/// nothing when the number is not open.
pub(crate) fn target_of(number: RawFd) -> Option<PathBuf> {
    // `.ok()` turns "value or error" into "value or nothing".
    return std::fs::read_link(Path::new(OPEN_FILES).join(number.to_string())).ok();
}

/// Points `number` at a new stand-in,
/// unless it has stopped naming a file under `roots` meanwhile.
fn close_one(
    number: RawFd,
    roots: &[PathBuf],
) {
    // `O_PATH` opens a name only: reading, writing and syncing through it fail.
    // A stand-in that could be read would look like the end of the track, and one that could be written would
    // swallow a half-written record that is then renamed over the whole one.
    let opened: std::io::Result<File> =
        OpenOptions::new().read(true).custom_flags(libc::O_PATH).open("/dev/null");
    let stand_in = match opened {
        Ok(stand_in) => stand_in,
        Err(error) => {
            tracing::warn!(cause = %error, number, "no stand-in for a file of a leaving volume");
            return;
        }
    };
    // Looked at again right before: the owner may have closed it, and the number may name something else now.
    if !lies_under(number, roots) {
        return;
    }
    // SAFETY: `dup2` takes two integers and touches no memory of this program; the first is open for this whole call.
    // It replaces what `number` names in one step, so the number is never free for somebody else in between.
    // `dup2` and not `dup3`: the locked `libc` declares no `dup3` for Android.
    let answer = unsafe { libc::dup2(stand_in.as_raw_fd(), number) };
    if answer < 0 {
        tracing::warn!(cause = %std::io::Error::last_os_error(), number, "a file of a leaving volume stays open");
        return;
    }
    // `dup2` leaves the number open across a program start, which the file it replaces was not.
    // SAFETY: as above, two integers and no memory of this program.
    unsafe { libc::fcntl(number, libc::F_SETFD, libc::FD_CLOEXEC) };
}

/// Tests with real files and the real decoder.
#[cfg(test)]
#[path = "files_on_a_leaving_volume_tests.rs"]
mod tests;
