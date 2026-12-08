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
//! Both are written by the write the program hands this repair,
//!  which stages the bytes under a random name and publishes them whole,
//!  so a power cut leaves one of the two files whole or neither of them there.
//! Why the write is handed in:
//! the program's own publisher keeps the owner's fallback for a disk that has neither a
//!  rename that refuses to replace nor hard links (2026-11-07,
//!  "Keep the fallback (Recommended)"),
//!  and a library the placement data lifts may name no file of the program
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Verdict for each library").
//! The folder the copies stand in,
//!  and the flush that makes its entries durable,
//!  are made here from the published calls the verdict for file saving names:
//!  the standard library's own directory builder takes the wrapper's private mode for the folder tree,
//!  and `rustix`'s flush makes the folder's entries durable
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest:
//!  what the split's command counts,
//!  and what closes each part"),
//!  so this file names no file of the program for either job.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const keepTheBytes = (keptIn: string, lock: string, bytes: Uint8Array) => string;
//! const stageTheCheckout = (directory: string, lock: string, checkout: Uint8Array) => string;
//! ```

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

/// The mode every private folder the wrapper creates carries:
/// the account that made it may read,
/// write and search it,
/// and its group and everyone else may do none of the three (`0700` written in octal).
/// Why:
///  The bytes a clean displaced are a record of what that clean found,
///  so the folder they stand in is private to the account that ran the repair,
///  and this is the mode the program's own private-folder call gives every folder it makes.
///  The number is typed here because this library may name no file of the program;
///  `0o700` is Rust's octal spelling,
///  with three bits for each of the account,
///  the account's group and everyone else,
///  so the last two of the three are zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_DIRECTORY_MODE = 0o700;
/// ```
const PRIVATE_DIRECTORY_MODE: u32 = 0o700;

/// What:
///  Create the folder `path` names and every parent of it that is missing,
/// with mode `0700`,
/// and accept a folder that is already there.
///  `&Path` lends the name,
/// and `std::io::Result<()>` answers "and nothing else" or the system's own refusal.
/// Why:
///  A copy's folder stands more than one name below the worktree's Git directory
///  (the repair's own folder name,
///  and then one name for each 200 bytes of the lock's path in hexadecimal),
///  and a fresh worktree's Git directory holds none of them.
///  Only the folders this call creates get the mode;
///  a parent that was already there keeps its own,
///  because the mode is handed to the creation rather than applied afterwards.
///  The standard library's directory builder is the one call here that takes a mode for a whole folder tree;
///  no crate the verdict for file saving names publishes that tree
///  (`rustix` publishes one folder with a mode,
///  and the walk over the parents would be this file's own),
///  so the standard library's call stands,
///  and the program's own private-folder call is the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true, mode: 0o700 });
/// ```
fn create_a_private_folder(path: &Path) -> std::io::Result<()> {
    // What: `DirBuilder` is the standard library's folder maker, and `mut` is what lets the two settings below be set
    //  before it runs; its type is written out so the reader sees which standard-library type this is.
    // Why: those two settings are the whole difference between the wrapper's private folder and a default one.
    // In TS: `const builder = { recursive: false, mode: undefined };`
    let mut builder: std::fs::DirBuilder = std::fs::DirBuilder::new();
    // What: `recursive(true)` makes a missing parent be created before its child, one folder at a time.
    // Why: a fresh worktree's Git directory holds neither the repair's folder nor the lock's own.
    // In TS: `builder.recursive = true;`
    builder.recursive(true);
    // What: the platform block that hands the builder the mode; `DirBuilderExt` is the extension trait that adds
    //  `mode` to it, and either way the answer of `mode` is the builder itself, which this line drops.
    // Why: a mode is a Unix idea, and this crate builds for no platform without one (README, Requirements).
    // In TS: `builder.mode = PRIVATE_DIRECTORY_MODE;`
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(PRIVATE_DIRECTORY_MODE);
    }
    // What: `builder.create(path)` is the one call that makes the folders, and it is the function's tail expression,
    //  so its answer is the answer of this step without a `return` written out.
    // Why: the caller words its own line from the refusal, so the system's own error is what travels back.
    // In TS: `return await builder.create(path);`
    return builder.create(path);
}

