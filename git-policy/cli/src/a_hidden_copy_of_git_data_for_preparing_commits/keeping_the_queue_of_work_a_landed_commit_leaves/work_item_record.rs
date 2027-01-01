//! What:
//!  The durable work-item record itself:
//! its version,
//! the directories a queue lives in,
//! the fields one item carries,
//! the one JSON line it is written as,
//! the reader of that line,
//! and the claimed item a consumer works on.
//! Why:
//!  The steps that take an item (`work_item_claim_taking.rs`) and settle it (`work_item_settling.rs`),
//! every producer that queues work,
//! and every consumer that drains it read and write this record,
//! so it sits in a file that uses none of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = item.encode(); const back = WorkItem.decode(line); const id = back.id();
//! ```

use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::hiding_passwords_in_urls::mask_url_secrets_text;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::SHA256_HEX_LENGTH;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::{
    WORKTREE_REMOVAL_REFERENCE,
    branch_digest,
    parent_digest,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::WORK_DIRECTORY;
use serde_json::{
    Map,
    Value,
};
use std::path::{
    Path,
    PathBuf,
};

/// The record format version.
pub const VERSION: u64 = 1;

/// The field of a failed record that names the last try's answer.
const LAST_FAILURE_FIELD: &str = "lastFailure";

/// The field of a failed record that names the moment the failure was recorded.
const FAILED_AT_FIELD: &str = "failedAt";

/// The field of a finished record that keeps the note its handler left.
const NOTE_FIELD: &str = "note";

/// The field of a finished record that keeps the clock reading it was settled by.
const SETTLED_AT_FIELD: &str = "settledAt";

/// The work directory of a repository.
pub fn work_directory(git_dir: &Path) -> PathBuf {
    return path_for_reading(git_dir, WORK_DIRECTORY);
}

/// What:
///  One work item:
/// what to do,
/// to which landed object,
/// and where.
/// Why:
///   The consumer needs only the object name and the places to find the repository;
/// it reads the patch itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkItem = { kind; repository: string; gitDir: string; ref: string; oid: string; parent: string; created: string; tries: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkItem {
    /// What to do.
    pub kind: WorkKind,
    /// The worktree root.
    pub repository: PathBuf,
    /// The Git directory of the worktree that made the commit and whose service instance runs the item:
    /// the common directory
    ///  for the main worktree,
    /// `<common>/worktrees/<name>` for a linked one.
    /// The work records are under it,
    /// and `is_acceptable` refuses an item whose value is not the directory it is read from.
    pub git_dir: PathBuf,
    /// The branch reference that received the commit.
    pub branch_ref: String,
    /// The landed commit.
    pub oid: String,
    /// Its first parent,
    /// or empty for a root commit.
    pub parent: String,
    /// `toISOString` text of the enqueue time.
    pub created: String,
    /// Failed or abandoned attempts so far.
    pub tries: u32,
    /// What:
    ///  Whether the command that asked for this work chose the transport its push speaks through.
    /// Why:
    ///   `GIT_SSH`,
    /// `GIT_SSH_COMMAND` and `GIT_PROXY_COMMAND` are held only in the memory of the service that runs the push
    /// (`push_record_waiting_for_its_programs`),
    /// so a service that restarted has none of them;
    /// the record is then the only thing left that says the push must not run through the manager's transport instead,
    /// and a word can say so to the person (`push_without_its_transport`).
    /// It is a flag and never a value:
    /// a command line that can hold a password reaches no record.
    pub transport: bool,
}

/// Methods over an item.
impl WorkItem {
    /// What:
    ///  The id and file name:
    /// the kind,
    /// the landed object,
    /// and the one field of the record that tells two of them apart,
    /// so the same work always yields the same id.
    /// Why:
    ///   A push names its branch,
    /// because the same commit on two branches is two pushes to two remotes,
    /// and a subvolume delete names the directory that held it,
    /// because a subvolume id is unique on one filesystem only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const id = (item) =>
    ///   item.kind === 'push'
    ///     ? `${item.kind}-${item.oid}-${branchDigest(item.ref)}`
    ///     : item.kind === 'subvolume-delete'
    ///       ? `${item.kind}-${item.oid}-${parentDigest(item.parent)}`
    ///       : `${item.kind}-${item.oid}`
    /// ```
    pub fn id(&self) -> String {
        if self.kind == WorkKind::Push {
            return format!(
                "{}-{}-{}",
                self.kind.name(),
                self.oid,
                branch_digest(self.branch_ref.as_str())
            );
        }
        if self.kind == WorkKind::SubvolumeDelete {
            return format!(
                "{}-{}-{}",
                self.kind.name(),
                self.oid,
                parent_digest(self.parent.as_str())
            );
        }
        return format!("{}-{}", self.kind.name(), self.oid);
    }

