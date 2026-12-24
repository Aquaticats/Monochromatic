//! What:
//!  The gate commands' shared command-line parsing and caps reads.
//! Why:
//!  Options are long form and take one value,
//!  duplicates and unknown options are refused before a typo becomes a worktree,
//!  and whole-number and deadline options name their refusals.
//!  Captured from `package/git-policy/cli/bin/native-gate-arguments.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateOptions, repeatedFlags, gateCapsFromOptions, deadlineMillisecondsOption } from './native-gate-arguments.ts';
//! ```

/// Import `BTreeMap` for the ordered values map.
use std::collections::BTreeMap;

/// Import the caps record and its validation entry point.
use crate::gate_arguments_caps::{
    DEFAULT_CONTAINER_PIDS_LIMIT,
    DEFAULT_UNIT_CPU_QUOTA,
    DEFAULT_UNIT_IO_WEIGHT,
    DEFAULT_UNIT_MEMORY_MAX,
    DEFAULT_UNIT_TASKS_MAX,
    GateCaps,
    UnitCaps,
    checked_gate_caps,
    checked_unit_caps,
};
/// Import the gate refusal type.
use crate::gate_arguments_error::NativeGateError;
/// Reuse the verdict command's option record and whole-number readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions, repeatedFlags, wholeNumber, textOption, numberOption } from './native-gate-arguments.ts';
/// ```
pub use crate::gate_verdict_arguments::{
    GateOptions,
    is_whole_number_text,
    number_option,
    repeated_flags,
    text_option,
    whole_number,
};

/// Option naming the unit's CPU quota.
pub const CPU_QUOTA_OPTION: &str = "--unit-cpu-quota";
/// Option naming the unit's memory cap.
pub const MEMORY_MAX_OPTION: &str = "--unit-memory-max";
/// Option naming the unit's task limit.
pub const TASKS_MAX_OPTION: &str = "--unit-tasks-max";
/// Option naming the unit's disk weight.
pub const IO_WEIGHT_OPTION: &str = "--unit-io-weight";
/// Option naming the container's process limit.
pub const CONTAINER_PIDS_LIMIT_OPTION: &str = "--container-pids-limit";
/// Option naming the memory bound every gate container runs under.
pub const CONTAINER_MEMORY_OPTION: &str = "--container-memory";
/// Milliseconds in one second.
pub const MILLISECONDS_PER_SECOND: u64 = 1_000;
/// Largest delay this runtime's timers honour,
/// in milliseconds.
pub const LARGEST_TIMER_MILLISECONDS: u64 = 2_147_483_647;
/// Every option that overrides a gate's caps,
/// in refusal order.
pub const GATE_CAPS_OPTION_NAMES: [&str; 6] = [
    CPU_QUOTA_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    IO_WEIGHT_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CONTAINER_MEMORY_OPTION,
];

/// The detail `parseArgs` reports for an option it does not know.
fn unknown_option_detail(token: &str) -> String {
    return format!(
        "Unknown option '{token}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- \"{token}\""
    );
}

/// The detail `parseArgs` reports for an option whose value is missing.
fn missing_option_value_detail(
    flag: &str,
    ambiguous: bool,
) -> String {
    if ambiguous {
        return format!(
            "Option '{flag}' argument is ambiguous.\nDid you forget to specify the option argument for '{flag}'?\nTo specify an option argument starting with a dash use '{flag}=-XYZ'."
        );
    }
    return format!("Option '{flag} <value>' argument missing");
}

/// Add the command's accepted options to one parse detail.
fn command_options_refusal(
    detail: &str,
    known_options: &[&str],
    flag_options: &[&str],
) -> NativeGateError {
    let mut every: Vec<&str> = Vec::new();
    every.extend_from_slice(known_options);
    every.extend_from_slice(flag_options);
    let every_text: String = if every.is_empty() {
        String::from("no options")
    } else {
        every.join(", ")
    };
    return NativeGateError::new(format!(
        "{detail} This command takes {every_text}, and everything after -- is a positional argument."
    ));
}

