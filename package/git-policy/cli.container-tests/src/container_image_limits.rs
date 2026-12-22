//! What:
//!  Memory,
//!  CPU and process limits of verification containers,
//!  with their validation and arithmetic.
//! Why:
//!  Tasks override defaults with `--memory`,
//!  `--cpus` and `--pids-limit`;
//!  every value is checked linearly so a malformed option fails before any container starts.
//!  The option parser and Podman argument builders live in sibling files,
//!  and the captured behavior is in `fixtures/container-image/limits/`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as limits from './container-limits.ts';
//! ```

/// Import formatting for the error type.
use std::fmt;

/// Memory every container may use unless a task overrides it.
pub const DEFAULT_MEMORY: &str = "2g";
/// CPUs every container may use unless a task overrides it.
pub const DEFAULT_CPUS: f64 = 2.0;
/// Processes every capped container may run unless a task overrides it.
pub const DEFAULT_PIDS_LIMIT: u64 = 512;
/// Length of one CFS scheduling period in microseconds.
pub const CPU_PERIOD_MICROSECONDS: u64 =
    crate::container_image_disk_weight::CFS_PERIOD_MICROSECONDS;
/// Lowest weight Podman accepts for a container's disk I/O.
pub const LOWEST_DISK_WEIGHT: u64 = crate::container_image_disk_weight::LOWEST_DISK_WEIGHT;
/// Smallest CPU count a task may request.
const MINIMUM_CPUS: f64 = 0.01;
/// Most decimals a CPU count may carry.
const MAXIMUM_CPU_DECIMALS: usize = 2;
/// Memory unit letters Podman accepts after a digit run.
const MEMORY_UNITS: &str = "bkmg";

/// One limit option this module reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerLimitFlag = '--memory' | '--cpus' | '--pids-limit';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerLimitFlag {
    /// The `--memory` option.
    Memory,
    /// The `--cpus` option.
    Cpus,
    /// The `--pids-limit` option.
    PidsLimit,
}

/// Helpers on the limit-option names.
impl ContainerLimitFlag {
    /// The command-line spelling of this option.
    pub fn as_str(self) -> &'static str {
        match self {
            ContainerLimitFlag::Memory => return "--memory",
            ContainerLimitFlag::Cpus => return "--cpus",
            ContainerLimitFlag::PidsLimit => return "--pids-limit",
        }
    }

    /// Read one command-line argument as one of the limit options.
    pub fn from_argument(argument: &str) -> Option<ContainerLimitFlag> {
        if argument == "--memory" {
            return Some(ContainerLimitFlag::Memory);
        }
        if argument == "--cpus" {
            return Some(ContainerLimitFlag::Cpus);
        }
        if argument == "--pids-limit" {
            return Some(ContainerLimitFlag::PidsLimit);
        }
        return None;
    }
}

/// Limits of one container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerLimits = { memory: string; cpus: number; pidsLimit: number };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ContainerLimits {
    /// Podman memory size,
    /// such as `2g` or `512m`.
    pub memory: String,
    /// CPUs the container may use;
    /// fractions allowed.
    pub cpus: f64,
    /// Processes the container may run where it has a process cap.
    pub pids_limit: u64,
}

/// A rejected option or malformed memory size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CargoMutantsToolingError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CargoMutantsToolingError {
    /// A memory size text has the wrong shape.
    NotMemorySize {
        /// The rejected text.
        size: String,
    },
    /// The `--memory` option's value was rejected.
    MemoryOption {
        /// The quoted value,
        /// or `no value`.
        got: String,
    },
    /// The `--cpus` option's value was rejected.
    CpusOption {
        /// The quoted value,
        /// or `no value`.
        got: String,
    },
    /// The `--pids-limit` option's value was rejected.
    PidsLimitOption {
        /// The quoted value,
        /// or `no value`.
        got: String,
    },
    /// The task's container has no process cap.
    PidsLimitNotAccepted,
}

/// Helpers on the tooling error.
impl CargoMutantsToolingError {
    /// The TypeScript error class name this enum stands for.
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }
}

/// Render the tooling error as the exact fixture sentence.
impl fmt::Display for CargoMutantsToolingError {
    /// Render the exact diagnostic sentence recorded by the fixtures.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            CargoMutantsToolingError::NotMemorySize {
                size,
            } => {
                return write!(
                    formatter,
                    "{size} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
                );
            }
            CargoMutantsToolingError::MemoryOption {
                got,
            } => {
                return write!(
                    formatter,
                    "--memory must be a whole number of bytes with an optional unit b, k, m or g (for example 512m or 2g), got {got}."
                );
            }
            CargoMutantsToolingError::CpusOption {
                got,
            } => {
                return write!(
                    formatter,
                    "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got {got}."
                );
            }
            CargoMutantsToolingError::PidsLimitOption {
                got,
            } => {
                return write!(
                    formatter,
                    "--pids-limit must be a whole number of processes from 1 (for example 128), got {got}."
                );
            }
            CargoMutantsToolingError::PidsLimitNotAccepted => {
                return formatter.write_str(
                    "--pids-limit is not accepted by this task: its container has no process cap.",
                );
            }
        }
    }
}

