//! What:
//!  Typed clap arguments the new gate and check-scope command lines share.
//! Why:
//!  The legacy parser stays for the captured TypeScript command-line semantics,
//!  while new Rust CLIs get clap's grammar and one typed conversion into the cap records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateOptions, gateCapsFromOptions, deadlineMillisecondsOption } from './native-gate-arguments.ts';
//! ```

/// Import the option names so the grammar and messages share one spelling.
use crate::gate_arguments::{
    CONTAINER_MEMORY_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CPU_QUOTA_OPTION,
    IO_WEIGHT_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    deadline_milliseconds_from_seconds,
    gate_caps_from_values,
    unit_caps_from_values,
    whole_number,
};
/// Import the cap records and the gate defaults.
use crate::gate_arguments_caps::{
    GateCaps,
    UnitCaps,
};
/// Import the gate refusal type.
use crate::gate_arguments_error::NativeGateError;
/// Import the clap argument derive.
use clap::Args;
/// Import the ordered map used to feed the shared value readers.
use std::collections::BTreeMap;

/// The four unit cap options a check scope accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { unitCpuQuota?: string; unitMemoryMax?: string; unitTasksMax?: number; unitIoWeight?: number }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct UnitCapsArguments {
    /// `--unit-cpu-quota <VALUE>`.
    #[arg(long = "unit-cpu-quota", value_name = "VALUE")]
    pub unit_cpu_quota: Option<String>,
    /// `--unit-memory-max <VALUE>`.
    #[arg(long = "unit-memory-max", value_name = "VALUE")]
    pub unit_memory_max: Option<String>,
    /// `--unit-tasks-max <COUNT>`.
    #[arg(long = "unit-tasks-max", value_name = "COUNT")]
    pub unit_tasks_max: Option<String>,
    /// `--unit-io-weight <WEIGHT>`.
    #[arg(long = "unit-io-weight", value_name = "WEIGHT")]
    pub unit_io_weight: Option<String>,
}

/// Helpers on the scope caps arguments.
impl UnitCapsArguments {
    /// Collect the given values and validate them over caller defaults.
    pub fn unit_caps(
        &self,
        defaults: &UnitCaps,
    ) -> Result<UnitCaps, NativeGateError> {
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        if let Some(value) = self.unit_cpu_quota.as_ref() {
            values.insert(CPU_QUOTA_OPTION.to_string(), value.clone());
        }
        if let Some(value) = self.unit_memory_max.as_ref() {
            values.insert(MEMORY_MAX_OPTION.to_string(), value.clone());
        }
        if let Some(value) = self.unit_tasks_max.as_ref() {
            values.insert(TASKS_MAX_OPTION.to_string(), value.clone());
        }
        if let Some(value) = self.unit_io_weight.as_ref() {
            values.insert(IO_WEIGHT_OPTION.to_string(), value.clone());
        }
        return unit_caps_from_values(&values, defaults);
    }
}

/// The six cap options a gate command accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { unitCpuQuota?: string; unitMemoryMax?: string; unitTasksMax?: number; unitIoWeight?: number; containerPidsLimit?: number; containerMemory?: string }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GateCapsArguments {
    /// `--unit-cpu-quota <VALUE>`.
    #[arg(long = "unit-cpu-quota", value_name = "VALUE")]
    pub unit_cpu_quota: Option<String>,
    /// `--unit-memory-max <VALUE>`.
    #[arg(long = "unit-memory-max", value_name = "VALUE")]
    pub unit_memory_max: Option<String>,
    /// `--unit-tasks-max <COUNT>`.
    #[arg(long = "unit-tasks-max", value_name = "COUNT")]
    pub unit_tasks_max: Option<String>,
    /// `--unit-io-weight <WEIGHT>`.
    #[arg(long = "unit-io-weight", value_name = "WEIGHT")]
    pub unit_io_weight: Option<String>,
    /// `--container-pids-limit <COUNT>`.
    #[arg(long = "container-pids-limit", value_name = "COUNT")]
    pub container_pids_limit: Option<String>,
    /// `--container-memory <SIZE>`.
    #[arg(long = "container-memory", value_name = "SIZE")]
    pub container_memory: Option<String>,
}

/// Helpers on the gate caps arguments.
impl GateCapsArguments {
    /// Collect the given values and resolve the gate caps over the recorded defaults.
    pub fn gate_caps(&self) -> Result<GateCaps, NativeGateError> {
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        if let Some(value) = self.unit_cpu_quota.as_ref() {
            values.insert(CPU_QUOTA_OPTION.to_string(), value.clone());
        }
        if let Some(value) = self.unit_memory_max.as_ref() {
            values.insert(MEMORY_MAX_OPTION.to_string(), value.clone());
        }
        if let Some(value) = self.unit_tasks_max.as_ref() {
            values.insert(TASKS_MAX_OPTION.to_string(), value.clone());
        }
        if let Some(value) = self.unit_io_weight.as_ref() {
            values.insert(IO_WEIGHT_OPTION.to_string(), value.clone());
        }
        if let Some(value) = self.container_pids_limit.as_ref() {
            values.insert(CONTAINER_PIDS_LIMIT_OPTION.to_string(), value.clone());
        }
        if let Some(value) = self.container_memory.as_ref() {
            values.insert(CONTAINER_MEMORY_OPTION.to_string(), value.clone());
        }
        return gate_caps_from_values(&values);
    }
}

/// The deadline option a bounded gate or scope command accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { deadlineSeconds?: string }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GateDeadlineArguments {
    /// `--deadline-seconds <SECONDS>`.
    #[arg(long = "deadline-seconds", value_name = "SECONDS")]
    pub deadline_seconds: Option<String>,
}

/// Helpers on the deadline arguments.
impl GateDeadlineArguments {
    /// Validate the given deadline or the caller's fallback into milliseconds.
    pub fn deadline_milliseconds(
        &self,
        fallback_seconds: u64,
    ) -> Result<u64, NativeGateError> {
        let seconds: u64 = match self.deadline_seconds.as_deref() {
            Some(text) => whole_number(text, "--deadline-seconds")?,
            None => fallback_seconds,
        };
        return deadline_milliseconds_from_seconds(seconds, "--deadline-seconds");
    }
}
