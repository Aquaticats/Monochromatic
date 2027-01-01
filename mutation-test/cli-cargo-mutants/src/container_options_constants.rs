//! What:
//!  Defaults,
//!  option flags,
//!  protocol names and limits shared by the mutation container option helpers.
//! Why:
//!  The TypeScript modules read these values from constants and container-limit core,
//!  so one Rust list keeps option names and numeric bounds from drifting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { defaultMemory, defaultCpus, defaultPidsLimit, unitIoWeight, timeoutFlag, memoryFlag } from './constants.ts';
//! // import { LOWEST_DISK_WEIGHT, DISK_WEIGHT_SWITCH, DISK_WEIGHT_OFF } from '@monochromatic-dev/container-limit-core/ts';
//! ```

/// What:
///  Memory every container may use unless a task overrides it.
/// Why:
///  The default matches the repository container rule of two gibibytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultMemory = '2g';
/// ```
pub const DEFAULT_MEMORY: &str = "2g";

/// What:
///  CPUs every container may use unless a task overrides it.
/// Why:
///  The default matches the repository container rule of two CPUs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultCpus = 2;
/// ```
pub const DEFAULT_CPUS: f64 = 2.0;

/// What:
///  Processes every capped container may run unless a task overrides it.
/// Why:
///  Five hundred twelve leaves the wrapper suite fork room while stopping a runaway loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultPidsLimit = 512;
/// ```
pub const DEFAULT_PIDS_LIMIT: u64 = 512;

/// What:
///  Length of one CFS scheduling period in microseconds.
/// Why:
///  Podman build takes CPU bounds as a period and quota derived from this period.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const cpuPeriodMicroseconds = 100_000;
/// ```
pub const CPU_PERIOD_MICROSECONDS: u64 = 100_000;

/// What:
///  Lowest weight Podman accepts for a container's disk I/O.
/// Why:
///  Every started container gets this weight and a task cannot raise it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LOWEST_DISK_WEIGHT = 10;
/// ```
pub const LOWEST_DISK_WEIGHT: u64 = 10;

/// What:
///  Disk weight a capped systemd unit receives.
/// Why:
///  The owner rule caps unit IOWeight at ten and matches started containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const unitIoWeight = 10;
/// ```
pub const UNIT_IO_WEIGHT: u64 = 10;

/// What:
///  Highest systemd unit IOWeight this package may set.
/// Why:
///  The owner rule forbids any per-command cgroup above weight ten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const maximumUnitIoWeight = 10;
/// ```
pub const MAXIMUM_UNIT_IO_WEIGHT: u64 = 10;

/// What:
///  Program that runs the quoted shell body inside a transient unit.
/// Why:
///  The systemd-run argument builder passes the body to this shell with negative c.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const shellProgram = 'sh';
/// ```
pub const SHELL_PROGRAM: &str = "sh";

/// What:
///  Program that starts a transient user unit.
/// Why:
///  The fixture records the program name beside the argument builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const systemdRunProgram = 'systemd-run';
/// ```
pub const SYSTEMD_RUN_PROGRAM: &str = "systemd-run";

/// What:
///  Flag carrying the per-mutant test timeout.
/// Why:
///  Task arguments forward the timeout as this flag followed by seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const timeoutFlag = '--timeout';
/// ```
pub const TIMEOUT_FLAG: &str = "--timeout";

/// What:
///  Flag carrying the per-mutant build timeout.
/// Why:
///  Task arguments forward the build timeout only when the caller names one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const buildTimeoutFlag = '--build-timeout';
/// ```
pub const BUILD_TIMEOUT_FLAG: &str = "--build-timeout";

/// What:
///  Flag that repeats one mutant-name regular expression.
/// Why:
///  Every examine pattern becomes this flag and its value in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const examineFlag = '--examine';
/// ```
pub const EXAMINE_FLAG: &str = "--examine";

