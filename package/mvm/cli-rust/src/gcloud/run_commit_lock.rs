//! What:
//!     Holds and releases the local `run-commit` lock of one run name,
//!     and says whether another live caller holds one.
//! Why:
//!     Today's `remove-template` removes a disk a run left only while a live run of that name holds no lock,
//!     so this program holds the same lock link while it deletes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/run-commit-lock.ts
//! ```

/// Import the filesystem calls that create the lock folder,
/// make and read the symbolic link,
/// and remove a dead owner's link.
/// What:
///     `create_dir_all`,
/// `symlink`,
/// `read_link`,
/// `remove_file` and `symlink_metadata` are the standard library's file operations.
///     Their sibling `fs::write` creates plain files rather than links.
/// Why:
///     The lock is an atomic symbolic link whose target is the owner record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat, mkdir, readlink, symlink, unlink } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the error kind that reports an existing link or an absent one.
/// What:
///     `ErrorKind::AlreadyExists` names an existing path and `ErrorKind::NotFound` an absent one.
///     Its sibling `ErrorKind::PermissionDenied` is a path this account may not read.
/// Why:
///     Only those two kinds decide whether the lock is held or dead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const EEXIST = 'EEXIST'; const ENOENT = 'ENOENT';
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join the lock folder's segments.
/// Why:
///     The lock link stands under the account's mvm data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the inode reader of a link's metadata on Unix.
/// What:
///     `MetadataExt::ino` answers a filesystem object's inode number.
///     Its sibling `PermissionsExt` reads permission bits instead.
/// Why:
///     A dead owner's link is removed only when a second read finds the same inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const stat = await lstat(path); stat.ino
/// ```
use std::os::unix::fs::MetadataExt as _;

/// Import the Unix call that creates a symbolic link.
/// What:
///     `symlink(target, path)` creates a link at `path` pointing at `target`.
///     Its sibling `fs::write` would create a plain file instead.
/// Why:
///     Creating the link atomically tells whether another caller already holds the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlink } from 'node:fs/promises';
/// ```
use std::os::unix::fs::symlink;

/// Import the operating system random bytes for one lock token.
/// What:
///     `sixteen_random_bytes` fills sixteen bytes from the kernel's random source.
///     Its sibling is the request id builder that turns them into a UUID.
/// Why:
///     A fresh token identifies this acquisition of the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomBytes } from 'node:crypto';
/// ```
use crate::files_and_records_of_this_computer::os_random_bytes::sixteen_random_bytes;

/// Import the record reader and owner liveness check today's lock shares with provider records.
/// What:
///     `ProviderRecord` holds the process number,
/// start tick and PID namespace,
///     and `owner_is_alive` judges whether that owner still lives.
///     Their sibling is today's `ownerProcessIsAlive` that only takes those three fields.
/// Why:
///     A lock link whose owner is gone may be taken over,
/// exactly as today's program does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ownerProcessIsAlive } from '../process-owner.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::{
    ProviderRecord,
    owner_is_alive,
};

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

/// Folder name under mvm's data folder holding one lock link per machine,
/// copied from `LOCK_DIRECTORY_NAME` in `package/mvm/cli/src/backend/run-commit/run-commit-lock.ts:41`.
const LOCK_DIRECTORY_NAME: &str = "run-commit-locks";

/// Attempts to create the lock after removing a dead owner's link,
/// copied from `LOCK_ACQUIRE_ATTEMPTS` in `package/mvm/cli/src/backend/run-commit/run-commit-lock.ts:46`.
const LOCK_ACQUIRE_ATTEMPTS: u32 = 3;

/// Number of space-separated fields in a lock link target,
/// copied from `OWNER_FIELD_COUNT` in `package/mvm/cli/src/backend/run-commit/run-commit-lock.ts:51`.
const OWNER_FIELD_COUNT: usize = 4;

/// Separator inside the token field before the owner's process namespace,
/// copied from `OWNER_NAMESPACE_SEPARATOR` in `package/mvm/cli/src/backend/run-commit/run-commit-lock.ts:56`.
const OWNER_NAMESPACE_SEPARATOR: &str = "@ns=";

/// Largest safe JavaScript integer,
/// the bound today's `Number.isSafeInteger` puts on a lock's process number.
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// How long the lock of an owner in another process namespace keeps the next run waiting,
/// copied from `FOREIGN_OWNER_LOCK_LASTS_MS` in `package/mvm/cli/src/backend/run-commit/run-commit-lock.ts:74`.
const FOREIGN_OWNER_LOCK_LASTS_MS: i64 = 86_400_000;

