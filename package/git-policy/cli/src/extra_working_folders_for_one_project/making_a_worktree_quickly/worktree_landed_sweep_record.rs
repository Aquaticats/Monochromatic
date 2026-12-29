//! What:
//!  The durable record a merge writes for the worktrees whose branches it landed:
//!  the landed branch,
//!  the tip before and after the merge,
//!  the source worktree the sweep compares ignored files with,
//!  every candidate branch with the tip it held when the merge landed it,
//!  and the registrations that stood when the merge began.
//! Why:
//!   The merge returns as soon as the merge is complete,
//!  so everything the sweep needs that only the merge knew is written here first:
//!  the heads before and after,
//!  the registrations that existed before the merge,
//!  and the branch tips that say whether somebody began to work in a worktree again
//!  between the merge and the service's examination.
//!  The queue record is one item of the new `landed-sweep` kind;
//!  its id is derived from the candidate branches and their tips,
//!  so two merges that bring in the same branches write one piece of work and not two,
//!  while a branch that lands again after new commits has another id.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const item = writeLandedSweepRecord(commonDir, record);
//! const read = readLandedSweepRecord(commonDir, item.id());
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_progress::{
    LANDED_SWEEP_RECORD_DIRECTORY,
    forget_looked_at,
    forget_looked_at_whose_record_is_gone,
    forget_sweep_record_and_progress,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use serde_json::{
    Map,
    Value,
};
use std::path::{
    Path,
    PathBuf,
};

/// The record format version this build writes and reads.
const VERSION: u64 = 1;

/// The reference a landed-sweep item names,
/// which marks the item's kind to the queue's acceptance check.
pub(crate) const LANDED_SWEEP_REFERENCE: &str = "refs/worktree/cli-git-service/landed-sweep";

/// One branch a merge landed,
/// with the commit its branch pointed at when the merge landed it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LandedCandidate {
    /// The full reference name.
    pub(crate) reference: String,
    /// The commit the branch pointed at when the merge landed it.
    pub(crate) tip: String,
    /// Why its worktree stays without being examined,
    /// when its tip's maker cannot be proven.
    pub(crate) kept_reason: Option<String>,
}

/// What:
///  The sweep one merge handed to the commit service.
/// Why:
///   The merge alone knows the heads before and after,
///  the worktree it ran in,
///  and the registrations that existed before it started,
///  and the service needs every one of them to make the same decision later.
pub(crate) struct LandedSweepRecord {
    /// The branch the merge ran in.
    pub(crate) landed_branch: String,
    /// The commit the landed branch held before the merge.
    pub(crate) before: String,
    /// The commit the landed branch holds after the merge.
    pub(crate) after: String,
    /// The root of the worktree the merge ran in,
    /// which is never removed and which ignored files are compared with.
    pub(crate) source_root: Option<PathBuf>,
    /// The branches this merge landed,
    /// each with the tip it held then.
    pub(crate) candidates: Vec<LandedCandidate>,
    /// The administrative directories registered before the merge started.
    pub(crate) registered_before: Vec<PathBuf>,
}

/// What:
///  The directory that holds the sweep records of one repository.
/// Why:
///   A record outlives the merge and is read by the service,
///  so it lives under the common Git directory's own folder.
fn record_directory(common_dir: &Path) -> PathBuf {
    return path_for_reading(common_dir, LANDED_SWEEP_RECORD_DIRECTORY);
}

/// What:
///  The file one sweep record is kept in,
///  named by the id of the work item that carries it.
/// Why:
///   The work item's id is the idempotency key,
///  so two merges that bring in the same branches find one record here.
fn record_path(
    common_dir: &Path,
    id: &str,
) -> PathBuf {
    return record_directory(common_dir).join(id);
}

/// The order two candidates are kept in:
/// by reference,
/// then by tip.
fn candidate_order(
    left: &LandedCandidate,
    right: &LandedCandidate,
) -> std::cmp::Ordering {
    return left
        .reference
        .cmp(&right.reference)
        .then(left.tip.cmp(&right.tip));
}

