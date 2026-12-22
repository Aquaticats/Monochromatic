//! What:
//!  Podman argument arrays built from typed container limits and injected disk-weight options.
//! Why:
//!  `podman build` accepts memory and a CFS quota while a started container accepts memory,
//!  CPUs,
//!  an optional process limit and the disk weight.
//!  Keeping these pure lets tests compare every argument array with the captured vectors.
//!  Captured from `package/mutation-test/cli-cargo-mutants/src/container-limits.ts` and
//!  `package/container-limit/core/src/index.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runLimitArguments, buildLimitArguments } from './container-limits.ts';
//! ```

/// Import the injected disk-weight options.
use crate::container_image_disk_weight::DiskWeightOptions;
/// Import the limit types and CFS period shared with every container runner.
use crate::container_image_limits::{
    CPU_PERIOD_MICROSECONDS,
    ContainerLimits,
    cpu_quota_microseconds,
};

/// Memory bound alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryArguments(limits: ContainerLimits): string[] { return [`--memory=${limits.memory}`]; }
/// ```
pub fn memory_arguments(limits: &ContainerLimits) -> Vec<String> {
    return vec![format!("--memory={}", limits.memory)];
}

/// Resource bounds of `podman build`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildLimitArguments(limits: ContainerLimits): string[] {
///   return [...memoryArguments(limits), '--cpu-period=100000', `--cpu-quota=${cpuQuotaMicroseconds(limits.cpus)}`];
/// }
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

/// Disk-weight bound of a started container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskWeightArguments(options: DiskWeightOptions): string[]
/// ```
pub fn disk_weight_arguments(options: &mut DiskWeightOptions<'_>) -> Vec<String> {
    return crate::container_image_disk_weight::disk_weight_arguments(options);
}

/// Resource bounds of a started container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLimitArguments({ limits, withPidsLimit }): string[] {
///   return [...memoryArguments(limits), `--cpus=${limits.cpus}`, ...(withPidsLimit ? [`--pids-limit=${limits.pidsLimit}`] : []), ...diskWeightArguments()];
/// }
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

/// Every bound of a started container,
/// including the process limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerLimitArguments({ memory, cpus, pidsLimit, ...options }): string[]
/// ```
pub fn container_limit_arguments(
    limits: &ContainerLimits,
    options: &mut DiskWeightOptions<'_>,
) -> Vec<String> {
    return run_limit_arguments(limits, true, options);
}
