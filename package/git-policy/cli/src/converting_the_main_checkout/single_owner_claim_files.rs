//! What:
//!  The numbered claim files one item's claims are kept in:
//!  `<prefix>.<generation>` beside it,
//!  each made whole in a private temporary file and published with one exclusive `link`,
//!  read back through the same bound a record of this command has,
//!  and a released claim rewritten in place by a rename.
//! Why:
//!  A claim is a file the kernel publishes for exactly one command,
//!  and the words that make that true are a job of their own:
//!  the generation a name holds,
//!  the private file every claim write goes through,
//!  and the directory sync that keeps a published claim after a crash.
//!  The note beside a claim has its own writer in its sibling file,
//!  which flushes nothing because a power loss ends the owner it names.
//!
//! Files beside this one,
//!  and why the claim is not one file:
//!  `single_owner_claim_record.rs` holds the text of one claim file,
//!  `single_owner_claim_purpose_note.rs` holds the note that names its purpose,
//!  `single_owner_claim_liveness.rs` decides whether the owner a record names still runs,
//!  and `single_owner_claim.rs` takes the claim and gives it back.
//!  `rust/max-lines` splits the claim by role,
//!  and the files a claim lives in are the role a reader can hold alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const generations = (directory: string, prefix: string): number[] => { /* ... */ };
//! const publishNew = (directory: string, target: string, record: ClaimRecord): void => { /* ... */ };
//! ```

/// The note beside a claim that names its purpose,
///  which its release removes after the claim is released.
use crate::converting_the_main_checkout::single_owner_claim_purpose_note::remove_purpose_note;
/// The record a claim file's text holds,
///  the shared mode,
///  read bound and temporary-file counter,
///  and the text an owner's record is written as.
use crate::converting_the_main_checkout::single_owner_claim_record::{
    CLAIM_FILE_MODE,
    ClaimRecord,
    SMALL_RECORD_LIMIT,
    TEMPORARY_COUNTER,
    encode,
};
/// The refusal a claim fails with,
///  which names the item and what was being done to it.
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
/// The shared write steps:
///  the flush-and-sync of a written file,
///  and the sync of the directory that holds it.
use crate::converting_the_main_checkout::subvolume_file_write_steps::{
    sync_directory_to_disk,
    write_all_then_sync,
};
/// The newest generation of each item,
///  kept in the order of the items' names.
use std::collections::BTreeMap;
/// Borrowed and owned file names,
///  which a claim name is built from.
use std::ffi::{
    OsStr,
    OsString,
};
/// The bytes of a file name,
///  which the generation a name holds is read from.
use std::os::unix::ffi::OsStrExt;
/// The mode a private claim file is made with (`0o600`),
///  as an open option.
use std::os::unix::fs::OpenOptionsExt;
/// The paths a claim is laid out as.
use std::path::{
    Path,
    PathBuf,
};
/// The ordering the shared counter uses to keep two temporary files apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a single-threaded increment.
/// ```
use std::sync::atomic::Ordering;

/// The generation a directory entry names under `prefix`,
/// or nothing for any other name.
fn generation_of(
    name: &OsStr,
    prefix: &OsStr,
) -> Option<u64> {
    let digits: &[u8] = name
        .as_bytes()
        .strip_prefix(prefix.as_bytes())?
        .strip_prefix(b".")?;
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    return std::str::from_utf8(digits).ok()?.parse().ok();
}

#[cfg(test)]
thread_local! {
    /// What:
    ///  How many times this thread listed a folder of claims.
    /// Why:
    ///  A control of a look over many records compares this count with the count of a look over one,
    ///  which no clock of a busy computer can move.
    static FOLDERS_LISTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The number of claim folders this thread has listed so far.
#[cfg(test)]
pub(crate) fn folders_listed_by_this_thread() -> usize {
    return FOLDERS_LISTED.get();
}

/// What:
///  The newest generation of every item with a claim in `directory`,
///  from one listing.
/// Why:
///  A caller that asks about many items of one folder would list the folder once per item with `generations`,
///  which is every item times every name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newestGenerations = (directory: string): Map<string, number> => { /* one readdir, the highest number per prefix */ };
/// ```
pub(crate) fn newest_generations(
    directory: &Path
) -> Result<BTreeMap<OsString, u64>, MigrateError> {
    #[cfg(test)]
    FOLDERS_LISTED.set(FOLDERS_LISTED.get() + 1);
    let entries: std::fs::ReadDir = match std::fs::read_dir(directory) {
        Ok(listing) => listing,
        Err(error) => return Err(MigrateError::io("list the claims in", directory, &error)),
    };
    let mut newest: BTreeMap<OsString, u64> = BTreeMap::new();
    for result in entries {
        let name: OsString = match result {
            Ok(entry) => entry.file_name(),
            Err(error) => {
                return Err(MigrateError::io("read a claim name in", directory, &error));
            }
        };
        // The digits of a generation hold no dot, so the last dot is the only place a prefix can end.
        let Some(dot) = name
            .as_bytes()
            .iter()
            .rposition(|byte| return *byte == b'.')
        else {
            continue;
        };
        let Some(before_the_dot) = name.as_bytes().get(..dot) else {
            continue;
        };
        let prefix: &OsStr = OsStr::from_bytes(before_the_dot);
        let Some(generation) = generation_of(name.as_os_str(), prefix) else {
            continue;
        };
        match newest.get_mut(prefix) {
            Some(known) => *known = (*known).max(generation),
            None => {
                newest.insert(prefix.to_os_string(), generation);
            }
        }
    }
    return Ok(newest);
}

/// Every generation of `prefix` in `directory`,
/// ascending.
pub(crate) fn generations(
    directory: &Path,
    prefix: &OsStr,
) -> Result<Vec<u64>, MigrateError> {
    #[cfg(test)]
    FOLDERS_LISTED.set(FOLDERS_LISTED.get() + 1);
    let entries: std::fs::ReadDir = match std::fs::read_dir(directory) {
        Ok(listing) => listing,
        Err(error) => return Err(MigrateError::io("list the claims in", directory, &error)),
    };
    let mut found: Vec<u64> = Vec::new();
    for result in entries {
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                return Err(MigrateError::io("read a claim name in", directory, &error));
            }
        };
        if let Some(generation) = generation_of(entry.file_name().as_os_str(), prefix) {
            found.push(generation);
        }
    }
    found.sort_unstable();
    return Ok(found);
}

