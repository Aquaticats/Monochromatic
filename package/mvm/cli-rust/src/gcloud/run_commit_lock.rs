//! What:
//!     Holds and releases the local `run-commit` lock of one run name,
//!     and says whether another live caller holds one.
//! Why:
//!     Today's `remove-template` removes a disk a run left only while a live run of that name holds no lock,
//!     so this program holds the same kernel lock as today's TypeScript program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/run-commit-lock.ts
//! ```

/// Import the wall clock today's lock reads when judging a foreign owner's link age.
/// What:
///     `system_clock_ms` answers milliseconds since 1970 from the wall clock.
///     Its sibling is the spot-machine log's `clock_ms`,
/// which adds a test override.
/// Why:
///     A lock whose owner lives in another process namespace may be taken over after one day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now().
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;
/// Import the record reader and owner liveness check today's lock shares with provider records.
/// What:
///     `process_of_an_owner_is_alive` judges whether a recorded process still lives.
///     Its sibling is today's `ownerProcessIsAlive` that takes the same three fields.
/// Why:
///     An old lock link whose owner is gone may be replaced by the new lock file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ownerProcessIsAlive } from '../process-owner.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::process_of_an_owner_is_alive;
/// Import the filesystem calls that create the lock folder and open its file.
/// What:
///     `fs` creates the lock folder and `OpenOptions` opens the lock file.
///     Its sibling `File::open` cannot create or request write access.
/// Why:
///     The lock is a kernel flock on an open file description;
/// the open handle keeps it held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, open } from 'node:fs/promises';
/// ```
use std::fs;
/// Import the owned-file handle type.
/// What:
///     `File` wraps one open operating system file descriptor.
///     Its sibling `File::open` returns such a handle read-only and creates nothing.
/// Why:
///     Holding the open file keeps the kernel lock on its open file description until this process dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Import the options builder for opening a file.
/// What:
///     `OpenOptions` chooses read and write access,
/// creation and custom flags for one open call.
///     Its sibling `File::open` cannot request write access or create the file.
/// Why:
///     Opening the lock file read-write creates it when absent and passes `O_NOFOLLOW`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::fs::OpenOptions;
/// Import the result of a non-blocking lock attempt.
/// What:
///     `TryLockError::WouldBlock` says another open description holds the lock,
///     and `TryLockError::Error` carries an operating system error.
/// Why:
///     A held lock refuses the caller while an unreadable file is uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // flock --nonblock exit status 200 means busy.
/// ```
use std::fs::TryLockError;
/// Import the not-found error kind.
/// What:
///     `ErrorKind::NotFound` says the lock file does not exist.
///     Its sibling `ErrorKind::PermissionDenied` says it cannot be read.
/// Why:
///     An absent lock file means no caller holds the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ENOENT = 'ENOENT';
/// ```
use std::io::ErrorKind;
/// Import the link metadata reader of a file's modification time on Unix.
/// What:
///     `MetadataExt::mtime` and `MetadataExt::mtime_nsec` read an old lock link's timestamp.
///     Its sibling `PermissionsExt` reads permission bits instead.
/// Why:
///     An old lock of an owner in another process namespace may be taken over after one day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const link = await lstat(path); link.mtimeMs
/// ```
use std::os::unix::fs::MetadataExt as _;
/// Import the Unix open flags extension.
/// What:
///     `OpenOptionsExt::custom_flags` passes `O_NOFOLLOW` to the open call.
///     Its sibling `mode` sets permission bits instead.
/// Why:
///     A symbolic link left by an older lock is replaced rather than followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // constants.O_NOFOLLOW
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The lock file stands under the account's mvm data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Folder name under mvm's data folder holding one lock file per machine,
/// copied from `LOCK_DIRECTORY_NAME` in `package/mvm/cli/src/backend/run-commit/run-commit-lock.ts`.
const LOCK_DIRECTORY_NAME: &str = "run-commit-locks";

/// Attempts to open the lock file while an old lock link may be replaced.
const LOCK_OPEN_ATTEMPTS: u32 = 3;

/// Number of space-separated fields in an old lock link target.
const OWNER_FIELD_COUNT: usize = 4;

/// Separator inside the token field before the owner's process namespace.
const OWNER_NAMESPACE_SEPARATOR: &str = "@ns=";

