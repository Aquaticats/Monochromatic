//! What:
//!  The values a commit's preparation and the service's landing share about the repository state they work on:
//! the base,
//!  the symbolic head,
//! the private index mode,
//! the sequencer conclusion,
//! the ref storage format and a policy-added path.
//! Why:
//!  The records the earlier transaction wrote into its registry (preparing,
//! prepared,
//! ref-updated,
//! landing and index-lock records) are gone with the transaction;
//! only the types the service route still passes between its steps remain.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Base = { kind: 'unborn' } | { kind: 'commit'; oid: string };
//! ```

/// What:
///  The stamp of a capture finished now:
/// nanoseconds of `CLOCK_MONOTONIC`,
/// zero where the platform has none.
/// Why:
///   That clock is the host's,
/// one for every process,
/// and never steps back,
/// so a capture made later by another wrapper process gets a larger stamp (`service_captures.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.hrtime.bigint()
/// ```
pub fn capture_stamp() -> u64 {
    #[cfg(unix)]
    {
        let mut now = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `clock_gettime` writes one `timespec` through a valid pointer.
        let read: i32 = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut now) };
        if read != 0 {
            return 0;
        }
        let seconds: u64 = u64::try_from(now.tv_sec).unwrap_or(0);
        let nanoseconds: u64 = u64::try_from(now.tv_nsec).unwrap_or(0);
        return seconds
            .saturating_mul(1_000_000_000)
            .saturating_add(nanoseconds)
            .max(1);
    }
    #[cfg(not(unix))]
    {
        return 0;
    }
}

/// What:
///  `Rc<[u8]>` is a shared handle to a byte string nothing may change,
///  as `Rc<String>` would be for text.
/// Why:
///   The bytes a correction replaced and the bytes it made are the pass's own,
///  so a record shares them instead of copying them,
///  and a `Vec<u8>` here would copy every corrected file a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedBytes = Uint8Array; // one array, handed to every reader
/// ```
use std::rc::Rc;

/// What:
///  The target at invocation,
///  or the expected old target of a landing.
/// Why:
///   An unborn branch has no commit;
///  compare-and-swap then expects the all-zero OID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparationBase = { kind: 'unborn' } | { kind: 'commit'; oid: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Base {
    /// The target names no commit yet.
    Unborn,
    /// The target names this commit.
    Commit(String),
}

/// What:
///  The symbolic `HEAD` target at invocation.
/// Why:
///   A branch switch between preparation and landing fails the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SymbolicHeadTarget = { kind: 'branch'; ref: string } | { kind: 'detached' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SymbolicHead {
    /// `HEAD` is symbolic to this ref,
    /// by the bytes Git printed for its name.
    Branch(crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName),
    /// `HEAD` is detached.
    Detached,
}

/// What:
///  How the commit selects its content.
/// Why:
///   Explicit-path commits build the tree from the base plus selected paths;
///  index commits use the captured index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TransactionMode = 'explicit-path' | 'index';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransactionMode {
    /// `git commit -- <paths>` with commit-only semantics.
    ExplicitPath,
    /// A commit of the index.
    Index,
}

/// What:
///  The commit kind that decides whether a moved target fails instead of replaying.
/// Why:
///   An amend or a conclusion cannot replay onto a moved branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConclusionKind = 'none' | 'amend' | 'merge' | 'cherry-pick' | 'revert';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Conclusion {
    /// An ordinary commit.
    None,
    /// `--amend`.
    Amend,
    /// The conclusion of a merge.
    Merge,
    /// The conclusion of a cherry-pick.
    CherryPick,
    /// The conclusion of a revert.
    Revert,
}

/// What:
///  The ref storage backend of the real repository.
/// Why:
///   The shadow ref snapshot and the conclusion pseudorefs differ by backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefStorageFormat = 'files' | 'reftable';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefFormat {
    /// Loose refs and `packed-refs`.
    Files,
    /// The reftable backend.
    Reftable,
}

/// What:
///  One policy-added path,
///  or one selected path whose worktree copy receives settled bytes:
///  its mode,
///  the blob before the commit,
///  and the bytes the commit lands.
/// Why:
///   After landing,
///  the worktree copy is replaced only while it still holds the original,
///  and the bytes both sides of that comparison are the correction's own,
///  so the install writes them and reads no object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddedPathRecord = { path: string; gitMode: '100644' | '100755'; originalOid: string; original: Uint8Array; intended: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddedPath {
    /// Repository-relative path,
    /// the exact bytes Git reported.
    pub path: Vec<u8>,
    /// `100644` or `100755`.
    pub git_mode: String,
    /// Blob at `HEAD`,
    ///  in the real index and in the worktree before the commit.
    pub original_oid: String,
    /// The bytes the worktree copy holds,
    ///  which the correction replaced.
    pub original: Rc<[u8]>,
    /// The bytes the commit lands and the worktree copy receives.
    pub intended: Rc<[u8]>,
}