/// What:
///  Make the folder `path` names durable:
/// open it and ask the kernel to flush its entries,
/// and count a file system that has no such request as done.
///  `&Path` lends the name,
/// and `std::io::Result<()>` answers "and nothing else" or the system's refusal.
/// Why:
///  A file's name survives a power cut only once the folder holding it reached the disk,
///  so this runs after the copy's bytes are written and before the caller is told the copy is there.
///  A file system with no folder flush at all,
///  such as `procfs` and some network and user space ones,
///  answers one of three numbers meaning that it has no such request,
///  which is counted as done rather than failing every repair of a repository kept on one.
///  The program's own file for a record made durable with a sync holds the same two steps;
///  this file may name no file of the program,
///  so they stand here,
///  and the debug line the program writes when it so counts is not here,
///  because the program's logger is a file of the program as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = await open(path, 'r'); await fsync(folder);
/// ```
fn make_the_folder_durable(path: &Path) -> std::io::Result<()> {
    // What: `File::open` gets a handle on the folder itself (a folder is opened read-only), and `?` hands its
    //  refusal straight back as this step's answer rather than panicking.
    // Why: the flush is asked of a handle, and the folder is the thing whose entries have to reach the disk.
    // In TS: `const folder = await open(path, 'r');`
    let folder: std::fs::File = std::fs::File::open(path)?;
    // What: `rustix::fs::fsync` is the published crate's flush of an open handle, and `map_err` replaces the
    //  crate's own `Errno` with the standard library's error for the same number, which every caller here reads.
    // Why: `rustix` is the crate the verdict names for a folder sync, and one error type keeps the caller's line simple.
    // In TS: `const flushed = await fsync(folder).catch((error) => { throw error; });`
    let flushed: std::io::Result<()> = rustix::fs::fsync(&folder).map_err(std::io::Error::from);
    // What: the step that turns "this file system has no folder flush" into done, and is the function's tail.
    // Why: every refusal this step does not tolerate must reach the caller's line unchanged.
    // In TS: `return settleTheFolderSync(flushed);`
    return settle_the_folder_sync(flushed);
}

/// What:
///  What asking the kernel to flush a folder came to:
/// a file system without the request counts as flushed,
/// and every other refusal stays one.
///  `std::io::Result<()>` answers "done" or the system's refusal.
/// Why:
///  `EINVAL`,
///  `ENOTSUP` and `ENOSYS` are what a file system with no folder flush answers;
///  `EIO`,
///  `ENOSPC` and `EDQUOT` mean the flush itself failed,
///  which the caller's line has to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settleTheFolderSync = (outcome) => ['EINVAL', 'ENOTSUP', 'ENOSYS'].includes(outcome?.code) ? undefined : outcome;
/// ```
fn settle_the_folder_sync(outcome: std::io::Result<()>) -> std::io::Result<()> {
    // What: `match` here is the language's way of taking a `Result` apart; `Ok(())` is the done variant and it
    //  carries nothing, and the arm's `Ok(())` is the same value handed on as this function's answer.
    // Why: a folder that reached the disk is the ordinary answer and needs no line of its own.
    // In TS: `if (outcome === undefined) return;`
    return match outcome {
        Ok(()) => Ok(()),
        // What: the arm that keeps a refusal only when the file system has never known the request.
        // Why: such a file system cannot be made to have a folder flush, and failing here would stop every repair kept on one.
        // In TS: `if (unsupported(error)) return;`
        Err(error) if folder_sync_is_unsupported(&error) => Ok(()),
        // What: every refusal the arm above did not take, handed back unchanged.
        // Why: a flush that failed for want of space or a device error says the record may not survive, so the caller must words it.
        // In TS: `throw error;`
        Err(error) => Err(error),
    };
}