/// The standard error trait for the tooling error.
impl std::error::Error for CargoMutantsToolingError {}

/// Limits every task starts from.
pub fn default_container_limits() -> ContainerLimits {
    return ContainerLimits {
        memory: DEFAULT_MEMORY.to_string(),
        cpus: DEFAULT_CPUS,
        pids_limit: DEFAULT_PIDS_LIMIT,
    };
}

/// Whether a text is a non-empty run of decimal digits without a leading zero.
pub(crate) fn is_positive_whole_number(text: &str) -> bool {
    if text.is_empty() || text.starts_with('0') {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// Whether a character is one of the memory unit letters.
fn is_memory_unit(character: char) -> bool {
    for unit in MEMORY_UNITS.chars() {
        if unit == character {
            return true;
        }
    }
    return false;
}

/// Whether a text is a positive whole number with an optional `b`,
/// `k`,
/// `m` or `g`.
pub(crate) fn is_memory_size(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let last: char = match text.chars().last() {
        Some(character) => character,
        None => return false,
    };
    if is_memory_unit(last) {
        return is_positive_whole_number(&text[..text.len() - 1]);
    }
    return is_positive_whole_number(text);
}

/// Bytes in one of each memory unit,
/// as Podman reads them.
fn bytes_per_unit(unit: char) -> u64 {
    match unit {
        'b' => return 1,
        'k' => return 1_024,
        'm' => return 1_048_576,
        'g' => return 1_073_741_824,
        _ => return 1,
    }
}

/// Read a Podman memory size as a number of bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryBytes(size: string): number
/// ```
pub fn memory_bytes(size: &str) -> Result<u64, CargoMutantsToolingError> {
    if !is_memory_size(size) {
        return Err(CargoMutantsToolingError::NotMemorySize {
            size: size.to_string(),
        });
    }
    let last: char = match size.chars().last() {
        Some(character) => character,
        None => {
            return Err(CargoMutantsToolingError::NotMemorySize {
                size: size.to_string(),
            });
        }
    };
    if is_memory_unit(last) {
        let digits: &str = &size[..size.len() - 1];
        let number: u64 = match digits.parse::<u64>() {
            Ok(value) => value,
            Err(_) => {
                return Err(CargoMutantsToolingError::NotMemorySize {
                    size: size.to_string(),
                });
            }
        };
        let multiplier: u64 = bytes_per_unit(last);
        let bytes: Option<u64> = number.checked_mul(multiplier);
        return match bytes {
            Some(value) => Ok(value),
            None => Err(CargoMutantsToolingError::NotMemorySize {
                size: size.to_string(),
            }),
        };
    }
    return match size.parse::<u64>() {
        Ok(value) => Ok(value),
        Err(_) => Err(CargoMutantsToolingError::NotMemorySize {
            size: size.to_string(),
        }),
    };
}

/// Whether a text is a CPU count of at least 0.01 with at most two decimals.
pub(crate) fn is_cpu_count(text: &str) -> bool {
    let mut parts = text.split('.');
    let whole: &str = parts.next().unwrap_or_default();
    let fraction: Option<&str> = parts.next();
    if parts.next().is_some() {
        return false;
    }
    if let Some(fraction_text) = fraction
        && (fraction_text.is_empty() || fraction_text.len() > MAXIMUM_CPU_DECIMALS)
    {
        return false;
    }
    let mut combined: String = String::from(whole);
    if let Some(fraction_text) = fraction {
        combined.push_str(fraction_text);
    }
    for character in combined.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    if whole.is_empty() || (whole.len() > 1 && whole.starts_with('0')) {
        return false;
    }
    let parsed: f64 = match text.parse::<f64>() {
        Ok(value) => value,
        Err(_) => return false,
    };
    return parsed >= MINIMUM_CPUS;
}

/// CFS quota that limits a container to a number of CPUs per period.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cpuQuotaMicroseconds(cpus: number): number { return Math.round(cpus * 100000); }
/// ```
pub fn cpu_quota_microseconds(cpus: f64) -> u64 {
    let raw_quota: f64 = cpus * (CPU_PERIOD_MICROSECONDS as f64);
    return raw_quota.round() as u64;
}

/// Parallel jobs a build inside the container may start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parallelJobs(limits: ContainerLimits): number { return Math.max(1, Math.floor(limits.cpus)); }
/// ```
pub fn parallel_jobs(limits: &ContainerLimits) -> u64 {
    let whole_cpus: f64 = limits.cpus.floor();
    if whole_cpus < 1.0 {
        return 1;
    }
    return whole_cpus as u64;
}

/// Sidecar tests for the captured limit fixtures.
#[cfg(test)]
#[path = "container_image_limits_tests.rs"]
mod tests;
