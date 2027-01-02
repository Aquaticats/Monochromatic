//! What:
//!  The caps one bounded check scope carries and the refusal of caps systemd cannot read.
//! Why:
//!  Every check started by the verification-checks command runs under these four bounds,
//!  and a cap systemd would reject must be refused before any scope starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { ScopeCaps, checkedScopeCaps, defaultCheckScopeCaps, scopeCapsProblems } from './native-capped-scope-command.ts';
//! ```

/// Import the highest disk weight a per-command control group may carry.
///
/// What:
///     `MAXIMUM_UNIT_IO_WEIGHT` is the JavaScript number `10.0`.
/// Why:
///     the disk weight refusal names the same maximum as every other capped unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maximumUnitIoWeight } from './native-gate-caps.ts';
/// ```
use crate::gate_scope_caps::MAXIMUM_UNIT_IO_WEIGHT;
/// Import the shared text-cap refusal helper.
///
/// What:
///     `text_cap_problem` returns one sentence for an empty or invalid character cap value.
/// Why:
///     the CPU quota and memory maximum use the same accepted characters as the gate caps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textCapProblem } from './native-gate-caps.ts';
/// ```
use crate::gate_scope_caps::text_cap_problem;
/// Import the shared whole-number cap refusal helper.
///
/// What:
///     `whole_cap_problem` returns one sentence when a value is not a whole number from one.
/// Why:
///     the task and disk-weight caps have the same refusal shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wholeCapProblem } from './native-gate-caps.ts';
/// ```
use crate::gate_scope_caps::whole_cap_problem;
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the one refusal sentence a check command prints.
/// Why:
///     unusable caps are reported through the same type as every other gate refusal.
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
///     cap refusals and unit properties print their numbers with JavaScript spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
use git_policy_rented_try::rented_options_javascript_text::javascript_number_to_string;

/// The caps of one check's scope:
/// what its control group may use.
///
/// What:
///     `ScopeCaps` owns the CPU quota text,
///     memory maximum text and two JavaScript numbers for tasks and disk weight;
///     its sibling the gate caps also holds container bounds this runner never uses.
/// Why:
///     a check starts no container,
///     so its own `TasksMax` and `IOWeight` are the whole bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeCaps = { unitCpuQuota: string; unitMemoryMax: string; unitTasksMax: number; unitIoWeight: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ScopeCaps {
    /// `CPUQuota` of the scope,
    /// as systemd reads it.
    pub unit_cpu_quota: String,
    /// `MemoryMax` of the scope,
    /// as systemd reads it.
    pub unit_memory_max: String,
    /// `TasksMax` of the scope,
    /// counted as threads and processes together.
    pub unit_tasks_max: f64,
    /// `IOWeight` of the scope,
    /// from one to ten.
    pub unit_io_weight: f64,
}

/// The caps every check scope carries when the caller names none.
///
/// What:
///     returns `800%`,
///     `5G`,
///     `1024` tasks and disk weight `1`,
///     the values the recorded TypeScript runs carried.
/// Why:
///     a check started without cap options keeps the measured bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultCheckScopeCaps: ScopeCaps = { unitCpuQuota: '800%', unitMemoryMax: '5G', unitTasksMax: 1024, unitIoWeight: 1 };
/// ```
pub fn default_check_scope_caps() -> ScopeCaps {
    return ScopeCaps {
        unit_cpu_quota: String::from("800%"),
        unit_memory_max: String::from("5G"),
        unit_tasks_max: 1_024.0,
        unit_io_weight: 1.0,
    };
}

