//! What:
//!  The note beside a claim that names what work the claim is for:
//!  its path,
//!  its text and decoder,
//!  its two writers,
//!  and the reader that tells whose purpose it names.
//! Why:
//!  A claim file keeps the text every released version reads,
//!  so the purpose stands in one note beside it.
//!  A taker links the note before its claim when none stands there,
//!  and writes the note again after its claim when one stands for another owner.
//!  The note is never flushed to disk,
//!  because a power loss takes its owner with it.
//!  A missing,
//!  empty or torn note reads as anything else,
//!  which the next command goes on from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const purpose = claimPurposeOf(claimPath, record);
//! const created = publishPurposeNoteIfAbsent(directory, claimPath, record, purpose);
//! ```

/// The record a claim file's text holds,
///  the mode a private claim file is made with,
///  the read bound,
///  and the counter that names temporary files.
use crate::converting_the_main_checkout::single_owner_claim_record::{
    CLAIM_FILE_MODE,
    ClaimPurpose,
    ClaimRecord,
    PURPOSE_PREFIX,
    SMALL_RECORD_LIMIT,
    TEMPORARY_COUNTER,
};
/// The refusal a claim fails with,
///  which names the item and what was being done to it.
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
/// The owned file name of a note path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string.
/// ```
use std::ffi::OsString;
/// The mode option a private note file is opened with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.openSync(path, 'wx', 0o600).
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// The borrowed and owned paths a note is named by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// The atomic counter and its ordering that keep two temporary notes of one process apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a module-level counter.
/// ```
use std::sync::atomic::Ordering;

/// The suffix of the note beside a claim that names what the claim is for.
/// Why:
///  The claim file itself keeps the text every released version reads,
///  and the note goes with the claim and names the same owner.
pub(crate) const PURPOSE_NOTE_SUFFIX: &str = ".purpose";

/// The first line of the note beside a claim that names what the claim is for.
const PURPOSE_NOTE_HEADER: &str = "monochromatic-git-policy-cli owner-claim-purpose v1";

/// What:
///  The path of the note beside the claim at `claim_path`.
/// Why:
///  Every reader and writer of a note finds it under the claim's own name
///  plus `.purpose`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function purposeNotePath(claimPath: string): string { return claimPath + '.purpose'; }
/// ```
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
///  A reader that checks the owner against the claim ignores a malformed note
///  or one of an earlier owner.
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

/// What:
///  Remove the note beside `claim_path`,
///  and answer that none stood as its removal asks.
/// Why:
///  A note belongs to the generation whose claim it names,
///  and a claim with no purpose leaves none behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removePurposeNote(claimPath: string): void {
///   try { unlinkSync(purposeNotePath(claimPath)); } catch (e) { if (e.code !== 'ENOENT') throw e; }
/// }
/// ```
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
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimPurposeOf(claimPath: string, record: OwnedRecord): Purpose {
///   const note = decodePurposeNote(readText(purposeNotePath(claimPath)));
///   return note && sameOwner(note.record, record) ? note.purpose : 'anything-else';
/// }
/// ```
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
///  Publish the note beside `claim_path` for `record` and `purpose`,
///  but only when no note stands there,
///  and answer whether this call linked its own note.
/// Why:
///  Two takers of one generation share the note's name,
///  so a rename over it before either wins the claim,
///  would destroy the note of the taker that wins.
///  An exclusive link keeps the note that stands,
///  and the winner writes its own after its claim stands
///  when the note names somebody else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishPurposeNoteIfAbsent(directory, claimPath, record, purpose): boolean {
///   const text = purposeNoteText(record, purpose); if (text === undefined) return false;
///   const privatePath = writeNotePrivateText(directory, text);
///   try { linkSync(privatePath, purposeNotePath(claimPath)); return true; }
///   catch (e) { if (e.code === 'EEXIST') return false; throw e; }
///   finally { unlinkSync(privatePath); }
/// }
/// ```
pub(crate) fn publish_purpose_note_if_absent(
    directory: &Path,
    claim_path: &Path,
    record: &ClaimRecord,
    purpose: ClaimPurpose,
) -> std::io::Result<bool> {
    let Some(text) = purpose_note_text(record, purpose) else {
        return Ok(false);
    };
    let note_path: PathBuf = purpose_note_path(claim_path);
    let private: PathBuf = write_note_private_text(directory, text.as_str())?;
    let linked: std::io::Result<()> = std::fs::hard_link(&private, note_path.as_path());
    let _removed: std::io::Result<()> = std::fs::remove_file(&private);
    return match linked {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    };
}

/// What:
///  Write the note beside `claim_path` for `record` and `purpose`,
///  or remove the note for anything else,
///  without flushing it to disk.
/// Why:
///  The note names the owner the claim names,
///  and a claim with no purpose leaves no note behind.
///  A power loss takes the note's owner with it,
///  so a flush of the note guards nothing another command needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePurposeNote(directory, claimPath, record, purpose): void {
///   const text = purposeNoteText(record, purpose);
///   if (text === undefined) return removePurposeNote(claimPath);
///   const privatePath = writeNotePrivateText(directory, text);
///   renameSync(privatePath, purposeNotePath(claimPath));
/// }
/// ```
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
    let private: PathBuf = write_note_private_text(directory, text.as_str())?;
    if let Err(error) = std::fs::rename(&private, note_path.as_path()) {
        let _removed: std::io::Result<()> = std::fs::remove_file(&private);
        return Err(error);
    }
    return Ok(());
}

