//! What:
//!     The record shape a run saves and the version and kept count beside it.
//! Why:
//!     The record text writer and the reader share one shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RunRecord = { ... };
//! ```

/// Import the job identity a record stores.
/// What:
///     `RunJob` holds the repository,
/// package folder and normalized command.
///     Its sibling is the job key,
/// which names the file.
/// Why:
///     Every saved record belongs to one job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunJob } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::job::RunJob;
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
/// Import the lenient stored-field readers.
/// What:
///     The `as_*` readers answer zero,
/// empty text or absent
///     for a stored field of the wrong kind;
///     `as_optional_value` reads an optional nested object.
/// Why:
///     A stored record with a mistyped field still reads,
///     as today's reader answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // typeof value === 'number' ? value : 0
/// ```
use crate::what_a_run_used_and_cost::numbers::{
    as_number_or_zero,
    as_optional_text,
    as_optional_value,
    as_text_or_empty,
    as_whole_or_zero,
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
/// Import the record JSON traits.
/// What:
///     `Serialize` and `Deserialize` spell the record as the JSON object
///     a record file stores and read it back,
/// field by field.
///     Their sibling is the open JSON value,
/// which carries no field names.
/// Why:
///     One definition carries today's field names and order
///     for the writer and the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunRecord = { ... };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     Record format version written into each file.
/// Why:
///     Today's program writes and reads version one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_RECORD_VERSION = 1;
/// ```
pub(crate) const RUN_RECORD_VERSION: u64 = 1;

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
pub(crate) const RUN_RECORDS_KEPT_PER_JOB: usize = 20;

/// What:
///     One run's saved record.
/// Why:
///     Every field today's program writes and reads stands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunRecord = { ... };
/// ```
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RunRecord {
    /// Seconds the caller's command ran.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub command_seconds: f64,
    /// What the run cost at the create's hourly price.
    #[serde(
        default,
        deserialize_with = "lax_cost",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost: Option<HourlyPrice>,
    /// ISO 8601 moment the record was written.
    #[serde(default, deserialize_with = "as_text_or_empty")]
    pub date: String,
    /// Job the run belonged to.
    pub job: RunJob,
    /// Whether the machine was a container or a virtual machine.
    #[serde(default, deserialize_with = "as_text_or_empty")]
    pub kind: String,
    /// Provider that ran the machine.
    #[serde(default, deserialize_with = "as_text_or_empty")]
    pub provider: String,
    /// Whether the machine was rented as spot or on-demand.
    #[serde(
        default,
        deserialize_with = "as_optional_text",
        skip_serializing_if = "Option::is_none"
    )]
    pub rental: Option<String>,
    /// Size facts the create knew,
    /// absent when it knew none.
    #[serde(
        default,
        deserialize_with = "lax_size",
        skip_serializing_if = "Option::is_none"
    )]
    pub size: Option<RecordSize>,
    /// Seconds spent on machine setup and guest preparation.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub setup_seconds: f64,
    /// Command exit status the run carried.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub status: f64,
    /// What the job used.
    #[serde(default, deserialize_with = "lax_usage")]
    pub usage: RunUsage,
    /// Record format version.
    #[serde(default, deserialize_with = "as_whole_or_zero")]
    pub version: u64,
}

/// What:
///     Read the stored cost object,
///     absent when it is no readable object.
/// Why:
///     A cost of the wrong kind stays absent
///     rather than failing the whole record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the cost object when present and readable, else undefined
/// ```
fn lax_cost<'de, D>(deserializer: D) -> Result<Option<HourlyPrice>, D::Error>
where
    D: serde::de::Deserializer<'de>,
{
    return as_optional_value(deserializer);
}

/// What:
///     Read the stored size object,
///     absent when it is no readable object.
/// Why:
///     A size of the wrong kind stays absent
///     rather than failing the whole record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the size object when present and readable, else undefined
/// ```
fn lax_size<'de, D>(deserializer: D) -> Result<Option<RecordSize>, D::Error>
where
    D: serde::de::Deserializer<'de>,
{
    return as_optional_value(deserializer);
}

/// What:
///     Read the stored usage object,
///     answering zeroes for a missing or unreadable one.
/// Why:
///     The typed reader never fails on one record;
///     the size choice validates the numbers it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (record.usage ?? {}) as RunUsage;
/// ```
fn lax_usage<'de, D>(deserializer: D) -> Result<RunUsage, D::Error>
where
    D: serde::de::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return Ok(serde_json::from_value(value).unwrap_or_default());
}
