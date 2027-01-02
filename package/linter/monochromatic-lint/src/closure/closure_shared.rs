//! What:
//!  The shared folders of the closure rule:
//!  one numbered Cargo target and build folder per run for each compiler,
//!  the lock that keeps two runs out of one folder,
//!  the lock that keeps a compiler in use while another is cleaned up,
//!  and the one sentence a run gets when the shared place cannot be used.
//! Why:
//!  Without a shared folder every worktree compiled every crates.io library and the rule's own library
//!  from nothing once per worktree and compiler.
//!  A single shared folder made side-by-side runs wait for Cargo's lock for up to 88 seconds,
//!  so runs take numbered folders of their own:
//!  one after another reuses the lowest free number,
//!  and runs at once get different numbers and never wait.
//!  A run holds its folder's lock with a non-waiting exclusive file lock until the run ends,
//!  so the kernel frees the folder when the process dies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type TargetLease = { folder: Path; locks: File[] };
//! function chooseTargetFolder(root: Path, toolchain: string, now: Date): TargetLease;
//! function pathWithRustupProxyFirst(search: string): string | undefined;
//! ```

/// Import the executed-file lookup the proxy PATH widening uses.
use crate::closure::closure_probe::find_executable;
/// Import the borrowed and owned operating-system string types,
///  the file type whose lock the leases hold,
///  the open options,
///  the time type the age check reads,
///  and the native path types.
///
/// What:
///  `OsStr` is borrowed text in the operating system's own encoding and `OsString` owns it.
///  Their siblings are `str` and `String`,
///  which must be UTF-8.
///  `File` is an open file handle whose operating-system lock Rust releases when it is dropped.
///  `OpenOptions` creates or opens a file with chosen permissions.
///  `SystemTime` is a clock reading.
///  `Path` borrows a file path and `PathBuf` owns one.
/// Why:
///  The lock is the open file itself,
///  the PATH is operating-system text,
///  the age check takes a time from its caller so a test can name a day ago,
///  and folders are native paths.
use std::{
    ffi::{
        OsStr,
        OsString,
    },
    fs::{
        File,
        OpenOptions,
    },
    path::{
        Path,
        PathBuf,
    },
    time::{
        SystemTime,
        UNIX_EPOCH,
    },
};

/// What:
///  The folder below this tool's cache that holds the closure rule's shared folders.
/// Why:
///  The layout stays below the per-user cache folder the driver probe already uses,
///  so a test's disposable cache holds all of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLOSURE_FOLDER = 'closure';
/// ```
pub(crate) const CLOSURE_FOLDER: &str = "closure";

/// What:
///  The directory inside the closure cache that holds the toolchain locks.
/// Why:
///  The lock files must outlive a toolchain folder that cleanup removes,
///  or a new run could wait on an unlinked lock while another cleanup removed the folder again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCKS_FOLDER = 'locks';
/// ```
const LOCKS_FOLDER: &str = "locks";

/// What:
///  The file inside a numbered folder whose exclusive lock one run holds.
/// Why:
///  The lowest number whose lock is taken at once is this run's folder,
///  and the kernel frees the lock when the process dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_LOCK_FILE = '.run.lock';
/// ```
const RUN_LOCK_FILE: &str = ".run.lock";

/// What:
///  The file inside a toolchain folder that holds the Unix time of its last run.
/// Why:
///  Cleanup removes another compiler's folder only when no run used it for more than a day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAST_USED_FILE = '.last-used';
/// ```
const LAST_USED_FILE: &str = ".last-used";

/// What:
///  The number of seconds in a day,
///  the age after which an unused compiler's folder goes.
/// Why:
///  The compiler changes daily in this repository,
///  and a day keeps yesterday's folder while the new compiler warms and removes older ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNUSED_RETENTION_SECONDS = 24 * 60 * 60;
/// ```
const UNUSED_RETENTION_SECONDS: u64 = 24 * 60 * 60;

/// What:
///  The start of the one sentence a run gets when it cannot use the shared place.
/// Why:
///  A run with many packages must say that once and not once per package,
///  and the step recognizes the sentence by this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_UNAVAILABLE_PREFIX = 'the shared closure build cache is not used: ';
/// ```
pub(crate) const SHARED_UNAVAILABLE_PREFIX: &str = "the shared closure build cache is not used: ";

