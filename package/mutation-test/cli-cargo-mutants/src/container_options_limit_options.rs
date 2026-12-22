//! What:
//!  Split `--memory`,
//!  `--cpus` and `--pids-limit` from a task's other arguments.
//! Why:
//!  Limits are removed before the task parser sees the remaining arguments,
//!  and a task without a process cap refuses the process option.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseContainerLimitOptions } from './container-limits.ts';
//! ```

/// Import the typed tooling failure for rejected options.
use crate::container_options_errors::CargoMutantsToolingError;
/// Import the limit flag and limits record the parser returns.
use crate::container_options_limits::{
    ContainerLimitFlag,
    ContainerLimits,
    default_container_limits,
    is_cpu_count,
    is_memory_size,
    is_positive_whole_number,
};
/// Import serde derives so parsed limits render the fixture JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(parseContainerLimitOptions(input));
/// ```
use serde::Serialize;

/// What:
///  `ParsedContainerLimitOptions` holds the parsed limits,
///  leftover arguments and given flags.
/// Why:
///  The task parser needs the remainder while callers report which limit flags appeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Parsed = { limits: ContainerLimits; rest: string[]; givenFlags: ContainerLimitFlag[] };
/// ```
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedContainerLimitOptions {
    /// What:
    ///  `limits: ContainerLimits` is the limits with defaults for options not given.
    /// Why:
    ///  The last repeat of each option wins over earlier ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// limits: ContainerLimits;
    /// ```
    pub limits: ContainerLimits,
    /// What:
    ///  `rest: Vec<String>` holds non-limit arguments in input order.
    ///  Its sibling `&[String]` would borrow the argument slice that callers keep mutating.
    /// Why:
    ///  The task parser reads the leftover arguments after the limits are removed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rest: string[];
    /// ```
    pub rest: Vec<String>,
    /// What:
    ///  `given_flags: Vec<ContainerLimitFlag>` lists every limit option in command-line order.
    ///  Its sibling `&[ContainerLimitFlag]` would borrow a temporary ordering list.
    /// Why:
    ///  A caller reports repeated options once per occurrence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// givenFlags: ContainerLimitFlag[];
    /// ```
    pub given_flags: Vec<ContainerLimitFlag>,
}

/// What:
///  `ParseContainerLimitOptionsInput` holds the options and grammar switches of the parser.
/// Why:
///  A caller passes the task arguments,
///  whether the container has a process cap and its valueless flags as one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParseInput = { options: readonly string[]; acceptPidsLimit: boolean; valuelessFlags?: readonly string[] };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ParseContainerLimitOptionsInput<'options> {
    /// What:
    ///  `options: &[String]` holds the command-line arguments after the script path.
    ///  Its sibling `Vec<String>` would take ownership from the caller.
    /// Why:
    ///  The parser only reads the arguments and copies what it keeps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly options: readonly string[];
    /// ```
    pub options: &'options [String],
    /// What:
    ///  `accept_pids_limit: bool` says whether the task's container has a process cap.
    /// Why:
    ///  A task without a cap rejects the process option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly acceptPidsLimit: boolean;
    /// ```
    pub accept_pids_limit: bool,
    /// What:
    ///  `valueless_flags: &[String]` names the task's own switches that take no value.
    ///  Its sibling `Vec<String>` would take ownership of a static grammar list.
    /// Why:
    ///  Keeping such a switch alone lets a following limit option still be found.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly valuelessFlags?: readonly string[];
    /// ```
    pub valueless_flags: &'options [String],
}

/// What:
///  `apply_limit` validates one option value and returns limits with it applied.
/// Why:
///  Every rejected value names the flag and the text the caller gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyLimit({ limits, flag, value }): ContainerLimits;
/// ```
pub(crate) fn apply_limit(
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

/// What:
///  `parse_container_limit_options` separates limit options from other task arguments.
/// Why:
///  The last repeat wins,
///  non-limit arguments stay together and given limit flags keep command-line order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseContainerLimitOptions({ options, acceptPidsLimit, valuelessFlags = [] }): Parsed;
/// ```
pub fn parse_container_limit_options(
    input: &ParseContainerLimitOptionsInput<'_>
) -> Result<ParsedContainerLimitOptions, CargoMutantsToolingError> {
    let mut given: Vec<(ContainerLimitFlag, String)> = Vec::<(ContainerLimitFlag, String)>::new();
    let mut rest: Vec<String> = Vec::<String>::new();
    let mut index: usize = 0;
    while index < input.options.len() {
        let flag_text: &str = match input.options.get(index) {
            Some(value) => value.as_str(),
            None => "",
        };
        let mut is_valueless: bool = false;
        for candidate in input.valueless_flags {
            if candidate.as_str() == flag_text {
                is_valueless = true;
                break;
            }
        }
        let span: usize = if is_valueless { 1 } else { 2 };
        let value_text: String = match input.options.get(index + 1) {
            Some(value) => value.clone(),
            None => String::new(),
        };
        let has_value: bool = (index + 1) < input.options.len() && span == 2;
        match ContainerLimitFlag::from_argument(flag_text) {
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
        limits = apply_limit(&limits, *flag, value.as_str())?;
    }
    let mut given_flags: Vec<ContainerLimitFlag> = Vec::<ContainerLimitFlag>::new();
    for (flag, _) in &given {
        given_flags.push(*flag);
    }
    return Ok(ParsedContainerLimitOptions {
        limits,
        rest,
        given_flags,
    });
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_limit_options_tests.rs"]
mod tests;