/// What:
///  The id of a sweep of these candidate branches and tips.
/// Why:
///   Two merges that bring in the same branches at the same commits hand over one piece of work,
///  while a branch that lands again after new commits has a different tip and so another id.
fn id_of_candidates(candidates: &[LandedCandidate]) -> String {
    let mut ordered: Vec<LandedCandidate> = candidates.to_vec();
    ordered.sort_by(candidate_order);
    let mut text: String = String::new();
    for one in &ordered {
        text.push_str(one.reference.as_str());
        text.push('\t');
        text.push_str(one.tip.as_str());
        text.push('\n');
    }
    let digest: [u8; 32] = sha256(text.as_bytes());
    return hexadecimal_of_bytes(digest.as_slice());
}

///  A text field of the decoded record.
fn text_field(
    value: &Value,
    name: &str,
) -> Result<String, String> {
    return match value.get(name).and_then(Value::as_str) {
        Some(text) => Ok(String::from(text)),
        None => Err(format!("the sweep record has no text field {name}")),
    };
}

impl LandedSweepRecord {
    /// The record's one JSON line.
    fn encode(&self) -> String {
        let mut fields: Map<String, Value> = Map::new();
        fields.insert(String::from("v"), Value::from(VERSION));
        for (name, text) in [
            ("landedBranch", self.landed_branch.as_str()),
            ("before", self.before.as_str()),
            ("after", self.after.as_str()),
        ] {
            fields.insert(String::from(name), Value::from(text));
        }
        if let Some(root) = self.source_root.as_ref() {
            path_bytes::write_field(&mut fields, "sourceRoot", root.as_path());
        }
        let mut candidates: Vec<Value> = Vec::new();
        for one in &self.candidates {
            let mut candidate: Map<String, Value> = Map::new();
            candidate.insert(
                String::from("reference"),
                Value::from(one.reference.as_str()),
            );
            candidate.insert(String::from("tip"), Value::from(one.tip.as_str()));
            if let Some(reason) = one.kept_reason.as_ref() {
                candidate.insert(String::from("keptReason"), Value::from(reason.as_str()));
            }
            candidates.push(Value::Object(candidate));
        }
        fields.insert(String::from("candidates"), Value::Array(candidates));
        let mut registered: Vec<Value> = Vec::new();
        for admin in &self.registered_before {
            registered.push(Value::from(path_bytes::hex_of_path(admin.as_path())));
        }
        fields.insert(
            String::from("registeredBeforeHex"),
            Value::Array(registered),
        );
        return format!(
            "{}\n",
            serde_json::to_string(&Value::Object(fields)).unwrap_or_default()
        );
    }

    /// Read a record this build wrote,
    /// or answer why the bytes are not one.
    fn decode(text: &str) -> Result<LandedSweepRecord, String> {
        let value: Value = match serde_json::from_str(text) {
            Ok(parsed) => parsed,
            Err(error) => return Err(format!("the sweep record is not JSON: {error}")),
        };
        if value.get("v").and_then(Value::as_u64) != Some(VERSION) {
            return Err(String::from("the sweep record has an unsupported version"));
        }
        let source_root: Option<PathBuf> =
            if value.get("sourceRoot").is_some() || value.get("sourceRootHex").is_some() {
                Some(path_bytes::read_field(&value, "sourceRoot")?)
            } else {
                None
            };
        let mut candidates: Vec<LandedCandidate> = Vec::new();
        let Some(listed) = value.get("candidates").and_then(Value::as_array) else {
            return Err(String::from("the sweep record has no candidates"));
        };
        for entry in listed {
            let kept_reason: Option<String> = match entry.get("keptReason") {
                Some(Value::String(reason)) => Some(reason.clone()),
                Some(_) => {
                    return Err(String::from("a candidate's keptReason is not text"));
                }
                None => None,
            };
            candidates.push(LandedCandidate {
                reference: text_field(entry, "reference")?,
                tip: text_field(entry, "tip")?,
                kept_reason,
            });
        }
        let mut registered_before: Vec<PathBuf> = Vec::new();
        let Some(hexes) = value.get("registeredBeforeHex").and_then(Value::as_array) else {
            return Err(String::from(
                "the sweep record has no registeredBeforeHex list",
            ));
        };
        for entry in hexes {
            let Some(hex) = entry.as_str() else {
                return Err(String::from("a registeredBeforeHex entry is not text"));
            };
            let Some(path) = path_bytes::path_of_hex(hex) else {
                return Err(String::from(
                    "a registeredBeforeHex entry is not the bytes of a path",
                ));
            };
            registered_before.push(path);
        }
        return Ok(LandedSweepRecord {
            landed_branch: text_field(&value, "landedBranch")?,
            before: text_field(&value, "before")?,
            after: text_field(&value, "after")?,
            source_root,
            candidates,
            registered_before,
        });
    }
}

