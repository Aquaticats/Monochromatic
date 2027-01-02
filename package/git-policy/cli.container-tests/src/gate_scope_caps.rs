//! Gate unit and container caps and their refusal sentences.
//!
//! What:
//!  `GateCaps` holds the systemd unit bounds and the container process and memory bounds,
//!  `gate_caps_problems` names every unusable one,
//!  and `checked_gate_caps` returns the caps or a `NativeGateError`.
//! Why:
//!  The launch command refuses caps systemd cannot read before anything starts,
//!  and the captured fixtures freeze every message and its order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateCapsProblems, checkedGateCaps, defaultGateCaps } from './native-gate-caps.ts';
//! ```

/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     an unusable cap is reported through the same type every gate command catches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the JavaScript number text renderer.
///
/// What:
///     `javascript_number_to_string` prints a number as JavaScript `String(value)` does.
/// Why:
///     the captured cap refusals and unit properties print numbers with JavaScript spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
use git_policy_rented_try::rented_options_javascript_text::javascript_number_to_string;
/// Import the shared memory-size parser.
///
/// What:
///     `memory_bytes` validates a Podman memory size and converts it to bytes,
///     matching the shared TypeScript `memoryBytes`.
/// Why:
///     the container memory cap must accept exactly the grammar the container runner accepts,
///     and one reader keeps the gate and the runners from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { memoryBytes } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::memory_bytes;

/// Highest `IOWeight` a gate unit may carry.
///
/// What:
///     `MAXIMUM_UNIT_IO_WEIGHT` is `10.0`,
///     a JavaScript number sibling of a Rust integer;
///     `u64` would need casts when caps hold a number that may be fractional.
/// Why:
///     a per-command control group may not carry a weight above ten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const maximumUnitIoWeight = 10;
/// ```
pub const MAXIMUM_UNIT_IO_WEIGHT: f64 = 10.0;

/// Characters a systemd cap value such as `20G` or `1000%` may hold.
///
/// What:
///     `SYSTEMD_VALUE_CHARACTERS` is the ASCII letter,
///     digit,
///     dot and percent set;
///     its sibling a Unicode alphanumeric check would accept more than systemd reads.
/// Why:
///     the refusal names the first character outside this set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const systemdValueCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.%';
/// ```
const SYSTEMD_VALUE_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.%";

/// Everything one release gate caps.
///
/// What:
///     `GateCaps` owns the cap texts and numbers;
///     its siblings a tuple would lose field names and a borrowed struct would need lifetimes.
/// Why:
///     the launch reads every cap from one checked value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCaps = {
///   unitCpuQuota: string;
///   unitMemoryMax: string;
///   unitTasksMax: number;
///   unitIoWeight: number;
///   containerPidsLimit: number;
///   containerMemory?: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct GateCaps {
    /// `CPUQuota` of the gate's unit,
    /// as systemd reads it.
    pub unit_cpu_quota: String,
    /// `MemoryMax` of the gate's unit,
    /// as systemd reads it.
    pub unit_memory_max: String,
    /// `TasksMax` of the gate's unit,
    /// counted as threads and processes together.
    pub unit_tasks_max: f64,
    /// `IOWeight` of the gate's unit,
    /// from one to ten.
    pub unit_io_weight: f64,
    /// Processes the gate container may have,
    /// which is its `--pids-limit`.
    pub container_pids_limit: f64,
    /// Memory bound every container of the gate runs under,
    /// absent when the gate runs its own measured bounds.
    pub container_memory: Option<String>,
}

/// The caps every recorded gate ran with.
///
/// What:
///     returns the recorded defaults `1000%`,
///     `20G`,
///     `4000`,
///     `10`,
///     `512` and no container memory override.
/// Why:
///     a gate started without options keeps the values the recorded runs used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultGateCaps: GateCaps = {
///   unitCpuQuota: '1000%',
///   unitMemoryMax: '20G',
///   unitTasksMax: 4000,
///   unitIoWeight: 10,
///   containerPidsLimit: 512,
/// };
/// ```
pub fn default_gate_caps() -> GateCaps {
    return GateCaps {
        unit_cpu_quota: String::from("1000%"),
        unit_memory_max: String::from("20G"),
        unit_tasks_max: 4_000.0,
        unit_io_weight: 10.0,
        container_pids_limit: 512.0,
        container_memory: None,
    };
}