/// The path of one generation.
pub(crate) fn path_of(
    directory: &Path,
    prefix: &OsStr,
    generation: u64,
) -> PathBuf {
    let mut name: OsString = prefix.to_os_string();
    name.push(format!(".{generation}"));
    return directory.join(name);
}

/// Write `text` into a new private file beside the claims,
/// synchronized,
/// and return its path.
fn write_private_text(
    directory: &Path,
    text: &str,
) -> std::io::Result<PathBuf> {
    let unique: u64 = TEMPORARY_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos(),
        Err(_) => 0,
    };
    let path: PathBuf = directory.join(format!(
        ".cli-git-claim.tmp.{}.{nanos}.{unique}",
        std::process::id()
    ));
    let mut file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(CLAIM_FILE_MODE)
        .open(&path)?;
    // The flush is the shared step's, so a call that keeps its writes in memory (
    // `subvolume_file_write_steps::WritesKeptInMemory`,
    // which a stand-in platform installs for a control that simulates a kill in the process) keeps this one too,
    // and a release build always flushes.
    let written: std::io::Result<()> = write_all_then_sync(&mut file, text.as_bytes());
    if let Err(error) = written {
        let _removed: std::io::Result<()> = std::fs::remove_file(&path);
        return Err(error);
    }
    return Ok(path);
}

/// Write `record` into a new private file beside the claims,
/// synchronized,
/// and return its path.
fn write_private(
    directory: &Path,
    record: &ClaimRecord,
) -> std::io::Result<PathBuf> {
    return write_private_text(directory, encode(record).as_str());
}

/// Make the directory's new entry durable,
/// as the shared step does.
fn sync_directory(directory: &Path) -> std::io::Result<()> {
    return sync_directory_to_disk(directory);
}

/// Publish `record` as `target` without replacing anything:
/// `AlreadyExists` when the generation exists.
pub(crate) fn publish_new(
    directory: &Path,
    target: &Path,
    record: &ClaimRecord,
) -> std::io::Result<()> {
    let private: PathBuf = write_private(directory, record)?;
    let linked: std::io::Result<()> = std::fs::hard_link(&private, target);
    let _removed: std::io::Result<()> = std::fs::remove_file(&private);
    linked?;
    return sync_directory(directory);
}

/// The claim file's record and the exact bytes it was read from,
/// or nothing when the file is gone,
/// or an error when it is not a claim of this command.
pub(crate) fn read_record_snapshot(
    path: &Path
) -> Result<Option<(ClaimRecord, Vec<u8>)>, MigrateError> {
    let bytes: Vec<u8> =
        match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path, SMALL_RECORD_LIMIT) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(MigrateError::io("read the claim", path, &error)),
        };
    return match crate::converting_the_main_checkout::single_owner_claim_record::decode(
        String::from_utf8_lossy(bytes.as_slice()).as_ref(),
    ) {
        Some(record) => Ok(Some((record, bytes))),
        None => Err(MigrateError::Journal(format!(
            "{} is not a claim file this command wrote, so it cannot tell whether another command is working here; nothing was changed. Look at the file: if no monochromatic-git-policy-cli command is running on this item, remove it and run the command again",
            path.display()
        ))),
    };
}

/// What:
///  One claim file as a taker read it:
///  its number,
///  its record,
///  and the exact bytes it held.
/// Why:
///  The bytes tell a file that still stands from one that was deleted and written again under the same number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimAsRead = { generation: number; record: ClaimRecord; bytes: Uint8Array };
/// ```
pub(crate) struct ClaimAsRead {
    /// The number in the file's name.
    pub(crate) generation: u64,
    /// Who the file names as owner.
    pub(crate) record: ClaimRecord,
    /// What the file held.
    bytes: Vec<u8>,
}