    /// What:
    ///  The id a release that keyed a record by its kind and object alone wrote for this item.
    /// Why:
    ///   Such a record is on disk in a repository this release took over,
    /// and it is still this item's:
    /// the record's name must not decide that a push,
    /// or a subvolume delete,
    /// left over from the release before this one is other work.
    /// The current id is what this release writes,
    /// so the two are asked for together wherever a name is matched against a record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${kind}-${oid}`
    /// ```
    pub fn id_before_the_branch(&self) -> String {
        return format!("{}-{}", self.kind.name(), self.oid);
    }

    /// What:
    ///  The id an earlier release wrote for this record when its hand-over time was part of the name.
    /// Why:
    ///  A clone removal record already queued or settled under that release keeps that name,
    ///  and every reader of the queue must still recognise it as this record rather than as malformed work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const legacyCloneId = (item) => item.kind === 'subvolume-delete' && item.ref === WORKTREE_REMOVAL_REFERENCE && item.oid.length === 64
    ///   ? `${item.kind.name()}-${item.oid}-${parentDigest(`${item.parent}\0${item.created}`)}`
    ///   : undefined;
    /// ```
    pub(crate) fn id_before_the_worktree_identity(&self) -> Option<String> {
        // What: the hand-over time was appended only to clone removals, which carry a SHA-256 binding digest.
        // Why:  ordinary removals keep their older parent-digest-only name and need no second spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (item.kind !== 'subvolume-delete' || item.ref !== WORKTREE_REMOVAL_REFERENCE || item.oid.length !== 64) return undefined;
        // ```
        if self.kind != WorkKind::SubvolumeDelete
            || self.branch_ref != WORKTREE_REMOVAL_REFERENCE
            || self.oid.len() != SHA256_HEX_LENGTH
        {
            return None;
        }
        return Some(format!(
            "{}-{}-{}",
            self.kind.name(),
            self.oid,
            parent_digest(&format!("{}\0{}", self.parent, self.created))
        ));
    }

    /// What:
    ///  Whether `named` is any of the names a record of this item may stand under on disk.
    /// Why:
    ///  A record written by an earlier release keeps its older name,
    ///  and one queue handles records of both spellings without settling the earlier one as malformed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const matchesRecordName = (item, named) => named === item.id() || named === item.id_before_the_branch() || named === item.id_before_the_worktree_identity();
    /// ```
    pub(crate) fn matches_record_name(
        &self,
        named: &str,
    ) -> bool {
        if named == self.id() || named == self.id_before_the_branch() {
            return true;
        }
        return self.id_before_the_worktree_identity().as_deref() == Some(named);
    }

    /// The record's one JSON line.
    pub fn encode(&self) -> String {
        // What: the record of an item with no last answer kept in it.
        // Why:  the queue writes one item's bytes through one encoder, and only a failed record carries an answer.
        // In TS: `return encodeWithLastFailure(this, undefined);`
        return self.encode_with_last_failure(None);
    }

    /// What:
    ///  The record's one JSON line,
    ///  naming `last_failure` in `lastFailure` when one is given.
    /// Why:
    ///   A record that reached `failed` is read long after the worktree's notice and the reason beside the queue are gone,
    ///  so a person who finds it there can see why the wrapper gave up.
    ///   A record of an earlier release carries no such field,
    ///  and every reader ignores a field it does not know.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const encodeWithLastFailure = (item, lastFailure) => JSON.stringify({ ...item, ...(lastFailure !== undefined ? { lastFailure } : {}) });
    /// ```
    pub(crate) fn encode_with_last_failure(
        &self,
        last_failure: Option<&str>,
    ) -> String {
        return self.encode_with_note(last_failure, None);
    }

    /// What:
    ///  The record's one JSON line with the last answer a failed try gave
    ///  and the note a finished run leaves,
    ///  each written as its field when there is one.
    /// Why:
    ///  A relink that used the network once keeps that fact and the package in its `done` record,
    ///  while a failed one keeps both failures in `lastFailure`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const encodeWithNote = (item, lastFailure, note) => JSON.stringify({ ...item, ...(lastFailure !== undefined ? { lastFailure } : {}), ...(note !== undefined ? { note } : {}) });
    /// ```
    pub(crate) fn encode_with_note(
        &self,
        last_failure: Option<&str>,
        note: Option<&str>,
    ) -> String {
        return self.encode_with_failure_answer(last_failure, None, note);
    }

    /// What:
    ///  The record's one JSON line for a record that failed for good,
    ///  naming `reason` in `lastFailure` and the moment in `failedAt`.
    /// Why:
    ///   A failed record is read after its worktree and notices are gone,
    ///   so its own bytes carry why it gave up and when.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const encodeFailed = (item, reason, failedAt) => JSON.stringify({ ...item, lastFailure: reason, failedAt });
    /// ```
    pub(crate) fn encode_failed(
        &self,
        reason: &str,
        failed_at: &str,
    ) -> String {
        return self.encode_with_failure_answer(Some(reason), Some(failed_at), None);
    }

