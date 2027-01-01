//! What:
//!  Unit controls for the default and option constants.
//! Why:
//!  A changed flag spelling or numeric bound would break callers and captured fixtures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(defaultContainerLimits).toEqual({ memory: '2g', cpus: 2, pidsLimit: 512 });
//! ```

/// Import the parent constants.
use super::{
    BUILD_TIMEOUT_FLAG,
    CPUS_FLAG,
    DEFAULT_CPUS,
    DEFAULT_MEMORY,
    DEFAULT_PIDS_LIMIT,
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    EXAMINE_FLAG,
    LOWEST_DISK_WEIGHT,
    MAXIMUM_UNIT_IO_WEIGHT,
    MEMORY_FLAG,
    PASSES_FLAG,
    SHELL_PROGRAM,
    SYSTEMD_RUN_PROGRAM,
    TIMEOUT_FLAG,
    UNIT_IO_WEIGHT,
};

/// Defaults and flag spellings match the TypeScript constants.
#[test]
fn keeps_recorded_defaults_and_flag_names() {
    assert_eq!(DEFAULT_MEMORY, "2g");
    assert_eq!(DEFAULT_CPUS, 2.0);
    assert_eq!(DEFAULT_PIDS_LIMIT, 512);
    assert_eq!(LOWEST_DISK_WEIGHT, 10);
    assert_eq!(UNIT_IO_WEIGHT, 10);
    assert_eq!(MAXIMUM_UNIT_IO_WEIGHT, 10);
    assert_eq!(SHELL_PROGRAM, "sh");
    assert_eq!(SYSTEMD_RUN_PROGRAM, "systemd-run");
    assert_eq!(TIMEOUT_FLAG, "--timeout");
    assert_eq!(BUILD_TIMEOUT_FLAG, "--build-timeout");
    assert_eq!(EXAMINE_FLAG, "--examine");
    assert_eq!(MEMORY_FLAG, "--memory");
    assert_eq!(CPUS_FLAG, "--cpus");
    assert_eq!(PASSES_FLAG, "--passes");
    assert_eq!(DISK_WEIGHT_SWITCH, "CONTAINER_LIMIT_DISK_WEIGHT");
    assert_eq!(DISK_WEIGHT_OFF, "off");
}