/// Largest safe JavaScript integer,
/// the bound today's `Number.isSafeInteger` puts on an old lock's process number.
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// How long an old lock of an owner in another process namespace keeps the next run waiting,
/// copied from `FOREIGN_OWNER_LOCK_LASTS_MS` in `package/mvm/cli/src/backend/run-commit/run-commit-lock-old-link.ts`.
const FOREIGN_OWNER_LOCK_LASTS_MS: i64 = 86_400_000;

/// Milliseconds in one second of a link's timestamp.
const MILLISECONDS_PER_SECOND: i64 = 1_000;

/// Nanoseconds in one millisecond of a link's timestamp.
const NANOSECONDS_PER_MILLISECOND: i64 = 1_000_000;

/// One held lock file whose open description holds the kernel lock.
/// What:
///     `RunCommitLock` owns the open file;
/// dropping it releases the lock.
///     Its sibling is today's object with its `asyncDispose` method.
/// Why:
///     The kernel releases the lock when this process closes the file or dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitLock = { path: string; file: FileHandle };
/// ```
pub(crate) struct RunCommitLock {
    /// Open lock file whose lifetime bounds the kernel lock.
    file: File,
}

/// What trying to acquire one lock answered.
/// What:
///     `Held` carries the lock this process now holds,
///     `Busy` says a live caller holds it,
///     and `Uncertain` says the lock folder or file could not be read plainly.
///     Its sibling is today's `RunCommitMachineLock` with its throw on a busy owner.
/// Why:
///     A busy lock keeps today's refusal while an unreadable folder is handed over before any change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AcquireLock = { kind: 'held'; lock: RunCommitLock } | { kind: 'busy' } | { kind: 'uncertain' };
/// ```
pub(crate) enum AcquireLock {
    /// The lock this process now holds.
    Held {
        /// The held lock record.
        lock: RunCommitLock,
    },
    /// A live caller holds the lock.
    Busy,
    /// The lock folder or file could not be read plainly.
    Uncertain,
}

/// One owner record read from an old lock link's target.
/// What:
///     `LockOwner` holds the owner's process number,
///     start tick and optional PID namespace.
///     Its sibling is today's parsed owner union with its unknown case.
/// Why:
///     Only a complete owner record can say whether an old holder still lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockOwner = { pid: number; start: string; namespace?: string };
/// ```
struct LockOwner {
    /// Owner process number.
    pid: i64,
    /// Recorded process start tick.
    start: String,
    /// Recorded PID namespace link,
    /// when the target carries one.
    namespace: Option<String>,
}

/// Why opening the lock file refused.
/// What:
///     `Busy` says a living old-format link owner holds the name,
///     and `Uncertain` says the file or folder could not be opened plainly.
///     Its sibling is `AcquireLock`,
/// which also carries the held lock.
/// Why:
///     A living old holder keeps today's refusal while an unreadable path is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenFailure = 'busy' | 'uncertain';
/// ```
enum OpenFailure {
    /// A living old-format link owner holds the name.
    Busy,
    /// The lock file or folder could not be opened plainly.
    Uncertain,
}

/// The folder holding the lock files of the account's mvm data folder.
/// What:
///     `fn lock_directory(home: &Path) -> PathBuf` joins `.local/share/mvm/run-commit-locks` onto home.
///     Its sibling is today's `DATA_DIR` plus `LOCK_DIRECTORY_NAME`.
/// Why:
///     The lock file path must be the exact path today's program reads and writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lockDirectory = (home: string) => join(home, '.local', 'share', 'mvm', 'run-commit-locks');
/// ```
fn lock_directory(home: &Path) -> PathBuf {
    return home
        .join(".local")
        .join("share")
        .join("mvm")
        .join(LOCK_DIRECTORY_NAME);
}

/// Read this process's PID namespace link,
/// or empty text.
/// What:
///     `fn process_namespace() -> String` reads the target of `/proc/self/ns/pid`.
///     Its sibling is today's `readProcessNamespace`.
/// Why:
///     An old lock link records the namespace of its owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readProcessNamespace() { try { return readlinkSync('/proc/self/ns/pid'); } catch { return ''; } }
/// ```
fn process_namespace() -> String {
    return match fs::read_link("/proc/self/ns/pid") {
        // What: the link target text, converted to an owned String.
        // Why:  the namespace comparison outlives the borrowed path.
        Ok(link) => link.to_string_lossy().into_owned(),
        Err(_) => String::new(),
    };
}

