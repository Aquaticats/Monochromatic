//! What:
//!  Container memory,
//!  CPU and process limits with validation,
//!  arithmetic and Podman argument builders.
//! Why:
//!  Tasks override defaults and every malformed value must fail before a container starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { defaultContainerLimits, memoryBytes, runLimitArguments, buildLimitArguments } from './container-limits.ts';
//! ```

/// Import the shared default and period constants.
use crate::container_options_constants::{
    CPU_PERIOD_MICROSECONDS,
    DEFAULT_CPUS,
    DEFAULT_MEMORY,
    DEFAULT_PIDS_LIMIT,
};
/// Import the disk-weight argument builder for started containers.
use crate::container_options_disk_weight::disk_weight_arguments;
/// Import the injected disk-weight options record.
use crate::container_options_disk_weight_types::DiskWeightOptions;
/// Import the typed tooling failure for malformed memory sizes.
use crate::container_options_errors::CargoMutantsToolingError;
/// Import serde derives so typed limits read and write the fixture JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerLimits = { memory: string; cpus: number; pidsLimit: number };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  Largest decimals a CPU count may carry.
/// Why:
///  Two decimals keep the derived CFS quota a whole microsecond.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maximumCpuDecimals = 2;
/// ```
const MAXIMUM_CPU_DECIMALS: usize = 2;

/// What:
///  Smallest CPU count a task may request.
/// Why:
///  The kernel refuses a CFS quota under one thousand microseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const minimumCpus = 0.01;
/// ```
const MINIMUM_CPUS: f64 = 0.01;

/// What:
///  Memory unit letters Podman accepts after the digits.
/// Why:
///  A memory value is digits with one optional unit from this set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memoryUnits = 'bkmg';
/// ```
const MEMORY_UNITS: &str = "bkmg";

/// What:
///  Limits of one container.
/// Why:
///  The builder,
///  parser and campaign definition pass these bounds as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerLimits = { readonly memory: string; readonly cpus: number; readonly pidsLimit: number };
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerLimits {
    /// What:
    ///  `memory: String` is the Podman memory text,
    ///  such as `2g` or `512m`.
    ///  Its sibling `&str` would borrow a short-lived argument slice.
    /// Why:
    ///  The parser keeps the text after the command line is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly memory: string;
    /// ```
    pub memory: String,
    /// What:
    ///  `cpus: f64` is the CPU count with up to two decimals.
    ///  Its siblings `f32` and `u32` lose decimals or whole counts above integer bounds.
    /// Why:
    ///  Fractional CPU counts become a CFS quota.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly cpus: number;
    /// ```
    pub cpus: f64,
    /// What:
    ///  `pids_limit: u64` is the positive whole process count.
    ///  Its siblings `u32` and `usize` are narrower or index-sized.
    /// Why:
    ///  A process limit is never negative or fractional.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly pidsLimit: number;
    /// ```
    pub pids_limit: u64,
}

/// What:
///  One limit option this module reads.
/// Why:
///  Callers branch on the option name and report the flags they read in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerLimitFlag = '--memory' | '--cpus' | '--pids-limit';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContainerLimitFlag {
    /// What:
    ///  The memory size option.
    /// Why:
    ///  It sets the container memory bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// '--memory'
    /// ```
    #[serde(rename = "--memory")]
    Memory,
    /// What:
    ///  The CPU count option.
    /// Why:
    ///  It sets the container CPU bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// '--cpus'
    /// ```
    #[serde(rename = "--cpus")]
    Cpus,
    /// What:
    ///  The process count option.
    /// Why:
    ///  It sets the process cap where the container has one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// '--pids-limit'
    /// ```
    #[serde(rename = "--pids-limit")]
    PidsLimit,
}

/// What:
///  Helpers that map a limit option to and from its command-line spelling.
/// Why:
///  The parser and its fixture records compare the exact flag text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limitFlags = ['--memory', '--cpus', '--pids-limit'] as const;
/// ```
impl ContainerLimitFlag {
    /// What:
    ///  Returns the command-line spelling of this option.
    /// Why:
    ///  Diagnostic messages and parsed records name the exact flag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flag;
    /// ```
    pub fn as_str(self) -> &'static str {
        match self {
            ContainerLimitFlag::Memory => return "--memory",
            ContainerLimitFlag::Cpus => return "--cpus",
            ContainerLimitFlag::PidsLimit => return "--pids-limit",
        }
    }

    /// What:
    ///  Reads one argument as a limit option when its spelling matches.
    /// Why:
    ///  The parser only consumes the three flags this module owns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// limitFlags.find((flag) => flag === argument);
    /// ```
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

/// What:
///  `default_container_limits` returns the limits tasks start from.
/// Why:
///  Every parser and builder starts from these two gibibytes,
///  two CPUs and five hundred twelve processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultContainerLimits = { memory: '2g', cpus: 2, pidsLimit: 512 };
/// ```
pub fn default_container_limits() -> ContainerLimits {
    return ContainerLimits {
        memory: DEFAULT_MEMORY.to_string(),
        cpus: DEFAULT_CPUS,
        pids_limit: DEFAULT_PIDS_LIMIT,
    };
}

