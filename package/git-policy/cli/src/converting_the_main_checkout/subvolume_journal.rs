//! What:
//!  The journal of a subvolume migration:
//! a small JSON file beside the checkout that records which steps finished,
//!  written atomically after each step.
//! Why:
//!  A rerun after a kill at any instant resumes from it:
//! a step marked `done` is skipped,
//! a step marked `started` is
//!  repeated (every step is idempotent),
//! and a step with no entry has not begun.
//! The file lives in the checkout's
//!  parent directory (`.cli-git-migrate-<name>.journal.json`),
//! outside the tree that is copied and exchanged,
//! so it
//!  survives the exchange.
//! It is replaced by writing a sibling file,
//! created exclusively under a name no other file has
//!  (so nothing planted or left at a fixed name is truncated or followed),
//! and renaming it,
//! so a kill never leaves half a
//!  journal.
//! The plain files a killed run left under the writer's own temporary names are removed by the next write that
//!  lands.
//! `serde_json` is already a dependency of the crate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const journal = await loadJournal(path); await journal.mark('copy', 'started'); ... await journal.mark('copy', 'done');
//! ```
//!
//! The names a killed write may leave beside the journal are `subvolume_journal_leftover_names.rs`,
//! and the durable writes that replace it are `subvolume_journal_writes.rs`.

use super::subvolume_journal_leftover_names::{
    TEMPORARY_SUFFIX,
    is_leftover_name,
};
use super::subvolume_journal_writes::{
    broken_journal,
    write_and_rename,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::{
    format_iso_milliseconds,
    now_iso,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
use serde_json::{
    Map,
    Value,
};
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};

/// The journal format version this code writes and reads.
const SCHEMA: u64 = 1;

/// The journal value that records the identity of the subvolume the migration made at the stage's name,
/// as `device:inode:seconds:nanoseconds` (the birth time is `-` where the filesystem gives none).
/// Why:
///   It rides in the same map as the identity of the installed checkout,
/// so one format carries every name a later
///  command must judge before it deletes or exchanges a directory.
pub const STAGE_ROOT: &str = "stage-root";

/// What:
///  The records of one migration.
///  `BTreeMap<String, String>` is a text-to-text dictionary kept in key order (sibling `HashMap` has no order).
/// Why:
///   A sorted map writes the same file text for the same records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Journal = { path: string; started: string; steps: Record<string, { state: string; at: string }> };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Journal {
    /// Where the file is (or will be).
    path: PathBuf,
    /// When the migration began,
    /// as `toISOString` text.
    started: String,
    /// Step name to state (`started`,
    /// `done` or `rolled-back`).
    states: BTreeMap<String, String>,
    /// Step name to the time in milliseconds after the epoch at which it got its current state.
    times: BTreeMap<String, i64>,
    /// Named values a step records beside its state
    /// (the identity of the subvolume the migration installed,
    /// and of the one it made at the stage's name,
    /// for two),
    /// kept in key order.
    values: BTreeMap<String, String>,
    /// Whether the file exists on disk.
    persisted: bool,
}