/// The claim files `existing` names,
/// in that order,
/// or nothing when one of them went since it was listed.
pub(crate) fn claims_as_read(
    directory: &Path,
    prefix: &OsStr,
    existing: &[u64],
) -> Result<Option<Vec<ClaimAsRead>>, MigrateError> {
    let mut read: Vec<ClaimAsRead> = Vec::with_capacity(existing.len());
    for generation in existing {
        let Some((record, bytes)) =
            read_record_snapshot(path_of(directory, prefix, *generation).as_path())?
        else {
            return Ok(None);
        };
        read.push(ClaimAsRead {
            generation: *generation,
            record,
            bytes,
        });
    }
    return Ok(Some(read));
}

/// What:
///  Whether the claim `target` stands,
///  every file of `read` still holds what was read,
///  and no other generation of `prefix` came.
/// Why:
///  `target` is one above the highest number read,
///  so a newer claim is among the others that came,
///  and so is a taker that began again at the first number after a collection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nothingElseChangedSince(directory, prefix, target, read): boolean;
/// ```
pub(crate) fn nothing_else_changed_since(
    directory: &Path,
    prefix: &OsStr,
    target: u64,
    read: &[ClaimAsRead],
) -> Result<bool, MigrateError> {
    let current: Vec<u64> = generations(directory, prefix)?;
    let another_came: bool = current.iter().any(|generation| {
        return *generation != target
            && !read
                .iter()
                .any(|known| return known.generation == *generation);
    });
    if another_came || !current.contains(&target) {
        return Ok(false);
    }
    for known in read {
        let path: PathBuf = path_of(directory, prefix, known.generation);
        match read_record_snapshot(path.as_path())? {
            Some((_record, bytes)) if bytes == known.bytes => {}
            _ => return Ok(false),
        }
    }
    return Ok(true);
}

/// Removes one claim file and the note beside it;
/// a file that is gone or stays changes no owner.
pub(crate) fn remove_generation(path: &Path) {
    let _removed: std::io::Result<()> = std::fs::remove_file(path);
    let _note: std::io::Result<()> = remove_purpose_note(path);
}

/// The claim file's record,
/// or nothing when the file is gone,
/// or an error when it is not a claim of this command.
pub(crate) fn read_record(path: &Path) -> Result<Option<ClaimRecord>, MigrateError> {
    return Ok(read_record_snapshot(path)?.map(|(record, _bytes)| return record));
}

/// What:
///  Replace the claim file at `path` by a record another process now owns,
///  through a new private file and a rename,
///  then make it durable.
/// Why:
///  A claim a forced removal's child takes over from the command that forked it must name the child,
///  and a rename puts the whole new record where the old one stood,
///  so no reader meets a half-written owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteAsOwned(directory: string, path: string, record: ClaimRecord): void;
/// ```
pub(crate) fn rewrite_as_owned(
    directory: &Path,
    path: &Path,
    record: &ClaimRecord,
) -> std::io::Result<()> {
    let private: PathBuf = write_private(directory, record)?;
    if let Err(error) = std::fs::rename(&private, path) {
        let _removed: std::io::Result<()> = std::fs::remove_file(&private);
        return Err(error);
    }
    return sync_directory(directory);
}

/// What:
///  The call [`rewrite_as_released`] makes at its seam when no control wants one.
/// Why:
///  A control arms the seam to hold the moment between the two writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doNothing(): void {}
/// ```
fn do_nothing() {}

/// What:
///  Replace the claim file at `path` by a released record through a new private file and a rename,
///  then make it durable.
/// Why:
///  A released claim lets the next command take the next generation at once,
///  and a control can hold the moment between the two writes through the seamed form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteAsReleased(directory: string, path: string): void {
///   rewriteAsReleasedSeamed(directory, path, () => {});
/// }
/// ```
pub(crate) fn rewrite_as_released(
    directory: &Path,
    path: &Path,
) -> std::io::Result<()> {
    return rewrite_as_released_seamed(directory, path, &mut do_nothing);
}

/// What:
///  [`rewrite_as_released`] with a call `between_the_two_writes`,
///  between replacing the claim and removing its note.
/// Why:
///  A control enters that moment through the seam rather than a pause,
///  so it can show what a reader of the slot sees
///  while another removal gives its claim back.
///  The released record goes into place first,
///  so a reader never sees a live owner without its note;
///  a note a kill leaves after the claim is released names an owner that holds no claim,
///  which readers disregard and the next taker clears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteAsReleasedSeamed(directory: string, path: string, between: () => void): void {
///   write(private(Released)); rename(private, path); sync(directory); between(); removePurposeNote(path);
/// }
/// ```
pub(crate) fn rewrite_as_released_seamed(
    directory: &Path,
    path: &Path,
    between_the_two_writes: &mut dyn FnMut(),
) -> std::io::Result<()> {
    let private: PathBuf = write_private(directory, &ClaimRecord::Released)?;
    if let Err(error) = std::fs::rename(&private, path) {
        let _removed: std::io::Result<()> = std::fs::remove_file(&private);
        return Err(error);
    }
    sync_directory(directory)?;
    between_the_two_writes();
    return remove_purpose_note(path);
}