    /// What:
    ///  The one encoder of a record,
    ///  with its failed answer,
    ///  failure time and finished note written when each is given.
    /// Why:
    ///   Every reader and writer shares one field order and one set of field names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const encode = (item, lastFailure, failedAt, note) => JSON.stringify({ ...item, lastFailure, failedAt, note });
    /// ```
    fn encode_with_failure_answer(
        &self,
        last_failure: Option<&str>,
        failed_at: Option<&str>,
        note: Option<&str>,
    ) -> String {
        let mut fields: Map<String, Value> = Map::new();
        fields.insert(String::from("v"), Value::from(VERSION));
        fields.insert(String::from("tries"), Value::from(self.tries));
        // A directory goes in as plain text and as its bytes, so a reader of either form finds the one the wrapper named.
        path_bytes::write_field(&mut fields, "repository", self.repository.as_path());
        path_bytes::write_field(&mut fields, "gitDir", self.git_dir.as_path());
        for (name, text) in [
            ("kind", self.kind.name()),
            ("id", self.id().as_str()),
            ("ref", self.branch_ref.as_str()),
            ("oid", self.oid.as_str()),
            ("parent", self.parent.as_str()),
            ("created", self.created.as_str()),
        ] {
            fields.insert(String::from(name), Value::from(text));
        }
        // A record of a push whose command chose no transport says nothing, so every item of a repository that never set one
        //  encodes exactly as it did before this field existed.
        if self.transport {
            fields.insert(String::from("transport"), Value::from(true));
        }
        // What: an answer the last try gave, when there is one to keep in the record.
        // Why:  a failed record names why it failed here so the record itself answers after its worktree is gone.
        // In TS: `if (lastFailure !== undefined) fields.lastFailure = lastFailure;`
        // Every reason passes here on its way to the disk, so this is where the password of an address in it is hidden:
        //  Git repeats the words of a remote as they came, and a remote may name an address with its credentials.
        if let Some(reason) = last_failure {
            fields.insert(
                String::from(LAST_FAILURE_FIELD),
                Value::from(mask_url_secrets_text(reason)),
            );
        }
        // What: the moment the failure was recorded, when the record is a failed one.
        // Why:  a reader of failed records judges how lately one failed from the record itself.
        // In TS: `if (failedAt !== undefined) fields.failedAt = failedAt;`
        if let Some(at) = failed_at {
            fields.insert(String::from(FAILED_AT_FIELD), Value::from(at));
        }
        // What: the note a finished run leaves, when there is one.
        // Why:  a relink that fetched missing metadata once says so and names the package after its worktree is gone.
        // In TS: `if (note !== undefined) fields.note = note;`
        if let Some(said) = note {
            fields.insert(
                String::from(NOTE_FIELD),
                Value::from(mask_url_secrets_text(said)),
            );
        }
        return format!("{}\n", Value::Object(fields));
    }

    /// What:
    ///  The clock reading a finished record's text carries,
    ///  or nothing for a record settled before this release stamped one.
    /// Why:
    ///   The sweep of finished records judges a record of this boot by the monotonic clock it was settled on,
    ///   so a wall clock that jumps does not remove a record a living command still waits for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const settledAt = (text) => ClaimTime.decode(JSON.parse(text).settledAt) ?? undefined;
    /// ```
    pub(crate) fn settled_at_of(text: &str) -> Option<ClaimTime> {
        let value: Value = serde_json::from_str(text).ok()?;
        let encoded: &str = value.get(SETTLED_AT_FIELD)?.as_str()?;
        return ClaimTime::decode(encoded);
    }

    /// What:
    ///  The record's text with the clock reading it was settled by written into it,
    ///  keeping every other field.
    /// Why:
    ///   A finished record is read after the service settled it,
    ///   and its file time is the time it was queued,
    ///  not the time its work finished.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const stamped = (text, at) => JSON.stringify({ ...JSON.parse(text), settledAt: at.encode() }) + '\n';
    /// ```
    pub(crate) fn with_settled_reading(
        text: &str,
        at: &ClaimTime,
    ) -> String {
        let Ok(mut value) = serde_json::from_str::<Value>(text) else {
            return text.to_owned();
        };
        let Some(fields) = value.as_object_mut() else {
            return text.to_owned();
        };
        fields.insert(String::from(SETTLED_AT_FIELD), Value::from(at.encode()));
        return format!("{value}\n");
    }