impl Journal {
    /// What:
    ///  Load the journal at `path`,
    /// or start an empty one when there is no file.
    /// Why:
    ///   A file that exists but is not a journal of this format is an error naming the file:
    /// guessing would resume
    ///  or skip steps on a false record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const journal = await Journal.load(path);
    /// ```
    pub fn load(path: &Path) -> Result<Journal, MigrateError> {
        let text: String = match read_plain_text(path) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Journal {
                    path: path.to_path_buf(),
                    started: now_iso(),
                    states: BTreeMap::new(),
                    times: BTreeMap::new(),
                    values: BTreeMap::new(),
                    persisted: false,
                });
            }
            Err(error) => return Err(MigrateError::io("read the journal", path, &error)),
        };
        let value: Value = match serde_json::from_str(text.as_str()) {
            Ok(parsed) => parsed,
            Err(error) => {
                return Err(broken_journal(
                    path,
                    format!("is not valid JSON ({error})").as_str(),
                ));
            }
        };
        if value.get("schema").and_then(Value::as_u64) != Some(SCHEMA) {
            return Err(broken_journal(path, "has an unknown schema version"));
        }
        let Some(started_text) = value.get("started").and_then(Value::as_str) else {
            return Err(broken_journal(path, "has no start time"));
        };
        let started: String = started_text.to_string();
        let Some(steps) = value.get("steps").and_then(Value::as_object) else {
            return Err(broken_journal(path, "has no steps"));
        };
        // A journal this release wrote names the stage it made in `values`; one an earlier release wrote names none, and the
        // rollback then has only the stage's type to judge it by.
        let mut states: BTreeMap<String, String> = BTreeMap::new();
        let mut times: BTreeMap<String, i64> = BTreeMap::new();
        for (name, record) in steps {
            let Some(state) = record.get("state").and_then(Value::as_str) else {
                return Err(broken_journal(path, "has a step without a state"));
            };
            states.insert(name.clone(), state.to_string());
            if let Some(milliseconds) = record.get("epoch_ms").and_then(Value::as_i64) {
                times.insert(name.clone(), milliseconds);
            }
        }
        // A journal of an earlier release has no values, which is not an error: a step that needed one records it when it
        // runs, and a check that needs one refuses to guess without it.
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        if let Some(recorded) = value.get("values").and_then(Value::as_object) {
            for (name, held) in recorded {
                let Some(recorded_text) = held.as_str() else {
                    return Err(broken_journal(path, "has a value that is not text"));
                };
                values.insert(name.clone(), recorded_text.to_string());
            }
        }
        return Ok(Journal {
            path: path.to_path_buf(),
            started,
            states,
            times,
            values,
            persisted: true,
        });
    }

    /// When the migration began,
    /// as `toISOString` text;
    /// unique to the migration and kept by a resumed run.
    pub fn started(&self) -> &str {
        return self.started.as_str();
    }

    /// What:
    ///  When the migration began,
    ///  as a moment this process can compare a file's change time with,
    ///  or nothing when the journal's text is not a stamp this reads.
    /// Why:
    ///   A file whose change time is before this moment still holds the bytes the migration copied,
    ///  and a file whose change time is at or after it may hold others,
    ///  which is the set a deletion must read rather than trust.
    ///  A journal written by an earlier release holds this same text,
    ///  and a text this cannot read makes the caller read every byte of both trees,
    ///  which is slower and never wrong.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const began = journal.startedAt(); // Date | undefined
    /// ```
    pub(crate) fn started_at(&self) -> Option<std::time::SystemTime> {
        return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso(self.started.as_str());
    }

    /// The journal file's path.
    pub fn path(&self) -> &Path {
        return self.path.as_path();
    }

    /// Whether any step has been recorded on disk.
    pub fn is_persisted(&self) -> bool {
        return self.persisted;
    }

    /// The time,
    /// in whole seconds after the epoch,
    /// at which the step got its current state;
    /// nothing for a step with no
    ///  record or a record written without a time.
    pub fn seconds_of(
        &self,
        step: &str,
    ) -> Option<i64> {
        let milliseconds: &i64 = self.times.get(step)?;
        return Some(milliseconds.div_euclid(1000));
    }

    /// What:
    ///  The value recorded under `name`,
    /// if any.
    /// Why:
    ///   A step records what a later command must compare against,
    /// such as the identity of the subvolume the
    ///  migration installed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// journal.values.get('installed-root')
    /// ```
    pub fn value(
        &self,
        name: &str,
    ) -> Option<&str> {
        return self.values.get(name).map(String::as_str);
    }

    /// What:
    ///  Record a named value;
    /// it reaches the file with the next step that is marked.
    /// Why:
    ///   The value belongs to the step recorded beside it,
    /// so one write carries both and a kill never leaves one without the other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// journal.setValue('installed-root', '0:256');
    /// ```
    pub fn set_value(
        &mut self,
        name: &str,
        text: &str,
    ) {
        self.values.insert(name.to_string(), text.to_string());
    }

    /// The recorded state of a step,
    /// if any.
    pub fn state(
        &self,
        step: &str,
    ) -> Option<&str> {
        return self.states.get(step).map(String::as_str);
    }

    /// Whether the step finished.
    pub fn is_done(
        &self,
        step: &str,
    ) -> bool {
        return self.state(step) == Some("done");
    }

    /// Whether the step began (finished or not).
    pub fn has_begun(
        &self,
        step: &str,
    ) -> bool {
        return matches!(self.state(step), Some("started" | "done"));
    }

    /// What:
    ///  Record a step's state and write the file.
    /// Why:
    ///   The file is written to a sibling created exclusively (under a name of its own,
    /// never one an earlier run or another
    ///  user could have planted a link at) and renamed over the journal,
    /// with the data synced first,
    /// so a kill leaves either
    ///  the old or the new journal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await journal.mark('copy', 'done');
    /// ```
    pub fn mark(
        &mut self,
        step: &str,
        state: &str,
    ) -> Result<(), MigrateError> {
        self.states.insert(step.to_string(), state.to_string());
        let now: i64 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
            Err(_) => 0,
        };
        self.times.insert(step.to_string(), now);
        return self.persist();
    }

    /// What:
    ///  Record the identity of the subvolume this migration made at the stage's name.
    /// Why:
    ///   The rollback deletes the stage,
    /// and a subvolume another process puts at that name is not the one this
    ///  migration made;
    /// the identity recorded before anything is copied into the stage is what tells them apart.
    ///  It reaches the file with the step marked next,
    /// so one durable write carries the step and its identity and a
    ///  kill cannot leave one without the other,
    /// and the migration pays no second write of the journal on the step that
    ///  creates the stage.
    pub fn record_stage_identity(
        &mut self,
        identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId,
    ) {
        self.set_value(STAGE_ROOT, identity.encode().as_str());
    }

    /// The identity this migration recorded for the stage,
    /// if any;
    /// nothing when the journal records none or holds a value that is not an identity,
    /// which the
    ///  callers treat the same way and refuse to destroy what they cannot name.
    pub fn stage_identity(&self) -> Option<crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId>{
        return self
            .value(STAGE_ROOT)
            .and_then(crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId::decode);
    }

    /// Write the journal as it stands,
    /// through a sibling created exclusively and renamed over it.
    fn persist(&mut self) -> Result<(), MigrateError> {
        let now: i64 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
            Err(_) => 0,
        };
        let mut steps: Map<String, Value> = Map::new();
        for (name, recorded) in &self.states {
            let milliseconds: i64 = self.times.get(name).copied().unwrap_or(now);
            let mut record: Map<String, Value> = Map::new();
            record.insert(String::from("state"), Value::String(recorded.clone()));
            record.insert(
                String::from("at"),
                Value::String(format_iso_milliseconds(milliseconds)),
            );
            record.insert(String::from("epoch_ms"), Value::from(milliseconds));
            steps.insert(name.clone(), Value::Object(record));
        }
        let mut document: Map<String, Value> = Map::new();
        document.insert(String::from("schema"), Value::from(SCHEMA));
        document.insert(String::from("started"), Value::String(self.started.clone()));
        document.insert(String::from("steps"), Value::Object(steps));
        if !self.values.is_empty() {
            let mut values: Map<String, Value> = Map::new();
            for (name, text) in &self.values {
                values.insert(name.clone(), Value::String(text.clone()));
            }
            document.insert(String::from("values"), Value::Object(values));
        }
        let text: String =
            serde_json::to_string_pretty(&Value::Object(document)).unwrap_or_default();
        let sibling_path: PathBuf = self.temporary_path();
        let written: std::io::Result<()> =
            write_and_rename(sibling_path.as_path(), self.path.as_path(), text.as_bytes());
        MigrateError::from_io_result(written, "write the journal", self.path.as_path())?;
        self.persisted = true;
        self.remove_leftovers();
        return Ok(());
    }

    /// A name for this write's temporary file that no other file has:
    /// this process and the clock make it,
    /// and the
    ///  creation is exclusive.
    fn temporary_path(&self) -> PathBuf {
        let nanos: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(elapsed) => elapsed.as_nanos(),
            Err(_) => 0,
        };
        let mut name: std::ffi::OsString = self.path.as_os_str().to_os_string();
        name.push(format!("{TEMPORARY_SUFFIX}.{}.{nanos}", std::process::id()));
        return PathBuf::from(name);
    }

    /// What:
    ///  Remove the plain files a killed run left beside the journal under the writer's own temporary names.
    /// Why:
    ///   Only the writer's own shapes are removed,
    /// and only plain files as the directory entry itself says (a link,
    /// a
    ///  directory or any other name is somebody else's and stays),
    /// so nothing is followed and nothing foreign is discarded.
    ///  One command at a time works on a checkout (a numbered claim file),
    /// so no live writer's temporary file is among them.
    ///  A failure to list or remove is not an error:
    /// a leftover costs only space.
    fn remove_leftovers(&self) {
        let (Some(directory), Some(journal_name)) = (self.path.parent(), self.path.file_name())
        else {
            return;
        };
        let Ok(listing) = std::fs::read_dir(directory) else {
            return;
        };
        for item in listing.flatten() {
            let name: std::ffi::OsString = item.file_name();
            if !is_leftover_name(name.as_encoded_bytes(), journal_name.as_encoded_bytes()) {
                continue;
            }
            let is_plain_file: bool = match item.file_type() {
                Ok(kind) => kind.is_file(),
                Err(_) => false,
            };
            if is_plain_file {
                let _removed: std::io::Result<()> = std::fs::remove_file(item.path());
            }
        }
    }

    /// What:
    ///  Delete the journal file.
    /// Why:
    ///   A rolled-back or fully removed migration leaves no record,
    /// so the next migration starts clean.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await rm(journal.path, { force: true });
    /// ```
    pub fn delete(&mut self) -> Result<(), MigrateError> {
        match std::fs::remove_file(&self.path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(MigrateError::io(
                    "delete the journal",
                    self.path.as_path(),
                    &error,
                ));
            }
        }
        self.states.clear();
        self.times.clear();
        self.values.clear();
        self.persisted = false;
        return Ok(());
    }
}

/// Journal controls stay out of the release executable.
#[cfg(test)]
#[path = "subvolume_journal_tests.rs"]
mod tests;
