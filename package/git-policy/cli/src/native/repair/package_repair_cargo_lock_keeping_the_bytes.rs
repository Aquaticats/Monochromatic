//! What:
//!  Keeping the bytes a clean displaced,
//! and staging the checked-out lock beside them:
//! the copy that survives the clean under the worktree's Git directory,
//! and the file a step takes the checked-out bytes from when it puts them back.
//! Why:
//!   A comparison of the lock with the snapshot cannot say who wrote it,
//! so the bytes that stand there when the clean ends are kept whole before anything replaces them,
//! and the checked-out bytes are staged in the same directory,
//! outside the worktree,
//! so the checked-out tree never shows them.
//! Both are written through a staging name and published whole,
//!  so a power cut leaves one of the two files whole or neither of them there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const keepTheBytes = (keptIn: string, lock: string, bytes: Uint8Array) => string;
//! const stageTheCheckout = (directory: string, lock: string, checkout: Uint8Array) => string;
//! ```

use crate::foundation::a_record_made_durable_with_a_sync::sync_directory;
/// Import exclusive,
/// synced,
/// private files and directories,
/// and the mode a private file is made with.
use crate::foundation::a_record_or_folder_the_account_alone_may_read_and_write::{
    PRIVATE_FILE_MODE,
    create_private_directory_all,
};
/// Import the names a copy of one lock is written under.
use crate::repair::package_repair_cargo_lock_names::{
    LOCK_FILE,
    a_free_staging_name,
    copies_directory,
};
/// Import the borrowed and owned filesystem paths a copy is made for.
use std::path::{
    Path,
    PathBuf,
};
/// The end of a staging name:
///  the file a copy is written into before it takes its own name.
/// Why:
///   Recovery finds a copy by exact names,
///  each of them the lock's own name followed by nothing or by a number,
///  so a staging name may never look like one,
///  and the published crate's own staging names end this way.
const STAGED_SUFFIX: &str = ".partial";

/// What:
///  An exclusive,
///  private,
///  link-refusing open of a staging name.
///  `&Path` lends the name,
///  and `std::fs::File` is the handle the published crate fills.
/// Why:
///   `create_new` makes a second writer fail instead of sharing the name,
///  `O_NOFOLLOW` refuses a planted link,
///  and mode `0600` keeps the bytes private from the moment the file exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openExclusively = (staged: string) => openSync(staged, O_CREAT | O_EXCL | O_WRONLY | O_NOFOLLOW, 0o600);
/// ```
fn open_exclusively(staged: &Path) -> std::io::Result<std::fs::File> {
    // What: `OpenOptions` is the standard library's open call, `OpenOptionsExt::mode` sets a new file's mode, and
    //  `OpenOptionsExt::custom_flags` adds the flags it does not name.
    // Why: the published crate makes the staging name with this call, and only these settings keep it private and
    //  unfollowed while it is written.
    // In TS: `openSync(staged, O_CREAT | O_EXCL | O_WRONLY | O_NOFOLLOW, 0o600)`
    use std::os::unix::fs::OpenOptionsExt;
    return std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(PRIVATE_FILE_MODE)
        .custom_flags(libc::O_NOFOLLOW)
        .open(staged);
}

/// What:
///  `bytes` at `path`,
///  written into a staging name and published whole,
///  or the operating system's refusal.
/// Why:
///   The published calls take every step:
///  `tempfile::Builder` makes the staging name,
///  the file is synced itself,
///  and `persist_noclobber` publishes it with `renameat2` and `RENAME_NOREPLACE`,
///  falling back to a hard link where the kernel has neither,
///  so a name that is taken answers `AlreadyExists` and nothing is written over it.
///  A kill or a full disk therefore leaves `path` whole or absent.
///  The checked rename the program's own publisher falls back to on a filesystem with neither remains the program's,
///  and this reader reports that refusal to the caller instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const publishExclusively = (path: string, bytes: Uint8Array) => { const staged = tempfileIn(dirname(path), `.${basename(path)}.`, '.partial'); writeAll(staged, bytes); fsync(staged); try { persistNoClobber(staged, path); } catch (error) { throw error; } };
/// ```
fn publish_exclusively(
    path: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    // What: `file_name()` is the last part of the path as a borrowed `OsStr`.
    // Why: the staging name is made from the name the copy will have, so a person listing the directory reads it.
    // In TS: `const name = basename(path)`
    let Some(name) = path.file_name() else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{} names no file", path.display()),
        ));
    };
    // What: `OsString` is an owned file name whose borrowed sibling is `OsStr`, and `push` appends text to it.
    // Why: the prefix is `.` and the target's own name and `.`, so the staging file sits beside the copy unseen.
    // In TS: `const prefix = `.${name}.``
    let mut prefix: std::ffi::OsString = std::ffi::OsString::from(".");
    prefix.push(name);
    prefix.push(".");
    // What: `parent()` is the folder the name stands in, and the empty path stands for the current folder.
    // Why: a staging file is written in the folder it is published in, so the publish never crosses a file system.
    // In TS: `const directory = dirname(path) || '.'`
    let directory: &Path = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    // What: `tempfile::Builder` names a staging file with a prefix, a suffix and six random characters, and
    //  `make_in` makes it in `directory` with the call it is given.
    // Why: the published crate owns the random name, so a second writer of this copy cannot choose the same one.
    // In TS: `const staged = tempfileIn(directory, prefix, '.partial')`
    let mut staged: tempfile::NamedTempFile = tempfile::Builder::new()
        .prefix(prefix.as_os_str())
        .suffix(STAGED_SUFFIX)
        .make_in(directory, open_exclusively)?;
    // What: `write_all` writes every byte or answers the error, and `as_file_mut` lends the handle it writes to.
    // Why: the copy's bytes are what the person reads, so a short write is the caller's to hear about.
    // In TS: `writeAll(staged, bytes)`
    std::io::Write::write_all(staged.as_file_mut(), bytes)?;
    // What: `sync_all` is `fsync(2)` on the staging file, and `as_file` lends the handle it is asked of.
    // Why: the bytes are on the disk before the name appears, which is what a power cut needs from this step.
    // In TS: `fsyncSync(staged)`
    staged.as_file().sync_all()?;
    // A control may plant the refusal of a filesystem with neither `renameat2` with `RENAME_NOREPLACE` nor hard links, which
    //  no filesystem of a test host gives.
    #[cfg(test)]
    if THE_PUBLISH_IS_REFUSED.with(std::cell::Cell::get) {
        THE_PUBLISH_IS_REFUSED.with(|flag| return flag.set(false));
        return Err(std::io::Error::from_raw_os_error(libc::ENOTSUP));
    }
    // What: `persist_noclobber` publishes the staging file at `path` and answers the file or a `PersistError` holding
    //  the operating system's error and the staging file.
    // Why: this is the one step that makes the name appear, and it refuses a name another writer took.
    // In TS: `try { persistNoClobber(staged, path); } catch (error) { throw error; }`
    return match staged.persist_noclobber(path) {
        // What: the published file at `path`, which this caller does not need and drops.
        // Why: the copy's name is what the caller answers with, and the handle has nothing left to write.
        // In TS: `return;`
        Ok(_published) => Ok(()),
        // What: `refusal.error` is the operating system's own error, and the staging file it also holds is removed
        //  when this value drops.
        // Why: `AlreadyExists` is how a second displacement of one lock finds its next name, and every other refusal is
        //  the caller's to report.
        // In TS: `throw error;`
        Err(refusal) => Err(refusal.error),
    };
}

