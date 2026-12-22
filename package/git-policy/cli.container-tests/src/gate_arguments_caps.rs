//! What:
//!  The caps one release gate and one check scope carry,
//!  their recorded defaults and every refusal check.
//! Why:
//!  The TypeScript gate validates systemd unit values and container memory before a start,
//!  and names every unusable cap in one sentence.
//!  Captured from `package/git-policy/cli/bin/native-gate-caps.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { defaultGateCaps, gateCapsProblems, checkedGateCaps } from './native-gate-caps.ts';
//! ```

/// Import the shared container memory grammar.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::memory_bytes;
/// Import the gate refusal returned by `checked_gate_caps`.
use crate::gate_arguments_error::NativeGateError;
/// Import serde derives so fixture records read and write the recorded caps shape.
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  `CPUQuota` of the gate unit.
/// Why:
///  The recorded gate runs started with `1000%`.
pub const DEFAULT_UNIT_CPU_QUOTA: &str = "1000%";
/// What:
///  `MemoryMax` of the gate unit.
/// Why:
///  The recorded gate runs started with `20G`.
pub const DEFAULT_UNIT_MEMORY_MAX: &str = "20G";
/// What:
///  `TasksMax` of the gate unit.
/// Why:
///  The recorded gate runs started with 4000 tasks.
pub const DEFAULT_UNIT_TASKS_MAX: u64 = 4_000;
/// What:
///  `IOWeight` of the gate unit.
/// Why:
///  The lowest disk weight a per-command control group carries is 10.
pub const DEFAULT_UNIT_IO_WEIGHT: u64 = 10;
/// What:
///  Processes the gate container may have.
/// Why:
///  The recorded gate runs started with 512 tasks.
pub const DEFAULT_CONTAINER_PIDS_LIMIT: u64 = 512;
/// What:
///  Highest `IOWeight` a per-command control group may carry.
/// Why:
///  Rule `RXI` caps a per-command cgroup at ten.
pub const MAXIMUM_UNIT_IO_WEIGHT: u64 = 10;

/// Characters systemd reads in a text resource value.
const SYSTEMD_VALUE_CHARACTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.%";

/// What:
///  The four caps of one systemd unit or scope.
/// Why:
///  Gate and scope CLIs share these fields and their refusal checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitCaps = { unitCpuQuota: string; unitMemoryMax: string; unitTasksMax: number; unitIoWeight: number };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitCaps {
    /// `CPUQuota` as systemd reads it.
    pub unit_cpu_quota: String,
    /// `MemoryMax` as systemd reads it.
    pub unit_memory_max: String,
    /// `TasksMax` in tasks.
    pub unit_tasks_max: f64,
    /// `IOWeight` from one to ten.
    pub unit_io_weight: f64,
}

/// What:
///  Every value one release gate caps.
/// Why:
///  A gate start and the option parser share one typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCaps = UnitCaps & { containerPidsLimit: number; containerMemory?: string };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateCaps {
    /// `CPUQuota` of the gate unit.
    pub unit_cpu_quota: String,
    /// `MemoryMax` of the gate unit.
    pub unit_memory_max: String,
    /// `TasksMax` of the gate unit.
    pub unit_tasks_max: f64,
    /// `IOWeight` of the gate unit.
    pub unit_io_weight: f64,
    /// Processes the gate container may have.
    pub container_pids_limit: f64,
    /// Memory bound every gate container runs under,
    /// absent when the gate runs its own measured bounds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_memory: Option<String>,
}

/// The caps every recorded gate ran with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultGateCaps: GateCaps = { unitCpuQuota: '1000%', unitMemoryMax: '20G', unitTasksMax: 4000, unitIoWeight: 10, containerPidsLimit: 512 };
/// ```
pub fn default_gate_caps() -> GateCaps {
    return GateCaps {
        unit_cpu_quota: DEFAULT_UNIT_CPU_QUOTA.to_string(),
        unit_memory_max: DEFAULT_UNIT_MEMORY_MAX.to_string(),
        unit_tasks_max: DEFAULT_UNIT_TASKS_MAX as f64,
        unit_io_weight: DEFAULT_UNIT_IO_WEIGHT as f64,
        container_pids_limit: DEFAULT_CONTAINER_PIDS_LIMIT as f64,
        container_memory: None,
    };
}

/// Why one text cap cannot be read,
/// or no entry when it can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textCapProblem({ value, name }): string[]
/// ```
pub fn text_cap_problem(
    value: &str,
    name: &str,
) -> Vec<String> {
    if value.is_empty() {
        return vec![format!(
            "{name} is empty, and systemd reads a cap from a value such as 20G or 1000%."
        )];
    }
    for character in value.chars() {
        if !SYSTEMD_VALUE_CHARACTERS.contains(character) {
            return vec![format!(
                "{name} \"{value}\" holds a character systemd does not read in a cap value; use letters, digits, \".\" and \"%\" as in 20G or 1000%."
            )];
        }
    }
    return Vec::new();
}

