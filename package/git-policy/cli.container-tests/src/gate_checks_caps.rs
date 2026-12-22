//! What:
//!  The scope caps one gate's checks unit carries and their validation.
//! Why:
//!  `native-gate-checks-start.ts` calls `checkedScopeCaps` from
//!  `native-capped-scope-command.ts`,
//!  which uses `textCapProblem` and `wholeCapProblem` from `native-gate-caps.ts`;
//!  those helpers refuse unusable values before any record or unit is started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { checkedScopeCaps, scopeCapsProblems, type ScopeCaps } from './native-capped-scope-command.ts';
//! ```

/// Import the gate command refusal type for the sentence a bad cap set earns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// Characters a systemd resource value is made of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const systemdValueCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.%';
/// ```
const SYSTEMD_VALUE_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.%";

/// Highest disk weight a per-command control group may carry.
///
/// What:
///  `f64` matches the TypeScript number cap field so a fractional or huge
///  input compares and prints as the TypeScript does;
///  the sibling `u32` would refuse fractional input before the same sentence.
/// Why:
///  rule RXI caps every per-command unit at this weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maximumUnitIoWeight = 10;
/// ```
const MAXIMUM_UNIT_IO_WEIGHT: f64 = 10.0;

/// The caps one check's scope carries.
///
/// What:
///  `ScopeCaps` owns the two systemd value texts and the two numeric bounds;
///  the numeric fields are `f64` because captured TypeScript rejects a fractional
///  task or weight bound with its printed value,
///  where `u32` could not hold it.
///  Its sibling `String` for every field would turn whole bounds into text before validation.
/// Why:
///  validation,
///  argument construction and recorded fixtures all name these four fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeCaps = {
///   readonly unitCpuQuota: string;
///   readonly unitMemoryMax: string;
///   readonly unitTasksMax: number;
///   readonly unitIoWeight: number;
/// };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ScopeCaps {
    /// `CPUQuota` of the scope as systemd reads it.
    pub unit_cpu_quota: String,
    /// `MemoryMax` of the scope as systemd reads it.
    pub unit_memory_max: String,
    /// `TasksMax` of the scope in tasks.
    pub unit_tasks_max: f64,
    /// `IOWeight` of the scope from one to ten.
    pub unit_io_weight: f64,
}

/// The caps the checks unit carries by default.
///
/// What:
///  returns the four values measured and recorded for the checks unit:
///  CPU quota `200%`,
///  memory `1G`,
///  tasks `256` and disk weight `1`.
/// Why:
///  the launcher passes these to `startChecksBesideGate` when the caller names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultChecksUnitCaps: ScopeCaps = {
///   unitCpuQuota: '200%', unitMemoryMax: '1G', unitTasksMax: 256, unitIoWeight: 1,
/// };
/// ```
pub fn default_checks_unit_caps() -> ScopeCaps {
    return ScopeCaps {
        unit_cpu_quota: String::from("200%"),
        unit_memory_max: String::from("1G"),
        unit_tasks_max: 256.0,
        unit_io_weight: 1.0,
    };
}

/// Format one TypeScript number as its decimal text.
///
/// What:
///  Rust's `Display` for `f64` prints whole values without a `.0` and finite
///  fractions in shortest decimal form,
///  matching `String(number)` for these bounds.
/// Why:
///  refusal sentences and unit properties quote the number the caller gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
fn number_text(value: f64) -> String {
    return value.to_string();
}

/// Why one text cap is unusable,
/// or nothing when systemd can read it.
///
/// What:
///  returns one sentence when the text is empty or holds a character outside
///  letters,
///  digits,
///  `.` and `%`.
/// Why:
///  a bad cap fails a unit start long after it could have been named at the option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textCapProblem({ value, name }): readonly string[] {
///   if (value === '') return [`${name} is empty, and systemd reads a cap from a value such as 20G or 1000%.`];
///   for (const ch of value) if (!systemdValueCharacters.includes(ch)) return [`${name} "${value}" holds a character ...`];
///   return [];
/// }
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

/// Why one whole-number cap is unusable,
/// or nothing when it can be used.
///
/// What:
///  refuses a non-finite,
///  fractional or below-one value with its printed value.
/// Why:
///  `TasksMax` and `IOWeight` count whole units systemd cannot read otherwise.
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
    let is_whole: bool = value.is_finite() && value.fract() == 0.0 && value >= 1.0;
    if is_whole {
        return Vec::new();
    }
    return vec![format!(
        "{name} {} is not a whole number from one.",
        number_text(value)
    )];
}

/// Every reason one scope's caps cannot be used,
/// in the order the options are listed.
///
/// What:
///  checks CPU quota,
///  memory,
///  tasks and disk weight,
///  with the weight's upper-bound sentence in place of its whole-number check when above ten.
/// Why:
///  the launcher refuses every unusable cap before writing or starting anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeCapsProblems({ caps }): readonly string[] { ... }
/// ```
pub fn scope_caps_problems(caps: &ScopeCaps) -> Vec<String> {
    // Every refusal sentence in option order.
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
    if caps.unit_io_weight > MAXIMUM_UNIT_IO_WEIGHT {
        problems.push(format!(
            "--unit-io-weight {} is above {}, the highest disk weight a per-command control group may carry (rule RXI).",
            number_text(caps.unit_io_weight),
            number_text(MAXIMUM_UNIT_IO_WEIGHT)
        ));
    } else {
        problems.extend(whole_cap_problem(caps.unit_io_weight, "--unit-io-weight"));
    }
    return problems;
}

/// Refuse caps systemd could not read,
/// naming every unusable one.
///
/// What:
///  returns the caps unchanged when every check passes and one refusal joined
///  by newlines otherwise.
/// Why:
///  `startChecksBesideGate` validates caps before writing the start record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkedScopeCaps({ caps }): ScopeCaps {
///   const problems = scopeCapsProblems({ caps });
///   if (problems.length > 0) throw new NativeGateError(`the check scope's caps cannot be used: ${problems.join('\n')}`);
///   return caps;
/// }
/// ```
pub fn checked_scope_caps(caps: ScopeCaps) -> Result<ScopeCaps, NativeGateError> {
    let problems: Vec<String> = scope_caps_problems(&caps);
    if !problems.is_empty() {
        return Err(NativeGateError::new(format!(
            "the check scope's caps cannot be used: {}",
            problems.join("\n")
        )));
    }
    return Ok(caps);
}

/// Sidecar controls for the captured caps cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-gate-caps.unit.test.ts and native-gate-checks-start cases.
/// ```
#[cfg(test)]
#[path = "gate_checks_caps_tests.rs"]
mod tests;
