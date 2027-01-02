//! What:
//!     The run record's shape,
//!     its job file name,
//!     filtering the records of one job from a file's text,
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
/// Import the hourly price a stored record keeps.
/// What:
///     `HourlyPrice` holds the amount and currency of a stored cost.
///     Its sibling is the record size,
/// which carries no price.
/// Why:
///     A typed record keeps its cost as this pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunMachineHourlyPrice } from './machine-facts.ts';
/// ```
use crate::what_a_run_used_and_cost::machine_facts::HourlyPrice;
/// Import the record's size facts.
/// What:
///     `RecordSize` holds the size numbers a stored record keeps.
///     Its sibling is `HourlyPrice`,
/// which a record keeps separately.
/// Why:
///     A typed record keeps its size as these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunMachineSize } from './machine-facts.ts';
/// ```
use crate::what_a_run_used_and_cost::machine_facts::RecordSize;
/// Import the record's JSON object and the pretty printer the file text uses.
/// What:
///     `record_json` and `json_pretty` build one record object and the whole file's text.
///     Their sibling is the file text,
/// which adds the job wrapper around the records.
/// Why:
///     The updated file text wraps the new record object and prints it as JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordJson } from './record_as_json.ts';
/// ```
use crate::what_a_run_used_and_cost::record_as_json::{
    job_json,
    json_pretty,
    number_json,
    record_json,
};
/// Import the record shape and its version.
/// What:
///     `RunRecord`,
/// `RecordSize` and `RUN_RECORD_VERSION` name the stored record.
///     Their sibling is the record text,
/// which spells it in JSON.
/// Why:
///     The reader turns stored JSON into these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_RECORD_VERSION, type RunRecord } from './run-record-store.ts';
/// ```
use crate::what_a_run_used_and_cost::run_record_shape::{
    RUN_RECORD_VERSION,
    RUN_RECORDS_KEPT_PER_JOB,
    RunRecord,
};
/// Import the measured usage a record keeps.
/// What:
///     `RunUsage` is the record's whole `usage` object.
///     Its sibling is the guest reading,
/// which is not stored.
/// Why:
///     The next run's size choice reads the stored usage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunUsage } from './run-usage.ts';
/// ```
use crate::what_a_run_used_and_cost::run_usage::RunUsage;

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
///     One number field of a stored record,
///     or zero when absent or not a number.
/// Why:
///     A record this program wrote always carries its numbers;
///     a foreign field reads as zero rather than failing the whole list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof record.status === 'number' ? record.status : 0;
/// ```
fn stored_number(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> f64 {
    return object
        .get(name)
        .and_then(|value| return value.as_f64())
        .unwrap_or(0.0);
}

/// What:
///     One optional number field of a stored record.
/// Why:
///     Optional spans stay absent when the stored record did not carry them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof record.afterCommandSeconds === 'number' ? record.afterCommandSeconds : undefined;
/// ```
fn stored_optional_number(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Option<f64> {
    return object.get(name).and_then(|value| return value.as_f64());
}

/// What:
///     One usage field of a stored record,
///     answering zeroes for a missing object.
/// Why:
///     The typed reader never fails on one record;
///     the size choice validates the numbers it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (record.usage ?? {}) as RunUsage;
/// ```
fn stored_usage(value: &serde_json::Value) -> RunUsage {
    let empty = serde_json::Map::new();
    let object = value.as_object().unwrap_or(&empty);
    return RunUsage {
        setup_seconds: stored_number(object, "setupSeconds"),
        command_seconds: stored_number(object, "commandSeconds"),
        after_command_seconds: stored_optional_number(object, "afterCommandSeconds"),
        sync_seconds: stored_optional_number(object, "syncSeconds"),
        cpu_seconds: stored_number(object, "cpuSeconds"),
        average_processors: stored_number(object, "averageProcessors"),
        highest_processors: stored_number(object, "highestProcessors"),
        machine_create_seconds: stored_number(object, "machineCreateSeconds"),
        checkout_seconds: stored_optional_number(object, "checkoutSeconds"),
        tools_seconds: stored_optional_number(object, "toolsSeconds"),
        peak_memory_bytes: stored_number(object, "peakMemoryBytes"),
        memory_kills: stored_number(object, "memoryKills"),
    };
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
    for value in kept_record_values(job, text) {
        let Some(object) = value.as_object() else {
            continue;
        };
        // The record's job, or the asked job for a record that carried none.
        let record_job = object.get("job").and_then(job_fields_of).map_or_else(
            || return job.clone(),
            |(command, package_folder, repository)| {
                return RunJob {
                    command: String::from(command),
                    package_folder: String::from(package_folder),
                    repository: String::from(repository),
                };
            },
        );
        // The record's cost, when the stored record priced the run.
        let cost = object.get("cost").and_then(|cost_value| {
            let cost_object = cost_value.as_object()?;
            return Some(HourlyPrice {
                amount: stored_number(cost_object, "amount"),
                currency: String::from(
                    cost_object
                        .get("currency")
                        .and_then(|currency| return currency.as_str())
                        .unwrap_or(""),
                ),
            });
        });
        // The record's size, when the stored record knew one.
        let size = object.get("size").and_then(|size_value| {
            let size_object = size_value.as_object()?;
            return Some(RecordSize {
                vcpus: stored_optional_number(size_object, "vcpus"),
                memory_gib: stored_optional_number(size_object, "memoryGiB"),
                name: size_object
                    .get("name")
                    .and_then(|name| return name.as_str())
                    .map(String::from),
            });
        });
        records.push(RunRecord {
            command_seconds: stored_number(object, "commandSeconds"),
            cost,
            date: String::from(
                object
                    .get("date")
                    .and_then(|date| return date.as_str())
                    .unwrap_or(""),
            ),
            job: record_job,
            kind: String::from(
                object
                    .get("kind")
                    .and_then(|kind| return kind.as_str())
                    .unwrap_or(""),
            ),
            provider: String::from(
                object
                    .get("provider")
                    .and_then(|provider| return provider.as_str())
                    .unwrap_or(""),
            ),
            rental: object
                .get("rental")
                .and_then(|rental| return rental.as_str())
                .map(String::from),
            size,
            setup_seconds: stored_number(object, "setupSeconds"),
            status: stored_number(object, "status"),
            usage: object.get("usage").map_or_else(
                || {
                    return stored_usage(&serde_json::Value::Null);
                },
                stored_usage,
            ),
            version: stored_number(object, "version") as u64,
        });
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
    let mut records: Vec<serde_json::Value> = vec![record_json(record)];
    for kept in existing {
        if records.len() >= RUN_RECORDS_KEPT_PER_JOB {
            break;
        }
        records.push(kept);
    }
    let mut file = serde_json::Map::new();
    file.insert(String::from("job"), job_json(job));
    file.insert(String::from("records"), serde_json::Value::Array(records));
    file.insert(String::from("version"), number_json(RUN_RECORD_VERSION));
    let value = serde_json::Value::Object(file);
    let mut text = String::new();
    json_pretty(&value, 0, &mut text);
    text.push('\n');
    return text;
}