/// Why one whole-number cap cannot be used,
/// or no entry when it can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeCapProblem({ value, name }): string[]
/// ```
pub fn whole_cap_problem(
    value: f64,
    name: &str,
) -> Vec<String> {
    if value.is_finite() && value.fract() == 0.0 && value >= 1.0 {
        return Vec::new();
    }
    return vec![format!(
        "{name} {} is not a whole number from one.",
        value
    )];
}

/// Why a container memory bound cannot be read,
/// or no entry when it can.
fn container_memory_problem(memory: &str) -> Vec<String> {
    match memory_bytes(memory) {
        Ok(_bytes) => {
            return Vec::new();
        }
        Err(_error) => {
            return vec![format!(
                "--container-memory \"{memory}\" is not a memory size: a whole number of bytes with an optional unit b, k, m or g, as in 3g or 2048m."
            )];
        }
    }
}

/// Why one unit's four caps cannot be used,
/// in the order the options are listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitCapsProblems(caps: UnitCaps): string[]
/// ```
pub fn unit_caps_problems(caps: &UnitCaps) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    problems.extend(text_cap_problem(
        caps.unit_cpu_quota.as_str(),
        "--unit-cpu-quota",
    ));
    problems.extend(text_cap_problem(
        caps.unit_memory_max.as_str(),
        "--unit-memory-max",
    ));
    problems.extend(whole_cap_problem(
        caps.unit_tasks_max,
        "--unit-tasks-max",
    ));
    if caps.unit_io_weight > MAXIMUM_UNIT_IO_WEIGHT as f64 {
        problems.push(format!(
            "--unit-io-weight {} is above {MAXIMUM_UNIT_IO_WEIGHT}, the highest disk weight a per-command control group may carry (rule RXI).",
            caps.unit_io_weight
        ));
    } else {
        problems.extend(whole_cap_problem(
            caps.unit_io_weight,
            "--unit-io-weight",
        ));
    }
    return problems;
}

/// Why one gate's caps cannot be used,
/// one line per refusal in option order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateCapsProblems({ caps }): string[]
/// ```
pub fn gate_caps_problems(caps: &GateCaps) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    problems.extend(text_cap_problem(
        caps.unit_cpu_quota.as_str(),
        "--unit-cpu-quota",
    ));
    problems.extend(text_cap_problem(
        caps.unit_memory_max.as_str(),
        "--unit-memory-max",
    ));
    problems.extend(whole_cap_problem(
        caps.unit_tasks_max,
        "--unit-tasks-max",
    ));
    problems.extend(whole_cap_problem(
        caps.container_pids_limit,
        "--container-pids-limit",
    ));
    if caps.unit_io_weight > MAXIMUM_UNIT_IO_WEIGHT as f64 {
        problems.push(format!(
            "--unit-io-weight {} is above {MAXIMUM_UNIT_IO_WEIGHT}, the highest disk weight a per-command control group may carry (rule RXI).",
            caps.unit_io_weight
        ));
    } else {
        problems.extend(whole_cap_problem(
            caps.unit_io_weight,
            "--unit-io-weight",
        ));
    }
    if let Some(memory) = caps.container_memory.as_deref() {
        problems.extend(container_memory_problem(memory));
    }
    return problems;
}

/// Refuse caps systemd could not read before anything starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkedGateCaps({ caps }): GateCaps
/// ```
pub fn checked_gate_caps(caps: GateCaps) -> Result<GateCaps, NativeGateError> {
    let problems: Vec<String> = gate_caps_problems(&caps);
    if !problems.is_empty() {
        return Err(NativeGateError::new(format!(
            "the gate's caps cannot be used: {}",
            problems.join("\n")
        )));
    }
    return Ok(caps);
}

/// Refuse one check scope's caps systemd could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkedScopeCaps({ caps }): ScopeCaps
/// ```
pub fn checked_unit_caps(caps: UnitCaps) -> Result<UnitCaps, NativeGateError> {
    let problems: Vec<String> = unit_caps_problems(&caps);
    if !problems.is_empty() {
        return Err(NativeGateError::new(format!(
            "the check scope's caps cannot be used: {}",
            problems.join("\n")
        )));
    }
    return Ok(caps);
}

/// Sidecar unit controls for the gate and scope caps.
#[cfg(test)]
#[path = "gate_arguments_caps_tests.rs"]
mod tests;
