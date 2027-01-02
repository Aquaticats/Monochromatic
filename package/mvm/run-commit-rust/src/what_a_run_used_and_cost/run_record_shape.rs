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