/// What:
///  Whether a refused folder flush says the file system has no such request,
/// and not that the flush itself failed.
///  `&std::io::Error` lends the error and `bool` answers "unsupported" or "a failure".
/// Why:
///  A file system with no folder flush answers one of three numbers,
///  and reading them from the error keeps every caller free of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unsupported = (error) => ['EINVAL', 'ENOTSUP', 'ENOSYS'].includes(error.code);
/// ```
fn folder_sync_is_unsupported(error: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        // What: `raw_os_error` is the number the kernel answered, and the or-pattern inside `Some` matches any of
        //  the three numbers a file system without a folder flush gives.
        // Why: each of the three is the file system saying it has no such request, so each is counted as done.
        // In TS: `[EINVAL, ENOTSUP, ENOSYS].includes(error.errno)`
        return matches!(
            error.raw_os_error(),
            Some(libc::EINVAL | libc::ENOTSUP | libc::ENOSYS)
        );
    }
    // What: the platform with no such numbers, where nothing is counted as done.
    // Why: this crate builds for no such platform (README, Requirements), and an arm that guessed would be wrong.
    // In TS: `return false;`
    #[cfg(not(unix))]
    {
        let _unused: &std::io::Error = error;
        return false;
    }
}

/// What:
///  The one exclusive,
///  synced write of a private file this repair is handed:
///  the path and the bytes go in,
///  and the operating system's own error comes back.
///  `&Path` lends the target and `&[u8]` borrows the bytes written;
///  the `std::io::Result<()>` is the answer the caller reads as "written whole" or as the system's refusal.
/// Why:
///   The program makes this write (`foundation/private_storage.rs`,
///  `write_exclusive_synced`),
///  so the lock repair keeps the in-process hold,
///  the checked rename that a disk without hard links and without `renameat2` still serves,
///  and the sync that makes the bytes durable,
///  and this library names no file of the program and no crate the write needs.
///  The write owns no staging name of this repair's:
///  the caller decides what is written and the function decides how.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExclusiveWrite = (path: string, bytes: Uint8Array) => void; // throws the system's own error
/// ```
pub type ExclusiveWrite = fn(&Path, &[u8]) -> std::io::Result<()>;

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
/// const dir = join(keptIn, DISPLACED_DIRECTORY, hexOf(lock)); mkdir(dir); const copy = nextFree(join(dir, 'Cargo.lock')); write(copy, bytes); syncDirectory(dir); return copy;
/// ```
pub(super) fn keep_the_bytes(
    kept_in: &Path,
    lock: &Path,
    bytes: &[u8],
    write: ExclusiveWrite,
) -> Result<PathBuf, String> {
    let directory: PathBuf = copies_directory(kept_in, lock);
    if let Err(error) = create_a_private_folder(directory.as_path()) {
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
        match write(copy.as_path(), bytes) {
            Ok(()) => {
                if let Err(error) = make_the_folder_durable(directory.as_path()) {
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
/// const staged = freeStagingName(dir, lock); write(staged, checkout); return staged;
/// ```
pub(super) fn stage_the_checkout(
    directory: &Path,
    lock: &Path,
    checkout: &[u8],
    write: ExclusiveWrite,
) -> Result<PathBuf, String> {
    let copies: PathBuf = copies_directory(directory, lock);
    if let Err(error) = create_a_private_folder(copies.as_path()) {
        return Err(format!("{} could not be made ({error})", copies.display()));
    }
    let staged: PathBuf = a_free_staging_name(directory, lock);
    if let Err(error) = write(staged.as_path(), checkout) {
        return Err(format!(
            "{} could not be written ({error})",
            staged.display()
        ));
    }
    return Ok(staged);
}