/// What:
///  Put the bytes a clean displaced where they survive it,
/// and answer the path they are kept at.
/// Why:
///   The copy is outside the worktree,
///  so the checked-out tree stays clean,
///  and inside the repository's Git directory,
///  so a removal of the worktree that lost them does not take it with it.
/// Its name is the lock's own path in hexadecimal
///  under a directory per path,
///  so two workspaces of one worktree never write over each other,
///  a second displacement of the same lock is a second name rather than a replacement,
///  and the path survives as bytes whatever the text encoding of the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dir = join(keptIn, DISPLACED_DIRECTORY, hexOf(lock)); mkdir(dir); const copy = nextFree(join(dir, 'Cargo.lock')); await publishExclusively(copy, bytes); syncDirectory(dir); return copy;
/// ```
pub(super) fn keep_the_bytes(
    kept_in: &Path,
    lock: &Path,
    bytes: &[u8],
) -> Result<PathBuf, String> {
    let directory: PathBuf = copies_directory(kept_in, lock);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "{} could not be made ({error})",
            directory.display()
        ));
    }
    // A lock displaced once already keeps its first copy and this one stands beside it: the first copy is the oldest statement of
    //  what a clean found, and replacing it would lose the bytes of the earlier repair.
    for step in 0.. {
        let name: String = if step == 0 {
            String::from(LOCK_FILE)
        } else {
            format!("{LOCK_FILE}.{step}")
        };
        let copy: PathBuf = directory.join(name);
        match publish_exclusively(copy.as_path(), bytes) {
            Ok(()) => {
                if let Err(error) = sync_directory(directory.as_path()) {
                    return Err(format!(
                        "{} could not be made durable ({error})",
                        directory.display()
                    ));
                }
                return Ok(copy);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(format!("{} could not be written ({error})", copy.display())),
        }
    }
    return Err(format!(
        "no free name was found under {}",
        directory.display()
    ));
}

/// What:
///  Stage the checked-out bytes in the displaced directory,
///  where the exchange and the fallback take them from,
///  and answer the name they are at.
/// Why:
///   The staged file is outside the worktree,
///  so the checked-out tree never shows it,
///  and it is written exclusively and synced as every copy there is,
///  so a power cut leaves one of the two files whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staged = freeStagingName(dir, lock); await publishExclusively(staged, checkout); return staged;
/// ```
pub(super) fn stage_the_checkout(
    directory: &Path,
    lock: &Path,
    checkout: &[u8],
) -> Result<PathBuf, String> {
    let copies: PathBuf = copies_directory(directory, lock);
    if let Err(error) = create_private_directory_all(copies.as_path()) {
        return Err(format!("{} could not be made ({error})", copies.display()));
    }
    let staged: PathBuf = a_free_staging_name(directory, lock);
    if let Err(error) = publish_exclusively(staged.as_path(), checkout) {
        return Err(format!(
            "{} could not be written ({error})",
            staged.display()
        ));
    }
    return Ok(staged);
}

// What: a control may make the next publish on this thread answer the refusal of a filesystem with neither
//  `renameat2` with `RENAME_NOREPLACE` nor hard links, which no filesystem of a test host gives
//  (`doc/audit/tech-safe-file-saving-published-crates-vet-2026-11-07.md`, "What no crate gives").
// Why: the refusal is a state a real run could meet on such a disk, and no fixture root on this host answers it.
#[cfg(test)]
thread_local! {
    /// Whether this thread's next publish stops the way a disk with neither exclusive publish makes it stop.
    pub(crate) static THE_PUBLISH_IS_REFUSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