/// Why one text cap is unusable,
/// or nothing when it can be read.
///
/// What:
///     returns one sentence for an empty value or for the first character systemd does not read.
/// Why:
///     the launch refuses such a value before systemd sees a property it cannot parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textCapProblem({ value, name }): readonly string[]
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

/// Tells whether a JavaScript number is a whole number from one.
///
/// What:
///     checks finiteness,
///     no fractional part and a value of at least one;
///     `f64` is used because caps arrive as JavaScript numbers and a refusal can name `1.5`.
/// Why:
///     whole-number caps are written into unit arguments and must not be fractional.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isInteger(value) && value >= 1
/// ```
fn is_whole_from_one(value: f64) -> bool {
    return value.is_finite() && value.fract() == 0.0 && value >= 1.0;
}

/// Why one whole-number cap is unusable,
/// or nothing when it can be used.
///
/// What:
///     returns one sentence naming the option and the JavaScript number text,
///     or an empty list when the value is a whole number from one.
/// Why:
///     task and process bounds have the same refusal shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeCapProblem({ value, name }): readonly string[] {
///   return Number.isInteger(value) && value >= 1 ? [] : [`${name} ${String(value)} is not a whole number from one.`];
/// }
/// ```
pub fn whole_cap_problem(
    value: f64,
    name: &str,
) -> Vec<String> {
    if is_whole_from_one(value) {
        return Vec::new();
    }
    return vec![format!(
        "{name} {} is not a whole number from one.",
        javascript_number_to_string(value)
    )];
}

/// Why a container memory bound is unusable,
/// or nothing when it can be read.
///
/// What:
///     when a memory bound is present,
///     parses it with the existing gate memory-size reader and returns one sentence on failure.
/// Why:
///     the bound must use the same grammar the container runner accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerMemoryProblems({ memory }): readonly string[]
/// ```
fn container_memory_problems(memory: Option<&str>) -> Vec<String> {
    let Some(text) = memory else {
        return Vec::new();
    };
    match memory_bytes(text) {
        Ok(_bytes) => {
            return Vec::new();
        }
        Err(_error) => {
            return vec![format!(
                "--container-memory \"{text}\" is not a memory size: a whole number of bytes with an optional unit b, k, m or g, as in 3g or 2048m."
            )];
        }
    }
}

/// Why a gate's caps cannot be used,
/// one line each.
///
/// What:
///     checks the CPU and memory texts,
///     the task and process bounds,
///     the disk weight and the container memory bound in the captured order.
/// Why:
///     one refusal names every unusable cap so a person fixes them in one round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateCapsProblems({ caps }): readonly string[]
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
    problems.extend(whole_cap_problem(caps.unit_tasks_max, "--unit-tasks-max"));
    problems.extend(whole_cap_problem(
        caps.container_pids_limit,
        "--container-pids-limit",
    ));
    if caps.unit_io_weight > MAXIMUM_UNIT_IO_WEIGHT {
        problems.push(format!(
            "--unit-io-weight {} is above {}, the highest disk weight a per-command control group may carry (rule RXI).",
            javascript_number_to_string(caps.unit_io_weight),
            javascript_number_to_string(MAXIMUM_UNIT_IO_WEIGHT)
        ));
    } else {
        problems.extend(whole_cap_problem(caps.unit_io_weight, "--unit-io-weight"));
    }
    problems.extend(container_memory_problems(caps.container_memory.as_deref()));
    return problems;
}

/// Refuse caps systemd could not read,
/// before anything starts.
///
/// What:
///     returns the caps unchanged,
///     or one refusal whose first line is `the gate's caps cannot be used:` and whose following lines are each problem.
/// Why:
///     the launch reports one intact sentence and never lets a bad cap reach systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkedGateCaps({ caps }): GateCaps {
///   const problems = gateCapsProblems({ caps });
///   if (problems.length > 0) throw new NativeGateError(`the gate's caps cannot be used: ${problems.join('\n')}`);
///   return caps;
/// }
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