/// Milliseconds in one second of a link's timestamp.
const MILLISECONDS_PER_SECOND: i64 = 1_000;

/// Nanoseconds in one millisecond of a link's timestamp.
const NANOSECONDS_PER_MILLISECOND: i64 = 1_000_000;

/// Lowercase hexadecimal digits of one byte,
/// used while writing one byte as two digits.
const HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";

/// One held lock link and the exact target text this process wrote.
/// What:
///     `RunCommitLock` holds the link's path and its owner text.
///     Its sibling is today's object with its `asyncDispose` method.
/// Why:
///     Disposal removes the link only while its target is still this acquisition's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitLock = { path: string; ownerText: string };
/// ```
pub(crate) struct RunCommitLock {
    /// Path of the symbolic link holding the lock.
    path: PathBuf,
    /// Owner text the link points at.
    owner_text: String,
}

/// What trying to acquire one lock answered.
/// What:
///     `Held` carries the lock this process now holds,
///     `Busy` says a live or unreadable owner holds it,
///     and `Uncertain` says the lock folder or link could not be read plainly.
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
    /// A live owner or an unreadable owner record holds the lock.
    Busy,
    /// The lock folder or an existing link could not be read plainly.
    Uncertain,
}

/// One owner record read from a lock link's target.
/// What:
///     `LockOwner` holds the owner's process number,
///     start tick and optional PID namespace.
///     Its sibling is today's parsed owner union with its unknown case.
/// Why:
///     Only a complete owner record can say whether the holder still lives.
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

/// Write one byte slice as lowercase hexadecimal text.
/// What:
///     `fn hex_of(bytes: &[u8]) -> String` writes two lowercase hex digits per byte.
///     Its sibling is the UUID formatter that adds hyphens.
/// Why:
///     Today's lock token is sixteen random bytes as thirty-two hex characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexOf(bytes: Uint8Array): string { return Buffer.from(bytes).toString('hex'); }
/// ```
fn hex_of(bytes: &[u8]) -> String {
    let mut text: String = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    return text;
}

/// Read one process's start tick from `/proc/<pid>/stat`,
/// or empty text.
/// What:
///     `fn process_start_id() -> String` reads this process's stat line,
///     skips the parenthesized name,
///     and answers the start field at index 19 of the fields after it.
///     Its sibling is today's `readProcessStartId`.
/// Why:
///     Today's lock owner text records the holder's start tick so a reused process number is not the owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readProcessStartId() { try { const text = readFileSync('/proc/self/stat', 'utf8'); const fields = text.slice(text.lastIndexOf(')') + 2).trim().split(' '); return fields.at(19) ?? ''; } catch { return ''; } }
/// ```
fn process_start_id() -> String {
    let Ok(text) = fs::read_to_string("/proc/self/stat") else {
        return String::new();
    };
    let Some(close) = text.rfind(')') else {
        return String::new();
    };
    let fields: &str = text[close + 2..].trim();
    return match fields.split_whitespace().nth(19) {
        Some(start) => start.to_owned(),
        None => String::new(),
    };
}

/// Read this process's PID namespace link,
/// or empty text.
/// What:
///     `fn process_namespace() -> String` reads the target of `/proc/self/ns/pid`.
///     Its sibling is today's `readProcessNamespace`.
/// Why:
///     Today's lock owner text records the holder's namespace when procfs exposes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readProcessNamespace() { try { return readlinkSync('/proc/self/ns/pid'); } catch { return ''; } }
/// ```
fn process_namespace() -> String {
    return match fs::read_link("/proc/self/ns/pid") {
        Ok(link) => link.to_string_lossy().into_owned(),
        Err(_) => String::new(),
    };
}

