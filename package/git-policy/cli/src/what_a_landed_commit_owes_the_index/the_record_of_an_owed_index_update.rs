//! What:
//!  The record of the index update one landed batch still owes:
//!  its shape,
//!  and how a batch's intent becomes one.
//! Why:
//!  Two files read this record and neither owns it:
//! the file that settles and removes it,
//!  and the file that decides which of its paths a commit leaves out.
//!  Held at the bottom of the folder,
//! it is what both name instead of naming each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const owed = owedOf(intent); // { seq, repository, gitDir, index, ref, old, new, paths, derived, cleanup }
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::WORK_DIRECTORY;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use serde_json::{
    Map,
    Value,
};
use std::path::{
    Path,
    PathBuf,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;

/// What:
///  The index update one landed batch still owes.
/// Why:
///   It is an intent's index obligations alone:
/// which index,
///  from which branch value to which commit,
/// and which paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Owed = { seq; repository; gitDir; index; ref; old; new; paths; derived; cleanup };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Owed {
    /// The batch whose landing owes the update.
    pub seq: u64,
    /// The worktree root whose index the batch updates.
    pub repository: PathBuf,
    /// The worktree's own Git directory,
    /// which holds this record.
    pub git_dir: PathBuf,
    /// The index file the update belongs to.
    pub index: PathBuf,
    /// The branch,
    /// for a message that names it,
    /// in the form a person can type.
    pub reference: String,
    /// The branch before the batch.
    pub old: String,
    /// The commit the batch landed.
    pub new: String,
    /// The paths whose entries the batch updates,
    /// as the bytes Git listed:
    /// a file name that is not text is still a file name.
    pub paths: Vec<Vec<u8>>,
    /// Whether the paths are every path that differs between `old` and `new`.
    pub derived: bool,
    /// Whether the commit concluded a merge,
    /// cherry-pick or revert,
    /// whose unmerged entries it may clear once its state is gone.
    pub cleanup: bool,
    /// The corrections this landing still owes the files on disk:
    /// each path,
    /// the object name of the bytes read there
    /// and the object name of the bytes the commit holds.
    pub corrections: Vec<crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::CorrectionDebt>,
}

/// What:
///  The record of an intent's owed index update.
/// Why:
///   The landing writes it from the intent it already has;
/// the fields are the ones a repair reads,
/// and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// owedOf(intent)
/// ```
pub fn of_intent(intent: &Intent) -> Owed {
    return Owed {
        seq: intent.seq,
        repository: intent.repository.clone(),
        git_dir: intent.git_dir.clone(),
        index: intent.index.clone(),
        reference: intent.reference.spoken(),
        old: intent.old.clone(),
        new: intent.new.clone(),
        paths: intent.paths.clone(),
        derived: intent.derived,
        cleanup: intent.cleanup.is_some(),
        corrections: intent.corrections.clone(),
    };
}

/// The record format version.
pub const OWED_VERSION: u64 = 1;

/// The extension of one record;
/// the stem is the batch number.
pub const OWED_EXTENSION: &str = "owed";

/// The folder of the records below the work directory of the Git directory.
const OWED_FOLDER: &str = "owed";

/// The folder of the owed records of one worktree.
pub fn directory_of(git_dir: &Path) -> PathBuf {
    return git_dir.join(WORK_DIRECTORY).join(OWED_FOLDER);
}

/// The path of one record.
pub fn path_of(
    git_dir: &Path,
    seq: u64,
) -> PathBuf {
    return directory_of(git_dir).join(format!("{seq}.{OWED_EXTENSION}"));
}

/// The text of a record.
pub(crate) fn encode(owed: &Owed) -> String {
    let mut fields: Map<String, Value> = Map::new();
    fields.insert(String::from("v"), Value::from(OWED_VERSION));
    fields.insert(String::from("seq"), Value::from(owed.seq));
    // A path need not be text, so every path field holds the bytes beside the text the older records carry.
    crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::write_field(
        &mut fields,
        "repository",
        owed.repository.as_path(),
    );
    crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::write_field(
        &mut fields,
        "gitDir",
        owed.git_dir.as_path(),
    );
    crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::write_field(
        &mut fields,
        "index",
        owed.index.as_path(),
    );
    fields.insert(String::from("ref"), Value::from(owed.reference.clone()));
    fields.insert(String::from("old"), Value::from(owed.old.clone()));
    fields.insert(String::from("new"), Value::from(owed.new.clone()));
    // A path of the batch need not be text, so the record holds each one's bytes.
    let mut paths_as_bytes: Vec<String> = Vec::with_capacity(owed.paths.len());
    for path in &owed.paths {
        paths_as_bytes.push(crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_bytes(
            path.as_slice(),
        ));
    }
    fields.insert(String::from("pathsHex"), Value::from(paths_as_bytes));
    fields.insert(String::from("derived"), Value::from(owed.derived));
    fields.insert(String::from("cleanup"), Value::from(owed.cleanup));
    fields.insert(String::from("corrections"), Value::from(crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::correction_debts_json(owed.corrections.as_slice())));
    return format!("{}\n", Value::Object(fields));
}