/// What:
///  One run's hold on a numbered target folder.
/// Why:
///  Two open file handles keep the folder while this value lives:
///  the shared lock on the toolchain's in-use lock keeps cleanup from deleting its compiler folder,
///  and the exclusive lock on the numbered folder's own lock keeps another run out of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetLease = { folder: Path; inUse: File; runLock: File }; // both locks drop with the object
/// ```
pub(crate) struct TargetLease {
    /// The numbered folder Cargo uses as its target and build folder.
    pub folder: PathBuf,
    /// The held shared lock on the toolchain's in-use lock file.
    pub(crate) in_use: File,
    /// The held exclusive lock on the numbered folder's lock file.
    pub(crate) run_lock: File,
}

/// What:
///  The root of the closure cache below a tool's scratch folder.
/// Why:
///  The driver probe already computes the per-user cache folder for this tool,
///  so every shared folder sits below the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedCacheRoot(scratch: Path): Path { return join(scratch, CLOSURE_FOLDER); }
/// ```
pub(crate) fn shared_cache_root(scratch: &Path) -> PathBuf {
    return scratch.join(CLOSURE_FOLDER);
}

/// What:
///  A PATH whose first entry is the directory holding `rustup` on `search`,
///  followed by every entry of `search`.
/// Why:
///  `cargo-dylint` removes `RUSTUP_TOOLCHAIN` before it builds the library,
///  and `dylint-link` reads that variable.
///  A rustup proxy `cargo` restores it from the library directory's `rust-toolchain.toml`;
///  a `cargo-shadow` first on PATH runs the real `cargo` without it and the link fails.
///  Only the list of directories grows;
///  nothing else of the caller's environment changes.
///  `None` when no directory on `search` holds `rustup`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathWithRustupProxyFirst(search: string): string | undefined;
/// ```
pub(crate) fn path_with_rustup_proxy_first(search: &OsStr) -> Option<OsString> {
    let rustup: PathBuf = find_executable("rustup", search)?;
    let proxy_directory: &Path = rustup.parent()?;
    let mut entries = std::env::split_paths(search);
    let first: Option<PathBuf> = entries.next();
    let mut widened: Vec<PathBuf> = Vec::<PathBuf>::new();
    widened.push(proxy_directory.to_path_buf());
    if let Some(entry) = first
        && entry.as_path() != proxy_directory
    {
        widened.push(entry);
    }
    widened.extend(entries);
    return Some(std::env::join_paths(widened).ok()?);
}

/// What:
///  The Unix time of a clock reading in whole seconds.
/// Why:
///  The last-used marker stores a plain number,
///  and a clock before 1970 counts as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unixSeconds(time: Date): number { return Math.floor(time.getTime() / 1000); }
/// ```
fn unix_seconds(time: SystemTime) -> u64 {
    let elapsed = match time.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed,
        Err(_) => return 0,
    };
    return elapsed.as_secs();
}

/// What:
///  The name of one toolchain as a single path segment,
///  or a reason it cannot be one.
/// Why:
///  Multiplied folder names must stay below the cache root,
///  and nothing but a plain name can name a toolchain folder and its lock file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainToolchainName(toolchain: string): string; // throws when it has a separator
/// ```
fn plain_toolchain_name(toolchain: &str) -> Result<&str, String> {
    let path: &Path = Path::new(toolchain);
    let mut components = path.components();
    let single: bool = matches!(components.next(), Some(std::path::Component::Normal(_)))
        && components.next().is_none();
    if !single {
        return Err(format!(
            "the toolchain name `{toolchain}` is not a plain folder name"
        ));
    }
    return Ok(toolchain);
}

/// What:
///  Write the current Unix time into a folder's last-used marker.
/// Why:
///  A later run decides from this file whether another compiler's folder is older than a day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markLastUsed(folder: Path, now: Date): void { writeFileSync(join(folder, LAST_USED_FILE), String(unixSeconds(now))); }
/// ```
fn mark_last_used(
    folder: &Path,
    now: SystemTime,
) -> Result<(), String> {
    let marker: PathBuf = folder.join(LAST_USED_FILE);
    return match std::fs::write(&marker, unix_seconds(now).to_string()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("{} cannot be written ({error})", marker.display())),
    };
}