/// Say the token text after an old lock's namespace separator.
/// What:
///     `fn owned_after_separator(pair)` copies the text after the separator
///     out of one `split_once` pair.
/// Why:
///     The namespace comparison reads owned text that outlives the borrowed pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownedAfterSeparator = ([_token, after]: [string, string]) => after;
/// ```
fn owned_after_separator(pair: (&str, &str)) -> String {
    let (_token, after) = pair;
    // What: the copied text after the separator.
    // Why:  it is kept beside the other owned owner fields.
    return after.to_owned();
}

/// Parse one old lock link's target as today's `parseOldLockOwner` does.
/// What:
///     `fn parse_owner(target: &str) -> Option<LockOwner>` requires exactly four space-separated fields,
///     the tag `mvm-run-commit-lock`,
///     the `pid=` prefix,
///     the `start=` prefix and the `token=` prefix,
///     a positive safe-integer process number,
///     and splits an optional `@ns=` namespace suffix off the token field.
///     Its sibling is today's `parseOldLockOwner` with its undefined case.
/// Why:
///     A target that is not a complete owner record counts as held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOldLockOwner(target: string): LockOwner | undefined { ... }
/// ```
fn parse_owner(target: &str) -> Option<LockOwner> {
    let parts: Vec<&str> = target.split(' ').collect();
    if parts.len() != OWNER_FIELD_COUNT {
        return None;
    }
    if parts[0] != "mvm-run-commit-lock" {
        return None;
    }
    // What: the process field without its `pid=` prefix, or nothing when it lacks one.
    // Why:  a target without that prefix is not a complete owner record.
    let pid_text: &str = parts[1].strip_prefix("pid=")?;
    // What: the start field without its `start=` prefix, or nothing when it lacks one.
    // Why:  a target without that prefix is not a complete owner record.
    let start: &str = parts[2].strip_prefix("start=")?;
    // What: the token field without its `token=` prefix, or nothing when it lacks one.
    // Why:  a target without that prefix is not a complete owner record.
    let token_text: &str = parts[3].strip_prefix("token=")?;
    let Ok(pid) = pid_text.parse::<i64>() else {
        return None;
    };
    if pid <= 0 || pid > MAX_SAFE_INTEGER {
        return None;
    }
    // What: the token text after the `@ns=` separator, mapped to owned text.
    // Why:  the namespace is kept only when the token field carries it.
    let namespace: Option<String> = token_text
        .split_once(OWNER_NAMESPACE_SEPARATOR)
        .map(owned_after_separator);
    // What: the parsed old owner record, wrapping its pid, start tick and namespace.
    // Why:  the liveness check reads all three fields.
    return Some(LockOwner {
        pid,
        start: start.to_owned(),
        namespace,
    });
}

/// Say whether one parsed old owner still lives,
/// as today's `oldLockOwnerIsAlive` decides.
/// What:
///     `fn owner_lives(owner: &LockOwner) -> bool` answers the shared liveness check,
///     treating a check that cannot tell as alive.
///     Its sibling is today's `oldLockOwnerIsAlive`.
/// Why:
///     Only an owner proved gone lets the next caller replace its old link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function oldLockOwnerIsAlive(owner) { return await ownerProcessIsAlive(owner).catch(() => true); }
/// ```
fn owner_lives(owner: &LockOwner) -> bool {
    // What: the liveness answer of the shared check, or true when it cannot tell.
    // Why:  an unreadable process state counts as alive, keeping the lock.
    return process_of_an_owner_is_alive(
        owner.pid,
        owner.start.as_str(),
        owner.namespace.as_deref(),
    )
    .unwrap_or(true);
}