/// Why one scope's caps cannot be used,
/// one line each,
/// empty when they can.
///
/// What:
///     checks the two text caps,
///     the task bound and the disk weight in the captured option order.
/// Why:
///     every unusable cap is named in one refusal before systemd sees a property it cannot read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scopeCapsProblems({ caps }): readonly string[]
/// ```
pub fn scope_caps_problems(caps: &ScopeCaps) -> Vec<String> {
    // What: `Vec::new` starts the ordered refusal lines.
    // Why:  a person fixes every unusable cap in one round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const problems: string[] = [];
    // ```
    let mut problems: Vec<String> = Vec::new();
    // What: `.extend(...)` appends the CPU quota refusal lines.
    // Why:  an empty or malformed quota must be named before the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // problems.push(...textCapProblem({ value: caps.unitCpuQuota, name: '--unit-cpu-quota' }));
    // ```
    problems.extend(text_cap_problem(
        caps.unit_cpu_quota.as_str(),
        "--unit-cpu-quota",
    ));
    // What: `.extend(...)` appends the memory maximum refusal lines.
    // Why:  systemd reads the same cap grammar for `MemoryMax`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // problems.push(...textCapProblem({ value: caps.unitMemoryMax, name: '--unit-memory-max' }));
    // ```
    problems.extend(text_cap_problem(
        caps.unit_memory_max.as_str(),
        "--unit-memory-max",
    ));
    // What: `.extend(...)` appends the task-limit refusal lines.
    // Why:  a whole number from one is required for `TasksMax`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // problems.push(...wholeCapProblem({ value: caps.unitTasksMax, name: '--unit-tasks-max' }));
    // ```
    problems.extend(whole_cap_problem(caps.unit_tasks_max, "--unit-tasks-max"));
    // What: `if` selects the above-ten refusal or the whole-number refusal for the disk weight.
    // Why:  a weight above ten names the rule's maximum instead of the whole-number sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (caps.unitIoWeight > maximumUnitIoWeight) problems.push(...);
    // else problems.push(...wholeCapProblem(...));
    // ```
    if caps.unit_io_weight > MAXIMUM_UNIT_IO_WEIGHT {
        // What: `.push(format!(...))` adds the above-maximum sentence.
        // Why:  ten is the highest disk weight a per-command control group may carry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // problems.push(`--unit-io-weight ${String(caps.unitIoWeight)} is above ${String(maximumUnitIoWeight)}, the highest disk weight a per-command control group may carry (rule RXI).`);
        // ```
        problems.push(format!(
            "--unit-io-weight {} is above {}, the highest disk weight a per-command control group may carry (rule RXI).",
            javascript_number_to_string(caps.unit_io_weight),
            javascript_number_to_string(MAXIMUM_UNIT_IO_WEIGHT)
        ));
    } else {
        // What: `.extend(...)` appends the whole-number refusal for a weight from zero to ten.
        // Why:  zero and fractional weights are not systemd weights either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // problems.push(...wholeCapProblem({ value: caps.unitIoWeight, name: '--unit-io-weight' }));
        // ```
        problems.extend(whole_cap_problem(caps.unit_io_weight, "--unit-io-weight"));
    }
    // What: `return problems` hands the ordered refusal lines back.
    // Why:  the caller joins them into one refusal or checks that none were given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return problems;
    // ```
    return problems;
}

/// Refuse caps systemd could not read,
/// before anything starts.
///
/// What:
///     returns the caps unchanged,
///     or one refusal whose first sentence is `the check scope's caps cannot be used:`.
/// Why:
///     no check may reach systemd with a cap value it cannot read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkedScopeCaps({ caps }): ScopeCaps
/// ```
pub fn checked_scope_caps(caps: ScopeCaps) -> Result<ScopeCaps, NativeGateError> {
    // What: `scope_caps_problems` collects every unusable cap.
    // Why:  one refusal names all of them before the scope starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const problems = scopeCapsProblems({ caps });
    // ```
    let problems: Vec<String> = scope_caps_problems(&caps);
    // What: `if !problems.is_empty()` builds the refusal from every line.
    // Why:  the check starts only when no cap was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (problems.length > 0) throw new NativeGateError(`the check scope's caps cannot be used: ${problems.join('\n')}`);
    // ```
    if !problems.is_empty() {
        // What: `Err(NativeGateError::new(...))` returns the refusal naming every cap.
        // Why:  the command boundary prints it as one sentence and exits one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`the check scope's caps cannot be used: ${problems.join('\n')}`);
        // ```
        return Err(NativeGateError::new(format!(
            "the check scope's caps cannot be used: {}",
            problems.join("\n")
        )));
    }
    // What: `Ok(caps)` returns the valid caps unchanged.
    // Why:  callers then use the record they passed without copying fields again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return caps;
    // ```
    return Ok(caps);
}
