//! What:
//!     The record's job file name,
//!     filtering a file's text to one job's records,
//!     reading them as typed records,
//!     and the whole updated file text with the newest records kept.
//! Why:
//!     Writing and reading the file stays outside,
//!     while today's program and this crate must read and write the same fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! readRunRecords({ job, path }); saveRunRecord({ record }); jobKeyOf(job);
//! ```

/// Import the job identity and its key.
/// What:
///     `RunJob` and `job_key_of` name the file and filter its records.
///     Their sibling is the command text,
/// which is one field of the job.
/// Why:
///     One job's file is named by its key and holds only its records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { jobKeyOf, type RunJob } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::job::{
    RunJob,
    job_key_of,
};
/// Import the file object and its pretty-JavaScript text.
/// What:
///     `RecordFile` holds the job,
/// records and version fields;
///     `record_file_text` prints them as `JSON.stringify(file, null, 2)` does.
///     Their sibling is one record object inside the file.
/// Why:
///     The updated file text is the whole file today's program reads and writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ job, records, version }, null, 2);
/// ```
use crate::what_a_run_used_and_cost::record_as_json::{
    RecordFile,
    record_file_text,
};
/// Import the record shape and its version and kept count.
/// What:
///     `RunRecord`,
/// `RUN_RECORD_VERSION` and `RUN_RECORDS_KEPT_PER_JOB`
///     name the stored record,
/// its version and how many are kept.
///     Their sibling is the file text,
/// which wraps the records.
/// Why:
///     The reader turns stored JSON into these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_RECORD_VERSION, RUN_RECORDS_KEPT_PER_JOB, type RunRecord } from './run-record-store.ts';
/// ```
use crate::what_a_run_used_and_cost::run_record_shape::{
    RUN_RECORD_VERSION,
    RUN_RECORDS_KEPT_PER_JOB,
    RunRecord,
};

/// What:
///     The three strings a job identity requires.
/// Why:
///     A stored job is valid only when all three fields are strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isRunJob(value);
/// ```
fn job_fields_of(value: &serde_json::Value) -> Option<(&str, &str, &str)> {
    let object = value.as_object()?;
    let command = object.get("command")?.as_str()?;
    let package_folder = object.get("packageFolder")?.as_str()?;
    let repository = object.get("repository")?.as_str()?;
    return Some((command, package_folder, repository));
}

/// What:
///     Whether two job identities name the same repository,
///     package folder and command.
/// Why:
///     A file holds records of one job and drops any other job's records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sameJob({ left, right });
/// ```
fn same_job(
    left: (&str, &str, &str),
    right: &RunJob,
) -> bool {
    return left.0 == right.command && left.1 == right.package_folder && left.2 == right.repository;
}

/// What:
///     Read one job's existing records from its file's text,
///     as JSON values.
/// Why:
///     A missing,
///     malformed or foreign file is no history,
///     and only records of the asked job stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readRunRecords({ job, path });
/// ```
fn kept_record_values(
    job: &RunJob,
    text: &str,
) -> Vec<serde_json::Value> {
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(object) = parsed.as_object() else {
        return Vec::new();
    };
    let Some(records_value) = object.get("records") else {
        return Vec::new();
    };
    let Some(records) = records_value.as_array() else {
        return Vec::new();
    };
    if object.contains_key("job") {
        let Some(left) = object.get("job").and_then(job_fields_of) else {
            return Vec::new();
        };
        if !same_job(left, job) {
            return Vec::new();
        }
    }
    let mut kept: Vec<serde_json::Value> = Vec::new();
    for record in records {
        match record {
            serde_json::Value::Object(record_object) => {
                if !record_object.contains_key("job") {
                    kept.push(record.clone());
                    continue;
                }
                let Some(left) = record_object.get("job").and_then(job_fields_of) else {
                    continue;
                };
                if same_job(left, job) {
                    kept.push(record.clone());
                }
            }
            serde_json::Value::Array(_array) => kept.push(record.clone()),
            _other => {}
        }
    }
    return kept;
}

/// What:
///     Read one job's typed records from its file's text.
/// Why:
///     The next run reads the records this program wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readRunRecordsForJob({ dir, job });
/// ```
pub fn records_from_text(
    job: &RunJob,
    text: &str,
) -> Vec<RunRecord> {
    let mut records: Vec<RunRecord> = Vec::new();
    for mut value in kept_record_values(job, text) {
        // A kept record with no job field reads as the asked job,
        // as today's reader answers it; the filter above dropped every
        // record whose job was present but invalid or foreign.
        match value.as_object_mut() {
            Some(object) => {
                if !object.contains_key("job") {
                    object.insert(
                        String::from("job"),
                        serde_json::to_value(job).expect("a job always serializes to JSON"),
                    );
                }
            }
            None => continue,
        }
        match serde_json::from_value::<RunRecord>(value) {
            Ok(record) => records.push(record),
            Err(_refused) => {}
        }
    }
    return records;
}

/// What:
///     The file name one job's records are stored in.
/// Why:
///     Today's program writes and reads the same file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${jobKeyOf(job)}.json`;
/// ```
pub fn run_record_file_name(job: &RunJob) -> String {
    return format!("{}.json", job_key_of(job));
}

/// What:
///     The whole file text after adding one record and keeping the newest records.
/// Why:
///     The caller writes this text whole through its own temporary file and rename,
///     and today's program reads the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = [record, ...existing].slice(0, RUN_RECORDS_KEPT_PER_JOB);
/// `${JSON.stringify({ job: record.job, records, version: RUN_RECORD_VERSION }, null, 2)}\n`;
/// ```
pub fn updated_record_file_text(
    existing_text: &str,
    job: &RunJob,
    record: &RunRecord,
) -> String {
    // Records already kept for this job.
    let existing = kept_record_values(job, existing_text);
    // New list with this run first, bounded to the kept count.
    let mut records: Vec<serde_json::Value> = vec![
        serde_json::to_value(record).expect("a record always serializes to JSON"),
    ];
    for kept in existing {
        if records.len() >= RUN_RECORDS_KEPT_PER_JOB {
            break;
        }
        records.push(kept);
    }
    let file = RecordFile {
        job,
        records,
        version: RUN_RECORD_VERSION,
    };
    let mut text = record_file_text(&file);
    text.push('\n');
    return text;
}