/// Parse one lock link's target as today's `parseOwnerText` does.
/// What:
///     `fn parse_owner(target: &str) -> Option<LockOwner>` requires exactly four space-separated fields,
///     the tag `mvm-run-commit-lock`,
///     the `pid=`,
/// `start=` and `token=` prefixes,
///     a positive safe-integer process number,
///     and splits an optional `@ns=` namespace suffix off the token field.
///     Its sibling is today's `parseOwnerText` with its unknown case.
/// Why:
///     A target that is not a complete owner record is treated as held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOwnerText(target: string): LockOwner | undefined { ... }
/// ```
fn parse_owner(target: &str) -> Option<LockOwner> {
    let parts: Vec<&str> = target.split(' ').collect();
    if parts.len() != OWNER_FIELD_COUNT {
        return None;
    }
    if parts[0] != "mvm-run-commit-lock" {
        return None;
    }
    let pid_text: &str = parts[1].strip_prefix("pid=")?;
    // What: the `?` operator returns nothing when the start field carries no `start=` prefix,
    // and otherwise unwraps the text after it.
    // Why:  a target without that prefix is not a complete owner record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!startField.startsWith('start=')) return { kind: 'unknown' };
    // ```
    let start: &str = parts[2].strip_prefix("start=")?;
    let token_text: &str = parts[3].strip_prefix("token=")?;
    let Ok(pid) = pid_text.parse::<i64>() else {
        return None;
    };
    if pid <= 0 || pid > MAX_SAFE_INTEGER {
        return None;
    }
    // What: the token text after the `@ns=` separator, mapped to owned text.
    // Why:  the namespace is kept only when the token field carries it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namespaceAt = tokenText.indexOf('@ns='); const namespaceId = namespaceAt === -1 ? undefined : tokenText.slice(namespaceAt + 4);
    // ```
    let namespace: Option<String> =
        token_text
            .split_once(OWNER_NAMESPACE_SEPARATOR)
            .map(|(_token, after)| {
                return after.to_owned();
            });
    return Some(LockOwner {
        pid,
        start: start.to_owned(),
        namespace,
    });
}

/// Say whether one parsed owner still lives,
/// as today's `ownerProcessIsAlive` decides.
/// What:
///     `fn owner_lives(owner: &LockOwner) -> bool` builds the three owner fields the shared check reads
///     and answers its verdict,
///     treating a check that cannot tell as alive.
///     Its sibling is today's `ownerProcessIsAlive`.
/// Why:
///     Only an owner proved gone lets the next caller take over its lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ownerProcessIsAlive({ pid, processStart, processNamespace }): Promise<boolean> { ... }
/// ```
fn owner_lives(owner: &LockOwner) -> bool {
    let record: ProviderRecord = ProviderRecord {
        name: String::new(),
        provider: String::new(),
        run_owned: false,
        computer: None,
        worktree: None,
        pid: owner.pid,
        process_start: owner.start.clone(),
        process_namespace: owner.namespace.clone(),
    };
    return owner_is_alive(&record).unwrap_or(true);
}

/// The folder holding the lock links of the account's mvm data folder.
/// What:
///     `fn lock_directory(home: &Path) -> PathBuf` joins `.local/share/mvm/run-commit-locks` onto home.
///     Its sibling is today's `DATA_DIR` plus `LOCK_DIRECTORY_NAME`.
/// Why:
///     The lock link path must be the exact path today's program reads and writes.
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

/// Say whether a live owner holds the lock of one name.
/// What:
///     `pub(crate) fn lock_is_held(home: &Path, name: &str) -> bool` reads the link of that name,
///     answers false only when it is absent,
/// and otherwise answers whether its owner lives,
///     treating an unreadable link or an unknown owner record as held.
///     Its sibling is today's `isRunCommitLockHeld`.
/// Why:
///     The background expiry sweep leaves alone any template disk whose local lock is held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isRunCommitLockHeld({ name }): Promise<boolean> { try { const target = await readlink(join(DATA_DIR, 'run-commit-locks', `${name}.lock`)); const owner = parseOwnerText(target); if (!owner) return true; return await ownerProcessIsAlive(owner); } catch (error) { if (error.code === 'ENOENT') return false; return true; } }
/// ```
pub(crate) fn lock_is_held(
    home: &Path,
    name: &str,
) -> bool {
    let path: PathBuf = lock_directory(home).join(format!("{name}.lock"));
    let target: String = match fs::read_link(path.as_path()) {
        Ok(found) => found.to_string_lossy().into_owned(),
        Err(error) if error.kind() == ErrorKind::NotFound => return false,
        Err(_) => return true,
    };
    let Some(owner) = parse_owner(target.as_str()) else {
        return true;
    };
    return owner_lives(&owner);
}