/// What:
///  A worktree path a policy correction owes the checkout:
///  the object names of the bytes read there and of the bytes the commit lands.
/// Why:
///  The landing writes a path only while the file still holds exactly the bytes read for the correction;
///  storing object names instead of bytes keeps the intent and owed records bounded,
///  the blobs already live in the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CorrectionDebt = { path: Uint8Array; gitMode: string; beforeOid: string; afterOid: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CorrectionDebt {
    /// Repository-relative path bytes.
    pub path: Vec<u8>,
    /// `100644` or `100755`.
    pub git_mode: String,
    /// Object name of the bytes the worktree held when read for the correction.
    pub before_oid: String,
    /// Object name of the bytes the commit lands for that path.
    pub after_oid: String,
}

/// The name of the corrections file in a request's scratch directory.
pub(crate) const CORRECTIONS_FILE_NAME: &str = "worktree-corrections.json";

/// The JSON text of correction debts.
pub(crate) fn correction_debts_json(records: &[CorrectionDebt]) -> String {
    use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as pb;
    let mut items: Vec<serde_json::Value> = Vec::new();
    for record in records {
        let mut item: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
        item.insert(
            String::from("pathHex"),
            serde_json::Value::from(pb::hex_of_bytes(record.path.as_slice())),
        );
        item.insert(
            String::from("mode"),
            serde_json::Value::from(record.git_mode.as_str()),
        );
        item.insert(
            String::from("beforeOid"),
            serde_json::Value::from(record.before_oid.as_str()),
        );
        item.insert(
            String::from("afterOid"),
            serde_json::Value::from(record.after_oid.as_str()),
        );
        items.push(serde_json::Value::Object(item));
    }
    return serde_json::Value::Array(items).to_string();
}

/// Reads correction debts from their JSON text,
/// or none when damaged.
pub(crate) fn correction_debts_of_json(text: &str) -> Vec<CorrectionDebt> {
    use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as pb;
    let Ok(serde_json::Value::Array(items)) = serde_json::from_str(text) else {
        return Vec::new();
    };
    let mut debts: Vec<CorrectionDebt> = Vec::new();
    for item in items {
        let Some(path) = item
            .get("pathHex")
            .and_then(serde_json::Value::as_str)
            .and_then(pb::bytes_of_hex)
        else {
            continue;
        };
        let Some(mode) = item.get("mode").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(before_oid) = item.get("beforeOid").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(after_oid) = item.get("afterOid").and_then(serde_json::Value::as_str) else {
            continue;
        };
        debts.push(CorrectionDebt {
            path,
            git_mode: String::from(mode),
            before_oid: String::from(before_oid),
            after_oid: String::from(after_oid),
        });
    }
    return debts;
}

/// Writes the corrections a request carries into its scratch directory,
/// where the service reads them for the record of the landing.
/// A folder that takes no file is said and not hidden:
/// the commit lands all the same,
/// and only a landing that is cut off then has no record of what it still owes the files.
pub(crate) fn write_correction_debts(
    scratch: &std::path::Path,
    records: &[AddedPath],
    format: crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat,
) {
    if records.is_empty() {
        return;
    }
    let mut debts: Vec<CorrectionDebt> = Vec::new();
    for record in records {
        let after_digest: Vec<u8> =
            crate::reading_what_git_saved_on_disk::finding_the_git_folders::blob_name::blob_name(
                record.intended.as_ref(),
                format,
            );
        let after_oid: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(after_digest.as_slice());
        debts.push(CorrectionDebt {
            path: record.path.clone(),
            git_mode: record.git_mode.clone(),
            before_oid: record.original_oid.clone(),
            after_oid,
        });
    }
    let text: String = correction_debts_json(debts.as_slice());
    if let Err(error) = std::fs::write(scratch.join(CORRECTIONS_FILE_NAME), text.as_bytes()) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "corrections",
            format!(
                "the corrections of this commit could not be recorded in {}: {error}",
                scratch.display()
            )
            .as_str(),
        );
    }
}

/// Reads the corrections a request carried,
/// or none when it carried none.
pub(crate) fn read_correction_debts(scratch: &std::path::Path) -> Vec<CorrectionDebt> {
    let text: String =
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(scratch.join(CORRECTIONS_FILE_NAME).as_path()).unwrap_or_default();
    return correction_debts_of_json(text.as_str());
}
