//! Constant names from the rented gate script module that this group's evidence and verdict modules read,
//! kept beside their port until the script module itself is bound.

/// The tasks a gate's checks run,
/// re-exported from the script words module.
pub use crate::remote_prepare_gate_script_words::RENTED_GATE_CHECK_TASKS;

/// Folder a rented machine keeps logs and build files in.
pub const RENTED_MACHINE_ROOT: &str = "/home/ubuntu/git-policy-cli-rented";
/// Folder the gate program makes its scratch folders under.
pub const GATE_SCRATCH_ROOT_PATH: &str = "/home/ubuntu/git-policy-cli-rented/gate-scratch";
/// Every line the gate printed.
pub const RENTED_GATE_LOG: &str = "/home/ubuntu/git-policy-cli-rented/rented-gate.log";
/// The checks' own lines.
pub const RENTED_GATE_CHECKS_LOG: &str = "/home/ubuntu/git-policy-cli-rented/rented-checks.log";
/// One mark line per step of the script.
pub const RENTED_GATE_TIMELINE: &str = "/home/ubuntu/git-policy-cli-rented/rented-timeline.log";
/// One memory and container sample per second.
pub const RENTED_GATE_SAMPLES_FILE: &str = "/home/ubuntu/git-policy-cli-rented/rented-samples.txt";
/// The full test list each gate share writes for the last check.
pub const RENTED_GATE_TEST_LIST: &str =
    "/home/ubuntu/git-policy-cli-rented/rented-gate-test-list.txt";
/// Archive name pushed into the machine's shared folder.
pub const GATE_SNAPSHOT_ARCHIVE: &str = "gate-subject.tar.gz";
/// Mark one check's own end writes into the checks log.
pub const CHECK_END_MARK: &str = "CHECKS-END:";
/// Prefix every check task carries.
pub const CHECK_TASK_PACKAGE_PREFIX: &str = "//package/git-policy/cli:";
/// Timeout of one whole gate action inside the machine.
pub const GATE_ACTION_TIMEOUT_MS: i64 = 8_400_000;
/// Timeout of one checks-only action inside the machine.
pub const CHECKS_ACTION_TIMEOUT_MS: i64 = 3_600_000;
/// Timeout of the gate's own pieces installation.
pub const GATE_PREPARE_TIMEOUT_MS: i64 = 1_800_000;
/// Environment variable naming the gate image tag.
pub const GATE_IMAGE_TAG_VARIABLE: &str = "GIT_POLICY_NATIVE_IMAGE_TAG";
/// Default tag of the gate image.
pub const DEFAULT_GATE_IMAGE_TAG: &str = "development";
/// Repository of the gate test image.
pub const NATIVE_TEST_IMAGE_REPOSITORY: &str = "localhost/git-policy-native-test";
