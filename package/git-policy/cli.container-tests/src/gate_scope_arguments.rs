//! Gate command option names,
//! deadlines and caps read from a parsed command line.
//!
//! What:
//!  Holds the six cap option spellings,
//!  `deadline_milliseconds_option` and `gate_caps_from_options`.
//! Why:
//!  The launch and main tip commands share these option readings,
//!  and the captured fixtures freeze their defaults and refusal sentences.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateCapsFromOptions, deadlineMillisecondsOption } from './native-gate-arguments.ts';
//! ```

/// Import the parsed command-line record and option readers.
///
/// What:
///     `GateOptions` holds values and positionals,
///     `number_option` and `text_option` read one named option with a fallback.
/// Why:
///     the gate commands share the existing strict option parser and refusal wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { numberOption, textOption } from './native-gate-arguments.ts';
/// ```
use crate::gate_verdict_arguments::{
    GateOptions,
    number_option,
    text_option,
};
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     bad deadlines and caps are refusals a person can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the shared millisecond conversion constant.
///
/// What:
///     `MILLISECONDS_PER_SECOND` is 1000.
/// Why:
///     deadline options arrive in seconds and command bounds read milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { millisecondsPerSecond } from './native-release-host-control-requirements.ts';
/// ```
use crate::gate_verdict_constants::MILLISECONDS_PER_SECOND;
/// Import the gate caps record and validators.
///
/// What:
///     `GateCaps`,
///     `checked_gate_caps` and `default_gate_caps` build and validate the launch caps.
/// Why:
///     option overrides become one checked cap record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkedGateCaps, defaultGateCaps } from './native-gate-caps.ts';
/// ```
use crate::gate_scope_caps::{
    GateCaps,
    checked_gate_caps,
    default_gate_caps,
};

/// Option that names the unit's CPU quota.
///
/// What:
///     `CPU_QUOTA_OPTION` is `--unit-cpu-quota`.
/// Why:
///     launch and main tip accept this cap override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const cpuQuotaOption = '--unit-cpu-quota';
/// ```
pub const CPU_QUOTA_OPTION: &str = "--unit-cpu-quota";

/// Option that names the unit's memory cap.
///
/// What:
///     `MEMORY_MAX_OPTION` is `--unit-memory-max`.
/// Why:
///     launch and main tip accept this cap override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const memoryMaxOption = '--unit-memory-max';
/// ```
pub const MEMORY_MAX_OPTION: &str = "--unit-memory-max";

/// Option that names the unit's task limit.
///
/// What:
///     `TASKS_MAX_OPTION` is `--unit-tasks-max`.
/// Why:
///     launch and main tip accept this cap override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const tasksMaxOption = '--unit-tasks-max';
/// ```
pub const TASKS_MAX_OPTION: &str = "--unit-tasks-max";

/// Option that names the unit's disk weight.
///
/// What:
///     `IO_WEIGHT_OPTION` is `--unit-io-weight`.
/// Why:
///     launch and main tip accept this cap override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ioWeightOption = '--unit-io-weight';
/// ```
pub const IO_WEIGHT_OPTION: &str = "--unit-io-weight";

/// Option that names the container's process limit.
///
/// What:
///     `CONTAINER_PIDS_LIMIT_OPTION` is `--container-pids-limit`.
/// Why:
///     launch and main tip accept this cap override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerPidsLimitOption = '--container-pids-limit';
/// ```
pub const CONTAINER_PIDS_LIMIT_OPTION: &str = "--container-pids-limit";

/// Option that names the container memory bound every container runs under.
///
/// What:
///     `CONTAINER_MEMORY_OPTION` is `--container-memory`.
/// Why:
///     a host that cannot spare the measured bounds can lower one shared memory cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerMemoryOption = '--container-memory';
/// ```
pub const CONTAINER_MEMORY_OPTION: &str = "--container-memory";