/// Say whether a lock whose owner lives in another process namespace is older than any machine of its run.
/// What:
///     `fn foreign_owner_lock_is_over(owner, path)` answers false when the owner recorded no namespace or this process's own namespace,
///     and otherwise judges the link's modification time against the one-day bound,
///     answering true when the link is gone meanwhile.
///     Its sibling is today's `foreignOwnerLockIsOver`.
/// Why:
///     A sandbox killed in another namespace never removes its link,
///     so its provider ends the machine after one day and the next run may take the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function foreignOwnerLockIsOver({ namespaceId, path }): Promise<boolean> { if (namespaceId === undefined || namespaceId === await readProcessNamespace()) return false; try { const link = await lstat(path); return Date.now() - link.mtimeMs > FOREIGN_OWNER_LOCK_LASTS_MS; } catch (error) { if (error.code === 'ENOENT') return true; throw error; } }
/// ```
fn foreign_owner_lock_is_over(
    owner: &LockOwner,
    path: &Path,
) -> Result<bool, ()> {
    // What: the namespace the owner recorded, or nothing when the target carries none.
    // Why:  a lock without a namespace is judged by its process alone, as today's program does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (namespaceId === undefined) return false;
    // ```
    let Some(namespace) = owner.namespace.as_deref() else {
        return Ok(false);
    };
    // What: this process's own PID namespace link text.
    // Why:  a lock of this same namespace is judged by its process alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (namespaceId === await readProcessNamespace()) return false;
    // ```
    if namespace == process_namespace().as_str() {
        return Ok(false);
    }
    let metadata = match fs::symlink_metadata(path) {
        Ok(found) => found,
        // What: an absent link means its owner removed it meanwhile.
        // Why:  the next attempt can make a fresh link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return true;
        // ```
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

/// Acquire the local lock of one run name.
/// What:
///     `pub(crate) fn acquire(home: &Path, name: &str) -> AcquireLock` creates the lock folder,
///     makes one fresh link pointing at this process's owner text,
///     and answers it held;
///     an existing link of a live or unknown owner answers busy,
///     and a dead owner's link is removed before another bounded attempt.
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
    let token: String = hex_of(&sixteen_random_bytes());
    let namespace: String = process_namespace();
    let namespace_suffix: String = if namespace.is_empty() {
        String::new()
    } else {
        format!("{OWNER_NAMESPACE_SEPARATOR}{namespace}")
    };
    let owner_text: String = format!(
        "mvm-run-commit-lock pid={} start={} token={token}{namespace_suffix}",
        std::process::id(),
        process_start_id()
    );
    for _attempt in 0..LOCK_ACQUIRE_ATTEMPTS {
        match symlink(owner_text.as_str(), path.as_path()) {
            Ok(()) => {
                return AcquireLock::Held {
                    lock: RunCommitLock {
                        path,
                        owner_text,
                    },
                };
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                let existing: String = match fs::read_link(path.as_path()) {
                    Ok(found) => found.to_string_lossy().into_owned(),
                    Err(read_error) if read_error.kind() == ErrorKind::NotFound => continue,
                    Err(_) => return AcquireLock::Uncertain,
                };
                let Some(owner) = parse_owner(existing.as_str()) else {
                    return AcquireLock::Busy;
                };
                let over: bool = match foreign_owner_lock_is_over(&owner, path.as_path()) {
                    Ok(answer) => answer,
                    Err(()) => return AcquireLock::Uncertain,
                };
                if owner_lives(&owner) && !over {
                    return AcquireLock::Busy;
                }
                let before = match fs::symlink_metadata(path.as_path()) {
                    Ok(found) => found.ino(),
                    Err(remove_error) if remove_error.kind() == ErrorKind::NotFound => continue,
                    Err(_) => return AcquireLock::Uncertain,
                };
                let after = match fs::symlink_metadata(path.as_path()) {
                    Ok(found) => found.ino(),
                    Err(remove_error) if remove_error.kind() == ErrorKind::NotFound => continue,
                    Err(_) => return AcquireLock::Uncertain,
                };
                if before != after {
                    continue;
                }
                match fs::remove_file(path.as_path()) {
                    Ok(()) => continue,
                    Err(remove_error) if remove_error.kind() == ErrorKind::NotFound => continue,
                    Err(_) => return AcquireLock::Uncertain,
                }
            }
            Err(_) => return AcquireLock::Uncertain,
        }
    }
    return AcquireLock::Busy;
}

/// Release one held lock link.
/// What:
///     `pub(crate) fn release(lock: &RunCommitLock)` reads the link's current target
///     and removes the link only when it still equals this acquisition's owner text.
///     Its sibling is today's `asyncDispose` of the lock.
/// Why:
///     Another caller's link,
/// if one replaced ours,
/// must be left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function release(lock) { try { if (await readlink(lock.path) !== lock.ownerText) return; await unlink(lock.path); } catch (error) { if (error.code !== 'ENOENT') throw error; } }
/// ```
pub(crate) fn release(lock: &RunCommitLock) {
    let current: String = match fs::read_link(lock.path.as_path()) {
        Ok(found) => found.to_string_lossy().into_owned(),
        Err(_) => return,
    };
    if current != lock.owner_text {
        return;
    }
    let _ = fs::remove_file(lock.path.as_path());
}