/// The record a file's text holds,
/// or why it holds none.
fn decode(text: &str) -> Result<Owed, String> {
    let value: Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(format!("the record is not JSON: {error}")),
    };
    if value.get("v").and_then(Value::as_u64) != Some(OWED_VERSION) {
        return Err(String::from("the record has an unsupported version"));
    }
    let Some(seq) = value.get("seq").and_then(Value::as_u64) else {
        return Err(String::from("the record names no batch"));
    };
    let Some(new) = field_text(&value, "new") else {
        return Err(String::from("the record names no landed commit"));
    };
    let index: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::read_field(&value, "index")?;
    let repository: PathBuf =
        crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::read_field(&value, "repository")?;
    let git_dir: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::read_field(&value, "gitDir")?;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in value
        .get("pathsHex")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(digits) = entry.as_str() else {
            return Err(String::from("the record holds a path that is not text"));
        };
        let Some(path) = crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::path_of_hex(digits) else {
            return Err(String::from(
                "the record holds a path whose bytes do not decode",
            ));
        };
        paths.push(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(path.as_path()).to_vec());
    }
    return Ok(Owed {
        seq,
        repository,
        git_dir,
        index,
        reference: field_text(&value, "ref").unwrap_or_default(),
        old: field_text(&value, "old").unwrap_or_default(),
        new,
        paths,
        derived: value
            .get("derived")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        // A record written before the cleanup word names no concluded operation.
        cleanup: value
            .get("cleanup")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        corrections: crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::correction_debts_of_json(
            value
                .get("corrections")
                .and_then(Value::as_str)
                .unwrap_or("[]"),
        ),
    });
}

/// What:
///  Every owed record of one worktree,
/// in batch order,
/// with the ones that cannot be read said and left.
/// Why:
///   A record that cannot be read is no proof that nothing is owed,
/// so it is kept and named,
/// and the repair of what can be read goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordsOf(gitDir)
/// ```
pub fn records_of(git_dir: &Path) -> Vec<Owed> {
    return records_and_unreadable(git_dir).0;
}

/// The extension of a record whose obligation the landing finished.
/// It holds nothing,
/// and a command that meets one removes it:
/// the rename to it is what says the obligation ended,
/// so a kill between the installation of the index and the rename leaves a record that is still owed,
/// never one that is owed and already settled.
pub const SETTLED_EXTENSION: &str = "settled";

/// What:
///  The owed records of one worktree,
/// and how many records are there that cannot be read.
/// Why:
///   A record that exists and cannot be read is still an obligation:
/// a caller that took an empty list for "nothing is owed" would leave the entries it names unprotected.
/// The count tells the caller how many it could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordsAndUnreadable(gitDir) // [records, unreadable]
/// ```
pub fn records_and_unreadable(git_dir: &Path) -> (Vec<Owed>, usize) {
    let listing: Listing = listing_of(git_dir);
    // The remains of a settled obligation: nothing is owed, and it goes.
    for path in &listing.settled {
        let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
    }
    for (path, clause) in &listing.unreadable {
        service_error_line(
            format!(
                "the record of an owed index update at {} {clause}",
                path.display()
            )
            .as_str(),
        );
    }
    return (listing.records, listing.unreadable.len());
}

/// What:
///  The owed records of one worktree and every record here that cannot be read,
/// with the reason,
/// read without removing the remains of a settled obligation and without saying anything.
/// Why:
///   A report of what stands on disk changes nothing and reads no journal,
/// so it takes the records as they are:
/// a caller that removed the settled names or wrote log lines would report on a folder it had just changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordsAndUnreadableReadOnly(gitDir) // [records, [[path, reason], ...]]
/// ```
pub fn records_and_unreadable_read_only(git_dir: &Path) -> (Vec<Owed>, Vec<(PathBuf, String)>) {
    let listing: Listing = listing_of(git_dir);
    return (listing.records, listing.unreadable);
}

