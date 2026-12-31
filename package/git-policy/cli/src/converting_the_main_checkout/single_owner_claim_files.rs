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
//!  the private file every write goes through,
//!  and the directory sync that keeps a published claim after a crash.
//!  Every write of a claim goes through here,
//!  so the one place a claim's text is written is the one place its durability is.
//!
//! Files beside this one,
//!  and why the claim is not one file:
//!  `single_owner_claim_record.rs` holds the text of one claim file,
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

/// The record a claim file's text holds,
///  and the text an owner's record is written as.
use crate::converting_the_main_checkout::single_owner_claim_record::{
    ClaimPurpose,
    ClaimRecord,
    PURPOSE_PREFIX,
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
/// The counter that keeps two temporary files of one process apart,
///  and its ordering.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Distinguishes the temporary files of claims taken by one process at the same instant.
static TEMPORARY_COUNTER: AtomicU64 = AtomicU64::new(0);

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

/// Every generation of `prefix` in `directory`,
/// ascending.
pub(crate) fn generations(
    directory: &Path,
    prefix: &OsStr,
) -> Result<Vec<u64>, MigrateError> {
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

/// The writer alone may read the owner record.
/// Doctor verifies this mode before consulting it.
pub(crate) const CLAIM_FILE_MODE: u32 = 0o600;

/// The suffix of the note beside a claim that names what the claim is for.
/// Why:
///  The claim file itself keeps the text every released version reads,
///  and the note goes with the claim and names the same owner.
pub(crate) const PURPOSE_NOTE_SUFFIX: &str = ".purpose";

/// The first line of the note beside a claim that names what the claim is for.
const PURPOSE_NOTE_HEADER: &str = "monochromatic-git-policy-cli owner-claim-purpose v1";

/// The path of the note beside the claim at `claim_path`.
pub(crate) fn purpose_note_path(claim_path: &Path) -> PathBuf {
    let mut name: OsString = claim_path.as_os_str().to_os_string();
    name.push(PURPOSE_NOTE_SUFFIX);
    return PathBuf::from(name);
}

/// What:
///  One note's whole text for `record` and `purpose`,
///  or nothing for anything else,
///  which needs no note.
/// Why:
///  The note carries the owner's three fields beside the purpose,
///  so a reader ignores a note that names an earlier owner.
fn purpose_note_text(
    record: &ClaimRecord,
    purpose: ClaimPurpose,
) -> Option<String> {
    let ClaimRecord::Owned {
        pid,
        birth,
        namespace,
        ..
    } = record
    else {
        return None;
    };
    let word: &str = purpose.word()?;
    return Some(format!(
        "{PURPOSE_NOTE_HEADER}\npid={pid}\nbirth={birth}\nnamespace={}\n{PURPOSE_PREFIX}{word}\n",
        namespace.as_deref().unwrap_or("-")
    ));
}

/// What:
///  The owner and purpose a note's text holds,
///  or nothing when the text is not a note of this command.
/// Why:
///  A reader that checks the owner against the claim ignores a malformed note or one of an earlier owner.
fn decode_purpose_note(text: &str) -> Option<(ClaimRecord, ClaimPurpose)> {
    let mut lines = text.lines();
    if lines.next()? != PURPOSE_NOTE_HEADER {
        return None;
    }
    let pid: i64 = lines.next()?.strip_prefix("pid=")?.parse().ok()?;
    if pid <= 0 {
        return None;
    }
    let birth: String = lines.next()?.strip_prefix("birth=")?.to_string();
    if birth.is_empty() {
        return None;
    }
    let namespace: String = lines.next()?.strip_prefix("namespace=")?.to_string();
    let word: &str = lines.next()?.strip_prefix(PURPOSE_PREFIX)?;
    if lines.next().is_some() {
        return None;
    }
    let purpose: ClaimPurpose = ClaimPurpose::from_word(word)?;
    return Some((
        ClaimRecord::Owned {
            pid,
            birth,
            namespace: if namespace == "-" {
                None
            } else {
                Some(namespace)
            },
            forced_act_since: None,
        },
        purpose,
    ));
}

/// Remove the note beside `claim_path`,
/// and answer that none stood as its removal asks.
pub(crate) fn remove_purpose_note(claim_path: &Path) -> std::io::Result<()> {
    return match std::fs::remove_file(purpose_note_path(claim_path)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    };
}

/// What:
///  The purpose the note beside `claim_path` names for `record`,
///  or anything else when the note is missing,
///  malformed,
///  or names another owner.
/// Why:
///  A note of an earlier owner must never be taken for the present one,
///  and an unknown purpose is a refusal at once.
///
pub(crate) fn claim_purpose_of(
    claim_path: &Path,
    record: &ClaimRecord,
) -> ClaimPurpose {
    let ClaimRecord::Owned {
        pid,
        birth,
        namespace,
        ..
    } = record
    else {
        return ClaimPurpose::AnythingElse;
    };
    let bytes: Vec<u8> = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(
        purpose_note_path(claim_path).as_path(),
        SMALL_RECORD_LIMIT,
    ) {
        Ok(found) => found,
        Err(_error) => return ClaimPurpose::AnythingElse,
    };
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes.as_slice());
    let Some((note_record, purpose)) = decode_purpose_note(text.as_ref()) else {
        return ClaimPurpose::AnythingElse;
    };
    let ClaimRecord::Owned {
        pid: note_pid,
        birth: note_birth,
        namespace: note_namespace,
        ..
    } = note_record
    else {
        return ClaimPurpose::AnythingElse;
    };
    if note_pid == *pid && note_birth == *birth && note_namespace == *namespace {
        return purpose;
    }
    return ClaimPurpose::AnythingElse;
}

/// What:
///  Write the note beside `claim_path` for `record` and `purpose`,
///  or remove the note for anything else.
/// Why:
///  The note names the owner the claim names,
///  and a claim with no purpose leaves no note behind.
///
pub(crate) fn write_purpose_note(
    directory: &Path,
    claim_path: &Path,
    record: &ClaimRecord,
    purpose: ClaimPurpose,
) -> std::io::Result<()> {
    let Some(text) = purpose_note_text(record, purpose) else {
        return remove_purpose_note(claim_path);
    };
    let note_path: PathBuf = purpose_note_path(claim_path);
    let private: PathBuf = write_private_text(directory, text.as_str())?;
    if let Err(error) = std::fs::rename(&private, note_path.as_path()) {
        let _removed: std::io::Result<()> = std::fs::remove_file(&private);
        return Err(error);
    }
    return sync_directory(directory);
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

/// The claim file's record,
/// or nothing when the file is gone,
/// or an error when it is not a claim of this command.
pub(crate) fn read_record(path: &Path) -> Result<Option<ClaimRecord>, MigrateError> {
    let bytes: Vec<u8> =
        match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path, SMALL_RECORD_LIMIT) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(MigrateError::io("read the claim", path, &error)),
        };
    return match crate::converting_the_main_checkout::single_owner_claim_record::decode(
        String::from_utf8_lossy(bytes.as_slice()).as_ref(),
    ) {
        Some(record) => Ok(Some(record)),
        None => Err(MigrateError::Journal(format!(
            "{} is not a claim file this command wrote, so it cannot tell whether another command is working here; nothing was changed. Look at the file: if no monochromatic-git-policy-cli command is running on this item, remove it and run the command again",
            path.display()
        ))),
    };
}

/// The most bytes of a claim file that are read.
const SMALL_RECORD_LIMIT: u64 = 4096;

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
///  [`rewrite_as_released`] with a call `between_the_two_writes` between removing the note and replacing the claim.
/// Why:
///  A control enters that moment through the seam rather than a pause,
///  so it can show what a reader of the slot sees while another removal gives its claim back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteAsReleasedSeamed(directory: string, path: string, between: () => void): void {
///   removePurposeNote(path); between(); write(private(Released)); rename(private, path); sync(directory);
/// }
/// ```
pub(crate) fn rewrite_as_released_seamed(
    directory: &Path,
    path: &Path,
    between_the_two_writes: &mut dyn FnMut(),
) -> std::io::Result<()> {
    remove_purpose_note(path)?;
    between_the_two_writes();
    let private: PathBuf = write_private(directory, &ClaimRecord::Released)?;
    if let Err(error) = std::fs::rename(&private, path) {
        let _removed: std::io::Result<()> = std::fs::remove_file(&private);
        return Err(error);
    }
    return sync_directory(directory);
}