/// What:
///  Write one merge's sweep record and queue its `landed-sweep` work item.
/// Why:
///   The record is written before the item,
///  so a service that takes the item always finds the facts the merge wrote,
///  and an item whose id is already known in any state leaves the first record standing:
///  two merges that bring in the same branches hand over one piece of work.
///
/// # Errors
///
/// The words for a record directory,
/// a record or a queue that cannot be written.
pub(crate) fn record_sweep(
    common_dir: &Path,
    record: &LandedSweepRecord,
) -> Result<WorkItem, String> {
    let mut ordered: LandedSweepRecord = LandedSweepRecord {
        landed_branch: record.landed_branch.clone(),
        before: record.before.clone(),
        after: record.after.clone(),
        source_root: record.source_root.clone(),
        candidates: record.candidates.clone(),
        registered_before: record.registered_before.clone(),
    };
    ordered.candidates.sort_by(candidate_order);
    let oid: String = id_of_candidates(ordered.candidates.as_slice());
    let parent: String = match ordered.source_root.as_ref() {
        Some(root) => root.display().to_string(),
        None => String::new(),
    };
    let item: WorkItem = WorkItem {
        kind: WorkKind::LandedSweep,
        repository: common_dir.to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        branch_ref: String::from(LANDED_SWEEP_REFERENCE),
        oid,
        parent,
        created: now_iso(),
        tries: 0,
        transport: false,
    };
    let id: String = item.id();
    let directory: PathBuf = record_directory(common_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the sweep records folder {} cannot be made ({error})",
            directory.display()
        ));
    }
    let path: PathBuf = record_path(common_dir, id.as_str());
    match write_private_file_unsynced(path.as_path(), ordered.encode().as_bytes()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => {
            return Err(format!(
                "the sweep record {} cannot be written ({error})",
                path.display()
            ));
        }
    }
    enqueue(work_directory(common_dir).as_path(), &item)?;
    forget_looked_at_whose_record_is_gone(common_dir);
    return Ok(item);
}

/// What:
///  The record one queued sweep item names,
///  or the words why it cannot be read.
/// Why:
///   The item carries only its id and the branch,
///  and the facts the service needs are in the record beside the queue.
///
/// # Errors
///
/// The words for a record that is missing,
/// unreadable or not this build's.
pub(crate) fn read_sweep_record(
    common_dir: &Path,
    id: &str,
) -> Result<LandedSweepRecord, String> {
    let path: PathBuf = record_path(common_dir, id);
    let text: String = match read_plain_text(path.as_path()) {
        Ok(text) => text,
        Err(error) => {
            forget_looked_at(common_dir, id);
            return Err(format!("{} cannot be read ({error})", path.display()));
        }
    };
    let record: Result<LandedSweepRecord, String> = LandedSweepRecord::decode(text.as_str());
    if record.is_err() {
        forget_looked_at(common_dir, id);
    }
    return record;
}

/// What:
///  Remove one sweep's record and the progress list beside it.
/// Why:
///  When the item is done or given up nothing reads either again.
///
pub(crate) fn forget_sweep_record(
    common_dir: &Path,
    id: &str,
) {
    forget_sweep_record_and_progress(common_dir, id);
}