/// What:
///  One reading of the folder of owed records:
/// the records it holds,
/// the records that cannot be read with their reason,
/// and the remains of the obligations that ended.
/// Why:
///   The service settles what it reads and a report only names it,
/// and both start from the same listing,
/// so the folder is read one way and the two callers differ in what they do about it.
struct Listing {
    /// The owed records,
    /// in batch order.
    records: Vec<Owed>,
    /// The records that cannot be read,
    /// in the order the folder lists them,
    /// each with the clause that says what the read found.
    unreadable: Vec<(PathBuf, String)>,
    /// The names of the obligations that ended and are left to a command to remove.
    settled: Vec<PathBuf>,
}

/// What:
///  The folder of owed records of one Git directory,
/// read once into the shapes a caller acts on.
/// Why:
///   Every record here is read as a plain file under a ceiling,
/// so a name a person or a program swapped for a pipe answers at once instead of waiting,
/// and a file past the ceiling is refused with its path named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listingOf(gitDir): { records, unreadable, settled }
/// ```
fn listing_of(git_dir: &Path) -> Listing {
    let mut listing: Listing = Listing {
        records: Vec::new(),
        unreadable: Vec::new(),
        settled: Vec::new(),
    };
    let Ok(entries) = std::fs::read_dir(directory_of(git_dir)) else {
        return listing;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        match path.extension().and_then(std::ffi::OsStr::to_str) {
            Some(OWED_EXTENSION) => {}
            Some(SETTLED_EXTENSION) => {
                listing.settled.push(path);
                continue;
            }
            _ => continue,
        }
        match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path()).map(decode_text) {
            // Every reader uses the batch number to find the file again.
            // A misplaced copy must never give the service permission to remove another batch's file.
            Ok(Ok(owed)) if path == path_of(git_dir, owed.seq) => listing.records.push(owed),
            Ok(Ok(owed)) => listing.unreadable.push((
                path,
                format!("names batch {} in a file with a different name and is kept", owed.seq),
            )),
            Ok(Err(reason)) => listing
                .unreadable
                .push((path, format!("holds none and is kept: {reason}"))),
            Err(error) => listing
                .unreadable
                .push((path, format!("cannot be read ({error}) and is kept"))),
        }
    }
    listing.records.sort_by_key(batch_number_of);
    return listing;
}

/// What:
///  Whether the operating system specifically reported a missing entry at this absolute path.
/// Why:
///  The service may run in a different directory.
///  Following a dangling link hides an existing entry,
///  and an access error leaves its existence unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!isAbsolute(path)) return false;
/// try { lstatSync(path); return false; } catch (error) { return error.code === 'ENOENT'; }
/// ```
pub(crate) fn index_entry_is_absent(path: &Path) -> bool {
    // What:
    //  `matches!` gives one boolean. The guard after `if` tests the error inside `Err`.
    // Why:
    //  The report and the service require the same positive evidence of absence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isAbsolute(path) && missingFromDirectory(path);
    // ```
    return path.is_absolute()
        && matches!(std::fs::symlink_metadata(path), Err(error) if error.kind() == std::io::ErrorKind::NotFound);
}

/// What:
///  The text of one field of a record,
/// nothing when it holds no text there.
/// Why:
///  `decode` reads most of its fields by name through this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fieldText = (record, key) => typeof record[key] === 'string' ? record[key] : undefined;
/// ```
fn field_text(
    value: &Value,
    key: &str,
) -> Option<String> {
    return value.get(key).and_then(Value::as_str).map(str::to_string);
}

/// What a record's file holds,
/// decoded.
fn decode_text(text: String) -> Result<Owed, String> {
    return decode(text.as_str());
}

/// The batch number a record is kept under,
/// which orders the records of one worktree.
fn batch_number_of(owed: &Owed) -> u64 {
    return owed.seq;
}

/// The batch number a journal file names,
/// read from its own name.
pub fn batch_number_of_path(path: &Path) -> String {
    return match path.file_stem() {
        Some(stem) => stem.to_string_lossy().into_owned(),
        None => String::new(),
    };
}