/// Say whether an old lock whose owner lives in another process namespace is older than any machine of its run.
/// What:
///     `fn foreign_owner_lock_is_over(owner, path)` answers false when the owner recorded no namespace or this process's own namespace,
///     and otherwise judges the link's modification time against the one-day bound,
///     answering true when the link is gone meanwhile.
///     Its sibling is today's `foreignOwnerLockIsOver`.
/// Why:
///     A sandbox killed in another namespace never removes its old link,
///     so its provider ends the machine after one day and the next run may replace the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function foreignOwnerLockIsOver(owner, path) { ... }
/// ```
fn foreign_owner_lock_is_over(
    owner: &LockOwner,
    path: &Path,
) -> Result<bool, ()> {
    // What: the namespace the owner recorded, or nothing when the target carries none.
    // Why:  a lock without a namespace is judged by its process alone, as today's program does.
    let Some(namespace) = owner.namespace.as_deref() else {
        return Ok(false);
    };
    // What: this process's own PID namespace link text.
    // Why:  a lock of this same namespace is judged by its process alone.
    if namespace == process_namespace().as_str() {
        return Ok(false);
    }
    let metadata = match fs::symlink_metadata(path) {
        Ok(found) => found,
        // What: an absent link means its owner removed it meanwhile.
        // Why:  the next attempt can make a fresh lock file.
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(true);
        }
        Err(_) => return Err(()),
    };
    let mtime_ms: i64 = metadata
        .mtime()
        .saturating_mul(MILLISECONDS_PER_SECOND)
        .saturating_add(metadata.mtime_nsec() / NANOSECONDS_PER_MILLISECOND);
    return Ok((system_clock_ms() - mtime_ms) > FOREIGN_OWNER_LOCK_LASTS_MS);
}

/// Say whether a new program may replace an old lock link's target.
/// What:
///     `fn old_link_target_may_be_taken_over(target, path)` parses the target text,
///     answers false when it is not an owner record,
///     and true when the owner is gone or its foreign lock outlasted one day.
///     Its sibling is today's `oldLockLinkMayBeTakenOver`.
/// Why:
///     A living old holder's lock is never removed by the new program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function oldLockLinkMayBeTakenOver({ path, target }): Promise<boolean> { ... }
/// ```
fn old_link_target_may_be_taken_over(
    target: &str,
    path: &Path,
) -> bool {
    let Some(owner) = parse_owner(target) else {
        return false;
    };
    if !owner_lives(&owner) {
        return true;
    }
    return foreign_owner_lock_is_over(&owner, path).unwrap_or(false);
}

/// Say whether an old lock link at one path may be replaced.
/// What:
///     `fn old_link_may_be_taken_over(path)` reads the link's target text
///     and answers the same question as `old_link_target_may_be_taken_over`.
///     Its sibling is today's check inside `replaceOldLockLink`.
/// Why:
///     The first check avoids taking the folder lock when the holder still lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function oldLockLinkMayBeTakenOverPath(path: string): Promise<boolean> { ... }
/// ```
fn old_link_may_be_taken_over(path: &Path) -> bool {
    let Ok(target) = fs::read_link(path) else {
        return false;
    };
    // What: the link target as owned text.
    // Why:  the parse reads text that outlives the borrowed path.
    let target_text: String = target.to_string_lossy().into_owned();
    return old_link_target_may_be_taken_over(target_text.as_str(), path);
}

/// Open one lock file,
/// replacing a symbolic link an older lock left when its owner has gone.
/// What:
///     `fn open_lock_file(path: &Path) -> Result<File, OpenFailure>` opens the file read-write and creates it,
///     and on `ELOOP` checks the old link's owner,
///     removes the dead link under a kernel lock on the lock folder,
///     and tries again.
///     Its sibling is today's `openLockFile`.
/// Why:
///     Every caller must lock the same plain file inode for the kernel lock to keep them apart,
///     and a living old holder's lock is never removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function openLockFile(path: string, name: string): Promise<FileHandle> { ... }
/// ```
fn open_lock_file(path: &Path) -> Result<File, OpenFailure> {
    for _attempt in 0..LOCK_OPEN_ATTEMPTS {
        let opened: std::io::Result<File> = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path);
        match opened {
            Ok(file) => {
                // What: the open file holding the lock description.
                // Why:  returning it keeps the lock held by this process.
                return Ok(file);
            }
            Err(error) if error.raw_os_error() == Some(libc::ELOOP) => {
                if !old_link_may_be_taken_over(path) {
                    return Err(OpenFailure::Busy);
                }
                let Some(folder_path) = path.parent() else {
                    return Err(OpenFailure::Uncertain);
                };
                let Ok(folder) = File::open(folder_path) else {
                    return Err(OpenFailure::Uncertain);
                };
                // What: the kernel lock on the lock folder, serializing replacement of an old link.
                // Why:  two new callers must not remove the link and create two file inodes.
                if folder.lock().is_err() {
                    return Err(OpenFailure::Uncertain);
                }
                // What: the link target read again under the folder lock.
                // Why:  another caller may have replaced the link meanwhile.
                let rechecked = fs::read_link(path);
                match rechecked {
                    Ok(target) => {
                        // What: the rechecked target text as owned text.
                        // Why:  the parse reads text that outlives the borrowed path.
                        let target_text: String = target.to_string_lossy().into_owned();
                        if !old_link_target_may_be_taken_over(target_text.as_str(), path) {
                            return Err(OpenFailure::Busy);
                        }
                        // What: remove the old symbolic link left by the previous lock format.
                        // Why:  the next open creates a plain lock file at the same path.
                        let _ = fs::remove_file(path);
                    }
                    Err(read_error) if read_error.kind() == ErrorKind::NotFound => {}
                    Err(read_error) if read_error.raw_os_error() == Some(libc::EINVAL) => {}
                    Err(_) => return Err(OpenFailure::Uncertain),
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                // What: an absent lock folder or file cannot be created here.
                // Why:  the caller hands over rather than guessing.
                return Err(OpenFailure::Uncertain);
            }
            Err(_) => {
                // What: any other open failure is handed to the caller.
                // Why:  only an old link is safely replaced here.
                return Err(OpenFailure::Uncertain);
            }
        }
    }
    // What: reaching here means every attempt saw an old lock link it could not replace.
    // Why:  the caller receives an uncertain answer instead of a guessed lock.
    return Err(OpenFailure::Uncertain);
}