/// What:
///  Flag carrying the container memory limit.
/// Why:
///  Task arguments forward memory only when the caller names a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const memoryFlag = '--memory';
/// ```
pub const MEMORY_FLAG: &str = "--memory";

/// What:
///  Flag carrying the container CPU count.
/// Why:
///  Task arguments forward CPUs only when the caller names a count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const cpusFlag = '--cpus';
/// ```
pub const CPUS_FLAG: &str = "--cpus";

/// What:
///  Flag carrying the campaign pass count.
/// Why:
///  Task arguments forward one or two passes only when the caller names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const passesFlag = '--passes';
/// ```
pub const PASSES_FLAG: &str = "--passes";

/// What:
///  Environment variable that turns the disk weight off.
/// Why:
///  A runner whose control groups cannot carry io.weight sets it to off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DISK_WEIGHT_SWITCH = 'CONTAINER_LIMIT_DISK_WEIGHT';
/// ```
pub const DISK_WEIGHT_SWITCH: &str = "CONTAINER_LIMIT_DISK_WEIGHT";

/// What:
///  Only switch value that turns the disk weight off.
/// Why:
///  Any other value,
///  an empty one included,
///  keeps the weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DISK_WEIGHT_OFF = 'off';
/// ```
pub const DISK_WEIGHT_OFF: &str = "off";

/// What:
///  Default control-group hierarchy root.
/// Why:
///  A caller that does not inject a test root inspects the Linux cgroup mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CGROUP_ROOT = '/sys/fs/cgroup';
/// ```
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup";

/// What:
///  Line written to standard error when the machine cannot carry the disk weight.
/// Why:
///  The container still starts without the weight and the line says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISK_WEIGHT_UNAVAILABLE_NOTE = 'container-limit-core: ...';
/// ```
pub const DISK_WEIGHT_UNAVAILABLE_NOTE: &str = "container-limit-core: this machine's control groups offer no io.weight disk weight, so containers start without the disk-weight limit; the memory, CPU and process limits stay";

/// What:
///  File holding the controllers available below one cgroup.
/// Why:
///  The v2 hierarchy check reads this file at a root or parent cgroup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CGROUP_CONTROLLERS_FILE = 'cgroup.controllers';
/// ```
pub(crate) const CGROUP_CONTROLLERS_FILE: &str = "cgroup.controllers";

/// What:
///  File holding the controllers enabled for a cgroup's children.
/// Why:
///  Delegation to a scope's parent decides whether io.weight reaches the scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CGROUP_SUBTREE_CONTROL_FILE = 'cgroup.subtree_control';
/// ```
pub(crate) const CGROUP_SUBTREE_CONTROL_FILE: &str = "cgroup.subtree_control";

/// What:
///  Root-only file of the iocost policy.
/// Why:
///  Its absence makes the kernel probe look for an io child without io.weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const IO_COST_MODEL_FILE = 'io.cost.model';
/// ```
pub(crate) const IO_COST_MODEL_FILE: &str = "io.cost.model";

/// What:
///  Weight file both disk-weight options need.
/// Why:
///  The support check looks for this file in the cgroup that starts a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const IO_WEIGHT_FILE = 'io.weight';
/// ```
pub(crate) const IO_WEIGHT_FILE: &str = "io.weight";

/// What:
///  Controller whose delegation decides whether a cgroup can carry io.weight.
/// Why:
///  Controller lists are searched for this one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const IO_CONTROLLER = 'io';
/// ```
pub(crate) const IO_CONTROLLER: &str = "io";

/// What:
///  Names of the two rootful cgroup parents Podman uses.
/// Why:
///  The rootful check tries systemd's machine slice before the cgroupfs parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROOTFUL_PARENT_NAMES = ['machine.slice', 'libpod_parent'] as const;
/// ```
pub(crate) const ROOTFUL_PARENT_NAMES: [&str; 2] = ["machine.slice", "libpod_parent"];

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_constants_tests.rs"]
mod tests;