/// What:
///  The Unix time a toolchain folder was last used.
/// Why:
///  The marker is the record;
///  a folder without one falls back to its own modification time,
///  and a folder whose age cannot be read counts as used now so cleanup never deletes on a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastUsedSeconds(folder: Path, now: Date): number;
/// ```
fn last_used_seconds(
    folder: &Path,
    now: SystemTime,
) -> u64 {
    let marker: PathBuf = folder.join(LAST_USED_FILE);
    if let Ok(text) = std::fs::read_to_string(&marker)
        && let Ok(seconds) = text.trim().parse::<u64>()
    {
        return seconds;
    }
    let data = match std::fs::metadata(folder) {
        Ok(data) => data,
        Err(_) => return unix_seconds(now),
    };
    let modified = match data.modified() {
        Ok(modified) => modified,
        Err(_) => return unix_seconds(now),
    };
    return unix_seconds(modified);
}

/// What:
///  Whether a toolchain folder has gone unused for more than a day.
/// Why:
///  The comparison is strict:
///  exactly a day still stays,
///  and a clock that reads earlier than the marker keeps the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOld(folder: Path, now: Date): boolean { return unixSeconds(now) - lastUsedSeconds(folder, now) > 24 * 60 * 60; }
/// ```
fn is_old(
    folder: &Path,
    now: SystemTime,
) -> bool {
    let now_seconds: u64 = unix_seconds(now);
    let used: u64 = last_used_seconds(folder, now);
    return now_seconds.saturating_sub(used) > UNUSED_RETENTION_SECONDS;
}

/// What:
///  Create one folder and its parents,
///  or say which folder could not be made.
/// Why:
///  The shared cache makes several folders along one path,
///  and one helper keeps every failure message the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFolder(path: Path): void;
/// ```
fn make_folder(path: &Path) -> Result<(), String> {
    return match std::fs::create_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("{} cannot be made ({error})", path.display())),
    };
}

/// What:
///  Open one lock file for reading and writing,
///  creating it when absent.
/// Why:
///  Every lock in the shared cache is opened the same way,
///  and one helper keeps the error naming the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openLockAt(path: Path): File;
/// ```
fn open_lock_at(path: &Path) -> Result<File, String> {
    // What: `truncate(false)` leaves what stands in the file alone.
    // Why: the file only carries the lock, and another run may hold it at this moment.
    return match OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
    {
        Ok(file) => Ok(file),
        Err(error) => Err(format!("{} cannot be opened ({error})", path.display())),
    };
}

/// What:
///  Open a lock file in the closure cache's lock directory,
///  creating it when absent.
/// Why:
///  Both the toolchain in-use lock and the driver lock live there,
///  and that directory is never removed with a compiler folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openLockFile(root: Path, name: string): File;
/// ```
fn open_lock_file(
    root: &Path,
    name: &str,
) -> Result<File, String> {
    let locks: PathBuf = root.join(LOCKS_FOLDER);
    make_folder(locks.as_path())?;
    let path: PathBuf = locks.join(name);
    return open_lock_at(path.as_path());
}

/// What:
///  The lock file one toolchain's runs share while they are running.
/// Why:
///  Cleanup takes it exclusively,
///  so it never removes a folder that a run is still using,
///  and the file sits outside the folder so removing the folder cannot unlink the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inUseLockFile(root: Path, toolchain: string): File;
/// ```
fn in_use_lock_file(
    root: &Path,
    toolchain: &str,
) -> Result<File, String> {
    return open_lock_file(root, format!("{toolchain}.in-use").as_str());
}

/// What:
///  Hold an exclusive non-waiting lock on a toolchain's in-use lock file.
/// Why:
///  Cleanup only removes a compiler folder when no run of that compiler holds the shared lock,
///  and this attempt must never wait for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryExclusiveInUse(root: Path, toolchain: string): File | undefined;
/// ```
fn try_exclusive_in_use(
    root: &Path,
    toolchain: &str,
) -> Option<File> {
    let file: File = in_use_lock_file(root, toolchain).ok()?;
    return match file.try_lock() {
        Ok(()) => Some(file),
        Err(_) => None,
    };
}

/// What:
///  Take the blocking exclusive lock for building a missing Dylint driver of one toolchain.
/// Why:
///  `cargo-dylint` builds the driver in a temporary folder before it copies it,
///  so several runs at once on a new compiler each built their own driver;
///  one lock per toolchain lets one run build it while the others wait and then reuse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockDriverBuild(root: Path, toolchain: string): File; // blocks until the lock is free
/// ```
pub(crate) fn lock_driver_build(
    root: &Path,
    toolchain: &str,
) -> Result<File, String> {
    let name: String = format!("{toolchain}.driver.lock");
    let file: File = open_lock_file(root, name.as_str())?;
    return match file.lock() {
        Ok(()) => Ok(file),
        Err(error) => Err(format!(
            "the driver lock for `{toolchain}` cannot be held ({error})"
        )),
    };
}

