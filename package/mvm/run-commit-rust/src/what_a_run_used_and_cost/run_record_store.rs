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
/// Import the price and size types a record carries.
/// What:
///     `HourlyPrice` and `RecordSize` are the record's cost and size fields.
///     Their sibling is `RunMachineSize`,
/// which also holds the hourly price.
/// Why:
///     A record keeps the cost separately and drops the price from its size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunMachineHourlyPrice } from './machine-facts.ts';
/// ```
use crate::what_a_run_used_and_cost::machine_facts::{
    HourlyPrice,
    RecordSize,
};
/// Import JavaScript number spelling for the file's JSON.
/// What:
///     `javascript_to_string` writes numbers as JavaScript's `JSON.stringify` does.
///     Its sibling `serde_json`'s number writer writes `1.0` where JavaScript writes `1`.
/// Why:
///     The record file is written by `JSON.stringify(file, null, 2)` today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
use crate::what_a_run_used_and_cost::numbers::javascript_to_string;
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
///     Record format version written into each file.
/// Why:
///     Today's program writes and reads version one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_RECORD_VERSION = 1;
/// ```
pub const RUN_RECORD_VERSION: f64 = 1.0;

/// What:
///     Newest records kept per job.
/// Why:
///     Older records go when a new record is added,
///     matching today's store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_RECORDS_KEPT_PER_JOB = 20;
/// ```
pub const RUN_RECORDS_KEPT_PER_JOB: usize = 20;

/// What:
///     One run's saved record.
/// Why:
///     Every field today's program writes and reads stands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunRecord = { ... };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RunRecord {
    /// Seconds the caller's command ran.
    pub command_seconds: f64,
    /// What the run cost at the create's hourly price.
    pub cost: Option<HourlyPrice>,
    /// ISO 8601 moment the record was written.
    pub date: String,
    /// Job the run belonged to.
    pub job: RunJob,
    /// Whether the machine was a container or a virtual machine.
    pub kind: String,
    /// Provider that ran the machine.
    pub provider: String,
    /// Whether the machine was rented as spot or on-demand.
    pub rental: Option<String>,
    /// Size facts the create knew,
    /// absent when it knew none.
    pub size: Option<RecordSize>,
    /// Seconds spent on machine setup and guest preparation.
    pub setup_seconds: f64,
    /// Command exit status the run carried.
    pub status: f64,
    /// What the job used.
    pub usage: RunUsage,
    /// Record format version.
    pub version: u64,
}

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
///     A job identity as the JSON object the record file stores.
/// Why:
///     The file's job and each record's job carry these three fields in today's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { command, packageFolder, repository }
/// ```
fn job_json(job: &RunJob) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    object.insert(
        String::from("command"),
        serde_json::Value::String(job.command.clone()),
    );
    object.insert(
        String::from("packageFolder"),
        serde_json::Value::String(job.package_folder.clone()),
    );
    object.insert(
        String::from("repository"),
        serde_json::Value::String(job.repository.clone()),
    );
    return serde_json::Value::Object(object);
}

/// What:
///     A number as a JSON value the way `JSON.stringify` writes it.
/// Why:
///     The record carries doubles and JavaScript writes every one by its own number rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value));
/// ```
fn number_json(value: f64) -> serde_json::Value {
    if value.is_finite() {
        return serde_json::Value::Number(
            serde_json::Number::from_f64(value).expect("a finite double becomes a JSON number"),
        );
    }
    return serde_json::Value::Null;
}

/// What:
///     The usage as the JSON object a record stores.
/// Why:
///     Field order matches today's `JSON.stringify` output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...after, ...sync, averageProcessors, ... };
/// ```
fn usage_json(usage: &RunUsage) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    if let Some(after) = usage.after_command_seconds {
        object.insert(String::from("afterCommandSeconds"), number_json(after));
    }
    if let Some(sync) = usage.sync_seconds {
        object.insert(String::from("syncSeconds"), number_json(sync));
    }
    object.insert(
        String::from("averageProcessors"),
        number_json(usage.average_processors),
    );
    if let Some(checkout) = usage.checkout_seconds {
        object.insert(String::from("checkoutSeconds"), number_json(checkout));
    }
    object.insert(
        String::from("commandSeconds"),
        number_json(usage.command_seconds),
    );
    object.insert(String::from("cpuSeconds"), number_json(usage.cpu_seconds));
    object.insert(
        String::from("highestProcessors"),
        number_json(usage.highest_processors),
    );
    object.insert(
        String::from("machineCreateSeconds"),
        number_json(usage.machine_create_seconds),
    );
    object.insert(String::from("memoryKills"), number_json(usage.memory_kills));
    object.insert(
        String::from("peakMemoryBytes"),
        number_json(usage.peak_memory_bytes),
    );
    object.insert(
        String::from("setupSeconds"),
        number_json(usage.setup_seconds),
    );
    if let Some(tools) = usage.tools_seconds {
        object.insert(String::from("toolsSeconds"), number_json(tools));
    }
    return serde_json::Value::Object(object);
}

