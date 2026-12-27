//! What:
//! The measured limits of a cleaning pass and the unit names the older installed service and timer had.
//! Why:
//! The automatic transient service carries the limits the old installed oneshot unit carried beside their
//! measurements,
//! and the removal of the old units names the two files an older install wrote.

/// What:
///     `u64` is an unsigned 64 bit whole number (`u32` could not hold a size in bytes past 4 GiB).
///     The most memory a `--dry-run` pass held,
///     page cache included:
///     `memory.peak` of its own scope,
///     the largest of three runs on the workstation on 2026-12-24,
///     with 60 images,
///     4 containers and 10 volumes there and the machine busy with other work.
///     A pass that removes was not measured.
/// Why:
///     The limit beside it is set from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURED_PEAK_MEMORY_BYTES = 142_249_984;
/// ```
pub const MEASURED_PEAK_MEMORY_BYTES: u64 = 142_249_984;

/// The most processes and threads those runs held at once (`pids.peak`),
/// 2026-12-24.
pub const MEASURED_PEAK_TASKS: u64 = 18;

/// The `MemoryMax` of the service,
/// about fifteen times the measured peak,
/// for the removals the measurement did not make.
pub const MEMORY_MAXIMUM_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// The `TasksMax` of the service,
/// many times the measured peak,
/// because Podman starts threads by the number of processors.
pub const TASKS_MAXIMUM: u64 = 512;

/// The `CPUQuota` of the service in percent of one processor.
/// The measured runs used 12 to 14 s of processor time and 28 to 83 s of wall time (2026-12-24),
/// well under two processors.
pub const PROCESSOR_QUOTA_PERCENT: u64 = 200;

/// The `IOWeight` of the service.
/// The old installed unit carried 5,
/// the disk weight every unit of this repository uses.
pub const DISK_WEIGHT: u64 = 5;

/// The `Nice` level of the service.
/// The old installed unit carried 15.
pub const NICE_LEVEL: i64 = 15;

/// The `KillMode` of the service.
/// Only the service process is signalled,
/// so a stop leaves Podman's pause process alone.
pub const KILL_MODE: &str = "process";

/// The old service unit's file name.
pub const OLD_SERVICE_NAME: &str = "podman-lean.service";

/// The old timer unit's file name.
pub const OLD_TIMER_NAME: &str = "podman-lean.timer";

/// What:
/// `the_limits_above_the_measurements` checks at compile time that every limit leaves room above its measurement.
/// Why:
/// A changed measurement or limit that leaves no room stops the build before a pass is cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // assert(MEMORY_MAXIMUM_BYTES > 4 * MEASURED_PEAK_MEMORY_BYTES);
/// ```
const _: () = assert!(MEMORY_MAXIMUM_BYTES > 4 * MEASURED_PEAK_MEMORY_BYTES);
/// The same for the tasks.
const _: () = assert!(TASKS_MAXIMUM > 4 * MEASURED_PEAK_TASKS);

/// The tests of the measured limits.
#[cfg(test)]
#[path = "service_units_tests.rs"]
mod service_units_tests;