/// What:
///  `is_positive_whole_number` accepts digits without a leading zero.
/// Why:
///  Process counts,
///  memory sizes and timeouts share this whole-number rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPositiveWholeNumber(text: string): boolean;
/// ```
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

/// What:
///  `is_memory_size` accepts digits with an optional b,
///  k,
///  m or g unit.
/// Why:
///  Podman refuses any other memory text before the container starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMemorySize(text: string): boolean;
/// ```
pub(crate) fn is_memory_size(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let last: char = match text.chars().last() {
        Some(character) => character,
        None => return false,
    };
    if MEMORY_UNITS.contains(last) {
        let digits: &str = &text[..text.len() - last.len_utf8()];
        return is_positive_whole_number(digits);
    }
    return is_positive_whole_number(text);
}

/// What:
///  `memory_bytes` converts a Podman memory size to bytes.
/// Why:
///  Sizes in different units compare by the bytes they name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryBytes(size: string): number;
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
    if MEMORY_UNITS.contains(last) {
        let digits: &str = &size[..size.len() - last.len_utf8()];
        let number: u64 = match digits.parse::<u64>() {
            Ok(value) => value,
            Err(_) => {
                return Err(CargoMutantsToolingError::NotMemorySize {
                    size: size.to_string(),
                });
            }
        };
        let multiplier: u64 = match last {
            'b' => 1,
            'k' => 1_024,
            'm' => 1_048_576,
            'g' => 1_073_741_824,
            _ => 1,
        };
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

/// What:
///  `is_cpu_count` accepts a CPU count of at least one hundredth with at most two decimals.
/// Why:
///  The kernel quota and the option message rely on that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCpuCount(text: string): boolean;
/// ```
pub(crate) fn is_cpu_count(text: &str) -> bool {
    let mut segments: Vec<&str> = Vec::<&str>::new();
    for part in text.split('.') {
        segments.push(part);
    }
    if segments.len() > 2 {
        return false;
    }
    let whole: &str = segments[0];
    let fraction: Option<&str> = if segments.len() == 2 {
        Some(segments[1])
    } else {
        None
    };
    if let Some(fraction_text) = fraction
        && (fraction_text.is_empty() || fraction_text.len() > MAXIMUM_CPU_DECIMALS)
    {
        return false;
    }
    for character in whole.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    if let Some(fraction_text) = fraction {
        for character in fraction_text.chars() {
            if !character.is_ascii_digit() {
                return false;
            }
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

/// What:
///  `cpu_quota_microseconds` rounds a CPU count times the CFS period.
/// Why:
///  Floating point turns one tenth times the period into a fraction above the whole value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cpuQuotaMicroseconds(cpus: number): number { return Math.round(cpus * 100_000); }
/// ```
pub fn cpu_quota_microseconds(cpus: f64) -> u64 {
    let raw_quota: f64 = cpus * (CPU_PERIOD_MICROSECONDS as f64);
    return raw_quota.round() as u64;
}

/// What:
///  `parallel_jobs` returns the whole CPUs of a build,
///  at least one.
/// Why:
///  The container build starts one job per whole CPU without dropping below one.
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

/// What:
///  `memory_arguments` builds the memory option alone.
/// Why:
///  An image build with a memory bound only uses this argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryArguments(limits: ContainerLimits): string[] { return [`--memory=${limits.memory}`]; }
/// ```
pub fn memory_arguments(limits: &ContainerLimits) -> Vec<String> {
    return vec![format!("--memory={}", limits.memory)];
}

/// What:
///  `build_limit_arguments` builds the memory and CFS bounds of podman build.
/// Why:
///  Podman build takes no CPU count option and no disk-weight option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildLimitArguments(limits: ContainerLimits): string[];
/// ```
pub fn build_limit_arguments(limits: &ContainerLimits) -> Vec<String> {
    let mut arguments: Vec<String> = memory_arguments(limits);
    arguments.push(format!("--cpu-period={CPU_PERIOD_MICROSECONDS}"));
    arguments.push(format!(
        "--cpu-quota={}",
        cpu_quota_microseconds(limits.cpus)
    ));
    return arguments;
}

/// What:
///  `run_limit_arguments` builds the resource bounds of one started container.
/// Why:
///  A started container gets memory,
///  CPUs,
///  an optional process limit and the disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLimitArguments({ limits, withPidsLimit }): string[];
/// ```
pub fn run_limit_arguments(
    limits: &ContainerLimits,
    with_pids_limit: bool,
    options: &mut DiskWeightOptions<'_>,
) -> Vec<String> {
    let mut arguments: Vec<String> = memory_arguments(limits);
    arguments.push(format!("--cpus={}", limits.cpus));
    if with_pids_limit {
        arguments.push(format!("--pids-limit={}", limits.pids_limit));
    }
    arguments.extend(disk_weight_arguments(options));
    return arguments;
}

/// What:
///  `container_limit_arguments` builds every bound of a capped started container.
/// Why:
///  The container-limit core helper always includes the process cap and disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerLimitArguments(limits): string[];
/// ```
pub fn container_limit_arguments(
    limits: &ContainerLimits,
    options: &mut DiskWeightOptions<'_>,
) -> Vec<String> {
    return run_limit_arguments(limits, true, options);
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_limits_tests.rs"]
mod tests;