/// Say whether a live owner holds the lock of one name.
/// What:
///     `pub(crate) fn lock_is_held(home: &Path, name: &str) -> bool` opens the lock file,
///     tries the exclusive kernel lock without waiting,
///     and answers true when another description holds it or the file cannot be read,
///     and false when the file is absent or the lock was free.
///     Its sibling is today's `isRunCommitLockHeld`.
/// Why:
///     The background expiry sweep leaves alone any template disk whose local lock is held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isRunCommitLockHeld({ name }): Promise<boolean> { ... }
/// ```
pub(crate) fn lock_is_held(
    home: &Path,
    name: &str,
) -> bool {
    let path: PathBuf = lock_directory(home).join(format!("{name}.lock"));
    let opened: std::io::Result<File> = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path.as_path());
    let file: File = match opened {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return false,
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => {
            let Ok(target) = fs::read_link(path.as_path()) else {
                return true;
            };
            // What: the old link's target as owned text.
            // Why:  the parse reads text that outlives the borrowed path.
            let target_text: String = target.to_string_lossy().into_owned();
            let Some(owner) = parse_owner(target_text.as_str()) else {
                return true;
            };
            return owner_lives(&owner);
        }
        Err(_) => return true,
    };
    return match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            false
        }
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(_)) => true,
    };
}

/// Acquire the local lock of one run name.
/// What:
///     `pub(crate) fn acquire(home: &Path, name: &str) -> AcquireLock` creates the lock folder,
///     opens the lock file and takes its exclusive kernel lock without waiting.
///     Its sibling is today's `acquireRunCommitLock`.
/// Why:
///     Today's remove-template refuses while a live run of the name holds this lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function acquireRunCommitLock({ name }): Promise<RunCommitMachineLock> { ... }
/// ```
pub(crate) fn acquire(
    home: &Path,
    name: &str,
) -> AcquireLock {
    let directory: PathBuf = lock_directory(home);
    if fs::create_dir_all(directory.as_path()).is_err() {
        return AcquireLock::Uncertain;
    }
    let path: PathBuf = directory.join(format!("{name}.lock"));
    let file: File = match open_lock_file(path.as_path()) {
        Ok(found) => found,
        Err(OpenFailure::Busy) => return AcquireLock::Busy,
        Err(OpenFailure::Uncertain) => return AcquireLock::Uncertain,
    };
    return match file.try_lock() {
        Ok(()) => AcquireLock::Held {
            lock: RunCommitLock {
                file,
            },
        },
        Err(TryLockError::WouldBlock) => AcquireLock::Busy,
        Err(TryLockError::Error(_)) => AcquireLock::Uncertain,
    };
}

/// Release one held lock.
/// What:
///     `pub(crate) fn release(lock: &RunCommitLock)` unlocks its open file.
///     Its sibling is today's `asyncDispose` of the lock.
/// Why:
///     A finishing removal lets the next caller take the same name without closing its handle early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function release(lock) { await lock.file.close(); }
/// ```
pub(crate) fn release(lock: &RunCommitLock) {
    let _ = lock.file.unlock();
}
