//! What:
//!  Parsing of `--memory`,
//!  `--cpus` and `--pids-limit` from a task's arguments.
//! Why:
//!  The limits are stripped before the task's own parser sees the remaining arguments,
//!  and `--pids-limit` is refused where the container has no process cap.
//!  Every accepted and rejected argument shape is recorded in `fixtures/container-image/limits/parser-cases.json`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseContainerLimitOptions } from './container-limits.ts';
//! ```

/// Import the limit flag,
/// limits value and error type.
use crate::container_image_limits::{
    CargoMutantsToolingError,
    ContainerLimitFlag,
    ContainerLimits,
    default_container_limits,
    is_cpu_count,
    is_memory_size,
    is_positive_whole_number,
};

/// Read one option's value into the limits.
fn apply_limit(
    limits: &ContainerLimits,
    flag: ContainerLimitFlag,
    value: &str,
) -> Result<ContainerLimits, CargoMutantsToolingError> {
    let got: String = if value.is_empty() {
        String::from("no value")
    } else {
        value.to_string()
    };
    match flag {
        ContainerLimitFlag::Memory => {
            if !is_memory_size(value) {
                return Err(CargoMutantsToolingError::MemoryOption {
                    got,
                });
            }
            let mut next: ContainerLimits = limits.clone();
            next.memory = value.to_string();
            return Ok(next);
        }
        ContainerLimitFlag::Cpus => {
            if !is_cpu_count(value) {
                return Err(CargoMutantsToolingError::CpusOption {
                    got,
                });
            }
            let parsed: f64 = match value.parse::<f64>() {
                Ok(number) => number,
                Err(_) => {
                    return Err(CargoMutantsToolingError::CpusOption {
                        got,
                    });
                }
            };
            let mut next: ContainerLimits = limits.clone();
            next.cpus = parsed;
            return Ok(next);
        }
        ContainerLimitFlag::PidsLimit => {
            if !is_positive_whole_number(value) {
                return Err(CargoMutantsToolingError::PidsLimitOption {
                    got,
                });
            }
            let parsed: u64 = match value.parse::<u64>() {
                Ok(number) => number,
                Err(_) => {
                    return Err(CargoMutantsToolingError::PidsLimitOption {
                        got,
                    });
                }
            };
            let mut next: ContainerLimits = limits.clone();
            next.pids_limit = parsed;
            return Ok(next);
        }
    }
}

/// Inputs of the limit-option parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParseInput = { options: readonly string[]; acceptPidsLimit: boolean; valuelessFlags?: readonly string[] };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ParseContainerLimitOptionsInput<'options> {
    /// Command-line arguments after the script path.
    pub options: &'options [String],
    /// Whether the task's container has a process cap.
    pub accept_pids_limit: bool,
    /// Task arguments that take no value and stay alone.
    pub valueless_flags: &'options [String],
}

/// The parsed limits,
/// leftover arguments and limit options that were given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Parsed = { limits: ContainerLimits; rest: string[]; givenFlags: ContainerLimitFlag[] };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedContainerLimitOptions {
    /// Limits with defaults for options not given.
    pub limits: ContainerLimits,
    /// Non-limit arguments in input order.
    pub rest: Vec<String>,
    /// Limit options in command-line order,
    /// one entry per repeat.
    pub given_flags: Vec<ContainerLimitFlag>,
}

/// Split limit options from the other arguments of a task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseContainerLimitOptions(input: ParseInput): Parsed
/// ```
pub fn parse_container_limit_options(
    input: &ParseContainerLimitOptionsInput<'_>
) -> Result<ParsedContainerLimitOptions, CargoMutantsToolingError> {
    // Limit options in command-line order, each with its value.
    let mut given: Vec<(ContainerLimitFlag, String)> = Vec::new();
    // Arguments that are not limit options.
    let mut rest: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < input.options.len() {
        let flag_text: &str = match input.options.get(index) {
            Some(value) => value.as_str(),
            None => "",
        };
        let value_text: String = match input.options.get(index + 1) {
            Some(value) => value.clone(),
            None => String::new(),
        };
        let mut is_valueless: bool = false;
        for candidate in input.valueless_flags {
            if candidate == flag_text {
                is_valueless = true;
                break;
            }
        }
        let span: usize = if is_valueless { 1 } else { 2 };
        let has_value: bool = (index + 1) < input.options.len() && span == 2;
        let flag_kind: Option<ContainerLimitFlag> = ContainerLimitFlag::from_argument(flag_text);
        match flag_kind {
            None => {
                rest.push(flag_text.to_string());
                if has_value {
                    rest.push(value_text);
                }
            }
            Some(kind) => {
                if kind == ContainerLimitFlag::PidsLimit && !input.accept_pids_limit {
                    return Err(CargoMutantsToolingError::PidsLimitNotAccepted);
                }
                given.push((kind, value_text));
            }
        }
        index += span;
    }
    let mut limits: ContainerLimits = default_container_limits();
    for (flag, value) in &given {
        limits = apply_limit(&limits, *flag, value)?;
    }
    let mut given_flags: Vec<ContainerLimitFlag> = Vec::new();
    for (flag, _) in &given {
        given_flags.push(*flag);
    }
    return Ok(ParsedContainerLimitOptions {
        limits,
        rest,
        given_flags,
    });
}