/// What:
///  Whether every numbered folder of a toolchain is free of a held run lock.
/// Why:
///  The shared in-use lock already keeps runs of our own code out,
///  and checking the numbered locks as well leaves a run-held folder alone
///  even when only that lock says a run holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberedFoldersAreFree(folder: Path): boolean;
/// ```
fn numbered_folders_are_free(folder: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return false;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if !path.is_dir() {
            continue;
        }
        let lock_path: PathBuf = path.join(RUN_LOCK_FILE);
        if !lock_path.is_file() {
            continue;
        }
        let Ok(file) = OpenOptions::new().read(true).write(true).open(&lock_path) else {
            return false;
        };
        if file.try_lock().is_err() {
            return false;
        }
    }
    return true;
}

/// What:
///  Remove every compiler folder that no run used for more than a day and no run holds.
/// Why:
///  Compilers change daily,
///  so keeping every old compiler's target and library folders would grow without end.
///  Only another compiler's folder is considered,
///  only after an exclusive non-waiting lock says no run holds it,
///  and its age is checked again after the lock is held.
///  Nothing else is deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pruneOldCompilers(root: Path, currentToolchain: string, now: Date): void;
/// ```
fn prune_old_compilers(
    root: &Path,
    current_toolchain: &str,
    now: SystemTime,
) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut names: Vec<String> = Vec::<String>::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name == current_toolchain || name == LOCKS_FOLDER {
            continue;
        }
        let is_directory: bool = match entry.file_type() {
            Ok(kind) => kind.is_dir(),
            Err(_) => false,
        };
        if !is_directory {
            continue;
        }
        names.push(name);
    }
    names.sort();
    for name in names {
        let folder: PathBuf = root.join(&name);
        if !is_old(folder.as_path(), now) {
            continue;
        }
        let Some(_exclusive) = try_exclusive_in_use(root, name.as_str()) else {
            continue;
        };
        if !is_old(folder.as_path(), now) {
            continue;
        }
        if !numbered_folders_are_free(folder.as_path()) {
            continue;
        }
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(&folder);
    }
}

/// What:
///  Take the lowest numbered folder of one toolchain whose run lock is free.
/// Why:
///  A run that comes after another takes the same low number and finds the warm folder,
///  while a run beside another skips the held number and takes the next,
///  so neither waits for Cargo's lock.
///  The toolchain's shared in-use lock is held for the whole run,
///  the last-used marker is refreshed,
///  and stale folders of other compilers are removed on the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chooseTargetFolder(root: Path, toolchainAsGiven: string, now: Date): TargetLease;
/// ```
pub(crate) fn choose_target_folder(
    root: &Path,
    toolchain_as_given: &str,
    now: SystemTime,
) -> Result<TargetLease, String> {
    let toolchain: &str = plain_toolchain_name(toolchain_as_given)?;
    make_folder(root)?;
    let in_use: File = in_use_lock_file(root, toolchain)?;
    match in_use.lock_shared() {
        Ok(()) => {}
        Err(error) => {
            return Err(format!(
                "the in-use lock for `{toolchain}` cannot be held ({error})"
            ));
        }
    }
    let toolchain_folder: PathBuf = root.join(toolchain);
    make_folder(toolchain_folder.as_path())?;
    mark_last_used(toolchain_folder.as_path(), now)?;
    prune_old_compilers(root, toolchain, now);
    let mut number: u64 = 0;
    loop {
        let folder: PathBuf = toolchain_folder.join(number.to_string());
        make_folder(folder.as_path())?;
        let lock_path: PathBuf = folder.join(RUN_LOCK_FILE);
        let lock: File = open_lock_at(lock_path.as_path())?;
        match lock.try_lock() {
            Ok(()) => {
                return Ok(TargetLease {
                    folder,
                    in_use,
                    run_lock: lock,
                });
            }
            Err(std::fs::TryLockError::WouldBlock) => {}
            Err(error) => {
                return Err(format!(
                    "{} cannot be locked ({error})",
                    lock_path.display()
                ));
            }
        }
        number += 1;
    }
}

/// Shared-folder controls stay outside release artifacts.
#[cfg(test)]
#[path = "closure_shared_tests.rs"]
mod tests;
