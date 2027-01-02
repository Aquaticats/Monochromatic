//! What:
//!     Writing a record and its usage as the JSON objects a record file stores.
//! Why:
//!     Field order and number spelling match today's `JSON.stringify` output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.stringify(record, null, 2);
//! ```

/// Import the job identity the stored job carries.
/// What:
///     `RunJob` holds the repository,
/// package folder and normalized command.
///     Its sibling is the job key,
/// which names the file.
/// Why:
///     Each stored job object spells these three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunJob } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::job::RunJob;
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
/// Import the record shape the stored objects spell.
/// What:
///     `RunRecord` and `RunUsage` are the record and usage fields written here.
///     Their sibling is the file text,
/// which wraps these objects.
/// Why:
///     Every record object is built from one `RunRecord`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunRecord } from './run_record_store.ts';
/// ```
use crate::what_a_run_used_and_cost::run_record_shape::RunRecord;
/// Import the measured usage a record keeps.
/// What:
///     `RunUsage` is the record's whole `usage` object.
///     Its sibling is the guest reading,
/// which is not stored.
/// Why:
///     The usage object is written from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunUsage } from './run-usage.ts';
/// ```
use crate::what_a_run_used_and_cost::run_usage::RunUsage;

/// What:
///     A job identity as the JSON object the record file stores.
/// Why:
///     The file's job and each record's job carry these three fields in today's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { command, packageFolder, repository }
/// ```
pub(crate) fn job_json(job: &RunJob) -> serde_json::Value {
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
pub(crate) fn number_json(value: f64) -> serde_json::Value {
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
pub(crate) fn record_json(record: &RunRecord) -> serde_json::Value {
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
pub(crate) fn json_pretty(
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