/// What:
///     One record as the JSON object the file stores.
/// Why:
///     The record's fields and their order match today's `JSON.stringify` output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { commandSeconds, ...cost, date, job, kind, provider, ...rental, ...size, setupSeconds, status, usage, version }
/// ```
fn record_json(record: &RunRecord) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    object.insert(
        String::from("commandSeconds"),
        number_json(record.command_seconds),
    );
    if let Some(cost) = &record.cost {
        let mut cost_object = serde_json::Map::new();
        cost_object.insert(String::from("amount"), number_json(cost.amount));
        cost_object.insert(
            String::from("currency"),
            serde_json::Value::String(cost.currency.clone()),
        );
        object.insert(String::from("cost"), serde_json::Value::Object(cost_object));
    }
    object.insert(
        String::from("date"),
        serde_json::Value::String(record.date.clone()),
    );
    object.insert(String::from("job"), job_json(&record.job));
    object.insert(
        String::from("kind"),
        serde_json::Value::String(record.kind.clone()),
    );
    object.insert(
        String::from("provider"),
        serde_json::Value::String(record.provider.clone()),
    );
    if let Some(rental) = &record.rental {
        object.insert(
            String::from("rental"),
            serde_json::Value::String(rental.clone()),
        );
    }
    if let Some(size) = &record.size {
        let mut size_object = serde_json::Map::new();
        if let Some(vcpus) = size.vcpus {
            size_object.insert(String::from("vcpus"), number_json(vcpus));
        }
        if let Some(memory) = size.memory_gib {
            size_object.insert(String::from("memoryGiB"), number_json(memory));
        }
        if let Some(name) = &size.name {
            size_object.insert(
                String::from("name"),
                serde_json::Value::String(name.clone()),
            );
        }
        object.insert(String::from("size"), serde_json::Value::Object(size_object));
    }
    object.insert(
        String::from("setupSeconds"),
        number_json(record.setup_seconds),
    );
    object.insert(String::from("status"), number_json(record.status));
    object.insert(String::from("usage"), usage_json(&record.usage));
    object.insert(String::from("version"), number_json(record.version as f64));
    return serde_json::Value::Object(object);
}

/// What:
///     The JSON text `JSON.stringify(value, null, 2)` writes for one value.
/// Why:
///     `serde_json`'s pretty writer formats double numbers as `1.0`,
///     while JavaScript writes the same number as `1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
fn json_pretty(
    value: &serde_json::Value,
    indent: usize,
    out: &mut String,
) {
    match value {
        serde_json::Value::Null => out.push_str("null"),
        serde_json::Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        serde_json::Value::Number(number) => {
            let double = number.as_f64().unwrap_or(0.0);
            if double.is_finite() {
                out.push_str(javascript_to_string(double).as_str());
            } else {
                out.push_str("null");
            }
        }
        serde_json::Value::String(text) => {
            out.push_str(
                serde_json::to_string(text)
                    .expect("a string always serializes to JSON")
                    .as_str(),
            );
        }
        serde_json::Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                out.push_str(" ".repeat(indent + 2).as_str());
                json_pretty(item, indent + 2, out);
            }
            out.push('\n');
            out.push_str(" ".repeat(indent).as_str());
            out.push(']');
        }
        serde_json::Value::Object(fields) => {
            if fields.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (index, (name, field)) in fields.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                out.push_str(" ".repeat(indent + 2).as_str());
                out.push_str(
                    serde_json::to_string(name)
                        .expect("a field name always serializes to JSON")
                        .as_str(),
                );
                out.push_str(": ");
                json_pretty(field, indent + 2, out);
            }
            out.push('\n');
            out.push_str(" ".repeat(indent).as_str());
            out.push('}');
        }
    }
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