/// Every option that overrides a gate's caps,
/// in the order refusals list them.
///
/// What:
///     `GATE_CAPS_OPTION_NAMES` holds the six cap flags in captured order.
/// Why:
///     the option parser and cap reader share one ordered list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateCapsOptionNames = [cpuQuotaOption, memoryMaxOption, tasksMaxOption, ioWeightOption, containerPidsLimitOption, containerMemoryOption];
/// ```
pub const GATE_CAPS_OPTION_NAMES: [&str; 6] = [
    CPU_QUOTA_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    IO_WEIGHT_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CONTAINER_MEMORY_OPTION,
];

/// Longest delay the TypeScript runtime's timers honour.
///
/// What:
///     `LARGEST_TIMER_MILLISECONDS` is 2147483647.
/// Why:
///     a larger timeout is cut to one millisecond,
///     so the option must refuse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const largestTimerMilliseconds = 2_147_483_647;
/// ```
const LARGEST_TIMER_MILLISECONDS: u64 = 2_147_483_647;

/// Read a deadline option,
/// in seconds,
/// as the milliseconds a step is stopped after.
///
/// What:
///     reads the whole-number seconds option,
///     refuses zero and any value past the runtime's largest timer,
///     and returns seconds multiplied by one thousand.
/// Why:
///     zero would leave a command with no deadline and an oversized value would kill it at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function deadlineMillisecondsOption({ options, name, fallbackSeconds }): number
/// ```
pub fn deadline_milliseconds_option(
    options: &GateOptions,
    name: &str,
    fallback_seconds: u64,
) -> Result<u64, NativeGateError> {
    let seconds: u64 = number_option(options, name, fallback_seconds)?;
    if seconds == 0 {
        return Err(NativeGateError::new(format!(
            "{name} 0 leaves a command with no deadline at all, so a step that never answers would hold the run forever; the shortest deadline is 1 second."
        )));
    }
    let milliseconds: u128 = u128::from(seconds) * u128::from(MILLISECONDS_PER_SECOND);
    if milliseconds > u128::from(LARGEST_TIMER_MILLISECONDS) {
        let largest_seconds: u64 = LARGEST_TIMER_MILLISECONDS / MILLISECONDS_PER_SECOND;
        return Err(NativeGateError::new(format!(
            "{name} {seconds} is longer than {largest_seconds} seconds, the longest delay this runtime honours; a longer one is cut to a millisecond, which would stop the first step at once."
        )));
    }
    return Ok(seconds * MILLISECONDS_PER_SECOND);
}

/// Read the caps one gate is started with,
/// every one overridable.
///
/// What:
///     reads each cap option with its recorded default,
///     adds a container memory override when given,
///     and checks the whole record.
/// Why:
///     launch and main tip must refuse an unusable cap before a unit is queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateCapsFromOptions({ options }): GateCaps
/// ```
pub fn gate_caps_from_options(options: &GateOptions) -> Result<GateCaps, NativeGateError> {
    let defaults: GateCaps = default_gate_caps();
    let container_memory: Option<String> = options
        .values
        .get(CONTAINER_MEMORY_OPTION)
        .cloned();
    let caps = GateCaps {
        unit_cpu_quota: text_option(
            options,
            CPU_QUOTA_OPTION,
            defaults.unit_cpu_quota.as_str(),
        ),
        unit_memory_max: text_option(
            options,
            MEMORY_MAX_OPTION,
            defaults.unit_memory_max.as_str(),
        ),
        unit_tasks_max: number_option(
            options,
            TASKS_MAX_OPTION,
            defaults.unit_tasks_max as u64,
        )? as f64,
        unit_io_weight: number_option(
            options,
            IO_WEIGHT_OPTION,
            defaults.unit_io_weight as u64,
        )? as f64,
        container_pids_limit: number_option(
            options,
            CONTAINER_PIDS_LIMIT_OPTION,
            defaults.container_pids_limit as u64,
        )? as f64,
        container_memory,
    };
    return checked_gate_caps(caps);
}