/// The flag-shaped prefix before any attached `=` value.
fn option_name_of(argument: &str) -> &str {
    match argument.split_once('=') {
        Some((name, _value)) => {
            return name;
        }
        None => {
            return argument;
        }
    }
}

/// Split a command line into named values and positionals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateOptions({ argv, knownOptions, flagOptions = [] }): GateOptions
/// ```
pub fn gate_options(
    argv: &[String],
    known_options: &[&str],
    flag_options: &[&str],
) -> Result<GateOptions, NativeGateError> {
    let repeated: Vec<String> = repeated_flags(argv, known_options);
    if !repeated.is_empty() {
        return Err(NativeGateError::new(format!(
            "{} is given twice, so which of the two values names the gate is unknown.",
            repeated.join(", ")
        )));
    }
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    let mut positionals: Vec<String> = Vec::new();
    let mut after_separator: bool = false;
    let mut index: usize = 0;
    while index < argv.len() {
        let argument: &String = match argv.get(index) {
            Some(found) => found,
            None => {
                break;
            }
        };
        if after_separator {
            positionals.push(argument.clone());
            index += 1;
            continue;
        }
        if argument == "--" {
            after_separator = true;
            index += 1;
            continue;
        }
        if argument.starts_with("--") {
            let flag: &str = option_name_of(argument.as_str());
            let attached: Option<&str> = match argument.split_once('=') {
                Some((_name, value)) => Some(value),
                None => None,
            };
            if flag == "--" {
                let detail: String = unknown_option_detail(argument.as_str());
                return Err(command_options_refusal(
                    detail.as_str(),
                    known_options,
                    flag_options,
                ));
            }
            let is_flag: bool = flag_options.contains(&flag);
            let is_known: bool = known_options.contains(&flag);
            if !is_flag && !is_known {
                let detail: String = unknown_option_detail(flag);
                return Err(command_options_refusal(
                    detail.as_str(),
                    known_options,
                    flag_options,
                ));
            }
            if is_flag {
                if attached.is_some() {
                    let detail: String = format!("Option '{flag}' does not take an argument");
                    return Err(command_options_refusal(
                        detail.as_str(),
                        known_options,
                        flag_options,
                    ));
                }
                values.insert(flag.to_string(), String::from("true"));
                index += 1;
                continue;
            }
            let option_value: String = match attached {
                Some(value) => value.to_string(),
                None => {
                    let next_index: usize = index + 1;
                    let next: &String = match argv.get(next_index) {
                        Some(found) => found,
                        None => {
                            let detail: String = missing_option_value_detail(flag, false);
                            return Err(command_options_refusal(
                                detail.as_str(),
                                known_options,
                                flag_options,
                            ));
                        }
                    };
                    if next.starts_with('-') && next != "-" {
                        let detail: String = missing_option_value_detail(flag, true);
                        return Err(command_options_refusal(
                            detail.as_str(),
                            known_options,
                            flag_options,
                        ));
                    }
                    index += 1;
                    next.clone()
                }
            };
            values.insert(flag.to_string(), option_value);
            index += 1;
            continue;
        }
        if argument.starts_with('-') && argument != "-" {
            let mut characters = argument.chars();
            characters.next();
            let first: String = match characters.next() {
                Some(character) => format!("-{character}"),
                None => argument.clone(),
            };
            let detail: String = unknown_option_detail(first.as_str());
            return Err(command_options_refusal(
                detail.as_str(),
                known_options,
                flag_options,
            ));
        }
        positionals.push(argument.clone());
        index += 1;
    }
    return Ok(GateOptions {
        values,
        positionals,
    });
}