/// What:
///  Link the note beside `claim_path` before its claim is published,
///  and answer whether this call linked its own note.
/// Why:
///  The claim's taker wraps a failed note write in the refusal that names the note path,
///  and a taker that loses the claim leaves the note it linked for the winner to replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishPurposeNoteBeforeClaim(directory, claimPath, record, purpose): boolean {
///   return publishPurposeNoteIfAbsent(directory, claimPath, record, purpose);
/// }
/// ```
/// # Errors
/// A note that cannot be written,
/// named as the claim module names it.
pub(crate) fn publish_purpose_note_before_claim(
    directory: &Path,
    claim_path: &Path,
    record: &ClaimRecord,
    purpose: ClaimPurpose,
) -> Result<bool, MigrateError> {
    return match publish_purpose_note_if_absent(directory, claim_path, record, purpose) {
        Ok(created) => Ok(created),
        Err(error) => Err(purpose_note_write_error(claim_path, &error)),
    };
}

/// What:
///  The refusal one failed write of the note beside `claim_path` answers with.
/// Why:
///  Both writers name the note path and the claim module's words,
///  so one place builds that refusal.
fn purpose_note_write_error(
    claim_path: &Path,
    error: &std::io::Error,
) -> MigrateError {
    return MigrateError::io(
        "write the claim's purpose note",
        purpose_note_path(claim_path).as_path(),
        error,
    );
}

/// What:
///  Make the note beside `claim_path` name `record` and `purpose`,
///  once the claim stands.
/// Why:
///  A note that already names this owner and purpose needs no second write,
///  and one that names another owner must be replaced before the taker returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensurePurposeNoteAfterClaim(directory, claimPath, record, purpose): void {
///   if (purpose !== 'anything-else' && claimPurposeOf(claimPath, record) === purpose) return;
///   writePurposeNote(directory, claimPath, record, purpose);
/// }
/// ```
/// # Errors
/// A note that cannot be written,
/// named as the claim module names it.
pub(crate) fn ensure_purpose_note_after_claim(
    directory: &Path,
    claim_path: &Path,
    record: &ClaimRecord,
    purpose: ClaimPurpose,
) -> Result<(), MigrateError> {
    let note_names_this_owner: bool =
        purpose.word().is_some() && claim_purpose_of(claim_path, record) == purpose;
    if note_names_this_owner {
        return Ok(());
    }
    return match write_purpose_note(directory, claim_path, record, purpose) {
        Ok(()) => Ok(()),
        Err(error) => Err(purpose_note_write_error(claim_path, &error)),
    };
}

/// What:
///  Write `text` into a new private note file beside the claims and return its path,
///  without flushing it to disk.
/// Why:
///  A private name keeps a reader from seeing a partly written note,
///  and no flush is needed because a power loss ends the owner the note names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNotePrivateText(directory: string, text: string): string {
///   const path = join(directory, `.cli-git-claim.tmp.${process.pid}.${nanos()}.${counter++}`);
///   writeFileSync(path, text, { flag: 'wx', mode: 0o600 }); return path;
/// }
/// ```
fn write_note_private_text(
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
    let written: std::io::Result<()> = std::io::Write::write_all(&mut file, text.as_bytes());
    if let Err(error) = written {
        let _removed: std::io::Result<()> = std::fs::remove_file(&path);
        return Err(error);
    }
    return Ok(path);
}