    /// What:
    ///  The last answer and failure time a failed record's own text carries.
    /// Why:
    ///   A failed record is read by the doctor and the sweep without changing it into a work item,
    ///   and both fields are optional because an earlier release wrote records without them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const failureFields = (text) => { const parsed = JSON.parse(text); return { lastFailure: parsed.lastFailure, failedAt: parsed.failedAt }; };
    /// ```
    pub(crate) fn failure_fields_of(text: &str) -> Option<(Option<String>, Option<String>)> {
        let value: Value = serde_json::from_str(text).ok()?;
        let last_failure: Option<String> = value
            .get(LAST_FAILURE_FIELD)
            .and_then(Value::as_str)
            .map(str::to_owned);
        let failed_at: Option<String> = value
            .get(FAILED_AT_FIELD)
            .and_then(Value::as_str)
            .map(str::to_owned);
        return Some((last_failure, failed_at));
    }

    /// Read a record;
    /// any other version,
    /// an unknown kind,
    /// a missing field or an id that is not derived from the kind and object is refused with a message.
    pub fn decode(text: &str) -> Result<WorkItem, String> {
        let value: Value = match serde_json::from_str(text) {
            Ok(parsed) => parsed,
            Err(error) => return Err(format!("the record is not JSON: {error}")),
        };
        if value.get("v").and_then(Value::as_u64) != Some(VERSION) {
            return Err(String::from("the record has an unsupported version"));
        }
        let kind: WorkKind = match WorkKind::from_name(text_field(&value, "kind")?.as_str()) {
            Some(known) => known,
            None => return Err(String::from("the record has an unknown kind")),
        };
        // A count that is missing, or too large for a count of tries, is no count.
        let Some(count) = value.get("tries").and_then(Value::as_u64) else {
            return Err(String::from("the record has no tries"));
        };
        let Ok(tries) = u32::try_from(count) else {
            return Err(String::from("the record has no tries"));
        };
        let item: WorkItem = WorkItem {
            kind,
            repository: path_bytes::read_field(&value, "repository")?,
            git_dir: path_bytes::read_field(&value, "gitDir")?,
            branch_ref: text_field(&value, "ref")?,
            oid: text_field(&value, "oid")?,
            parent: text_field(&value, "parent")?,
            created: text_field(&value, "created")?,
            tries,
            // A record of an earlier release, or of a push whose command chose no transport, says nothing.
            transport: value
                .get("transport")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        };
        let named: String = text_field(&value, "id")?;
        if !item.matches_record_name(named.as_str()) {
            return Err(String::from(
                "the record's id is not derived from its kind, object and branch",
            ));
        }
        return Ok(item);
    }
}

/// What:
/// What:
///  Whether this text is a record written by a release later than this one:
///  a version above this build's,
///  or a kind this build does not know.
/// Why:
///  A queue outlives the program that writes to it,
///  and every release of this program shares one queue per Git directory.
///  A record a later release queued must be left for that release,
///  and a service that settled it in `failed` would take away work nothing ever reads again
///  (`take_entry`).
///  Only the two fields that say how to read the record are asked,
///  so a record of a kind this build knows and a field it does not is still this build's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const later = (text) => { const value = JSON.parse(text); return value.v > VERSION || !WorkKind.fromName(value.kind) };
/// ```
pub(crate) fn record_of_a_later_release(text: &str) -> bool {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return false;
    };
    if let Some(version) = value.get("v").and_then(Value::as_u64)
        && version > VERSION
    {
        return true;
    }
    return match value.get("kind").and_then(Value::as_str) {
        Some(name) => WorkKind::from_name(name).is_none(),
        None => false,
    };
}

///  A named field of a work record as text.
/// Why:
///  `WorkItem::decode` reads every text field of the record,
/// and a field that is missing or not text refuses the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textField = (value: object, name: string): string => { if (typeof value[name] !== 'string') throw new Error(`the record has no text field ${name}`); return value[name]; };
/// ```
fn text_field(
    value: &Value,
    name: &str,
) -> Result<String, String> {
    return match value.get(name).and_then(Value::as_str) {
        Some(text) => Ok(String::from(text)),
        None => Err(format!("the record has no text field {name}")),
    };
}

/// What:
///  A held item:
/// the decoded record,
/// its id,
/// and the name of the file that holds it.
/// Why:
///   Finishing needs the claim's file name,
/// not the id:
/// the name carries the generation of the claim,
/// so a settlement or a renewal reaches only the claim it was made for.
/// The consumer needs the item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Claimed = { id: string; name: string; item: WorkItem };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Claimed {
    /// File name in every state directory but `claimed` and `recovering`,
    /// where the file name is `name`.
    pub id: String,
    /// File name in `claimed` as of the claim or the last renewal:
    /// the id,
    /// the claim's generation and the clock reading.
    pub name: String,
    /// The decoded record.
    pub item: WorkItem,
}