/// Read a deadline in seconds as the milliseconds a step is stopped after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deadlineMillisecondsOption({ options, name, fallbackSeconds }): number
/// ```
pub fn deadline_milliseconds_from_seconds(
    seconds: u64,
    name: &str,
) -> Result<u64, NativeGateError> {
    if seconds == 0 {
        return Err(NativeGateError::new(format!(
            "{name} 0 leaves a command with no deadline at all, so a step that never answers would hold the run forever; the shortest deadline is 1 second."
        )));
    }
    let largest_seconds: u64 = LARGEST_TIMER_MILLISECONDS / MILLISECONDS_PER_SECOND;
    if seconds > largest_seconds {
        return Err(NativeGateError::new(format!(
            "{name} {seconds} is longer than {largest_seconds} seconds, the longest delay this runtime honours; a longer one is cut to a millisecond, which would stop the first step at once."
        )));
    }
    return Ok(seconds * MILLISECONDS_PER_SECOND);
}

/// Read a deadline option in seconds as the milliseconds a step is stopped after.
pub fn deadline_milliseconds_option(
    options: &GateOptions,
    name: &str,
    fallback_seconds: u64,
) -> Result<u64, NativeGateError> {
    let seconds: u64 = number_option(options, name, fallback_seconds)?;
    return deadline_milliseconds_from_seconds(seconds, name);
}

/// Read the caps one gate is started with from parsed options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateCapsFromOptions({ options }): GateCaps
/// ```
pub fn gate_caps_from_options(options: &GateOptions) -> Result<GateCaps, NativeGateError> {
    let container_memory: Option<String> = options
        .values
        .get(CONTAINER_MEMORY_OPTION)
        .map(|value| return value.clone());
    let caps: GateCaps = GateCaps {
        unit_cpu_quota: text_option(options, CPU_QUOTA_OPTION, DEFAULT_UNIT_CPU_QUOTA),
        unit_memory_max: text_option(options, MEMORY_MAX_OPTION, DEFAULT_UNIT_MEMORY_MAX),
        unit_tasks_max: number_option(options, TASKS_MAX_OPTION, DEFAULT_UNIT_TASKS_MAX)? as f64,
        unit_io_weight: number_option(options, IO_WEIGHT_OPTION, DEFAULT_UNIT_IO_WEIGHT)? as f64,
        container_pids_limit: number_option(
            options,
            CONTAINER_PIDS_LIMIT_OPTION,
            DEFAULT_CONTAINER_PIDS_LIMIT,
        )? as f64,
        container_memory,
    };
    return checked_gate_caps(caps);
}

/// Read the caps one gate is started with from explicit option values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateCapsFromOptions({ options: { values, positionals: [] } });
/// ```
pub fn gate_caps_from_values(
    values: &BTreeMap<String, String>
) -> Result<GateCaps, NativeGateError> {
    let options: GateOptions = GateOptions {
        values: values.clone(),
        positionals: Vec::new(),
    };
    return gate_caps_from_options(&options);
}

/// Read unit caps from explicit option values over caller defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCapsFromOptions({ options }): ScopeCaps
/// ```
pub fn unit_caps_from_values(
    values: &BTreeMap<String, String>,
    defaults: &UnitCaps,
) -> Result<UnitCaps, NativeGateError> {
    let options: GateOptions = GateOptions {
        values: values.clone(),
        positionals: Vec::new(),
    };
    let caps: UnitCaps = UnitCaps {
        unit_cpu_quota: text_option(&options, CPU_QUOTA_OPTION, defaults.unit_cpu_quota.as_str()),
        unit_memory_max: text_option(
            &options,
            MEMORY_MAX_OPTION,
            defaults.unit_memory_max.as_str(),
        ),
        unit_tasks_max: match options.values.get(TASKS_MAX_OPTION) {
            Some(value) => whole_number(value.as_str(), TASKS_MAX_OPTION)? as f64,
            None => defaults.unit_tasks_max,
        },
        unit_io_weight: match options.values.get(IO_WEIGHT_OPTION) {
            Some(value) => whole_number(value.as_str(), IO_WEIGHT_OPTION)? as f64,
            None => defaults.unit_io_weight,
        },
    };
    return checked_unit_caps(caps);
}

/// Sidecar unit controls for the gate command-line reader.
#[cfg(test)]
#[path = "gate_arguments_tests.rs"]
mod tests;
