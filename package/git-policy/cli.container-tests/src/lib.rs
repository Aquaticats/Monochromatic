//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// SHA-256 digest helper for image tags and fixture checks.
pub mod container_image_sha256;

/// Repository names,
/// build-argument names and exported host paths of the test base images.
pub mod container_image_base_image_constants;

/// Locked Rust toolchain parsing and content-addressed image tags.
pub mod container_image_base_image;

/// Naming rules for resolved base image references and fuzz Containerfiles.
pub mod container_image_base_image_names;

/// Replay the Git container captures on the shared engine's argument and CPU limits.
#[cfg(test)]
mod container_image_limits_tests;

/// Check the shared filesystem probes against the Git test fixtures.
#[cfg(test)]
mod container_image_disk_weight_tests;

/// Release-gate container limits and complete argument arrays.
pub mod container_image_gate_limits;

/// Generated test Containerfile text.
/// Layered-build lines and wrapper snapshot constants.
pub mod container_image_containerfile;

/// Repository settings-file name lookup for the gate image.
pub mod container_image_settings_file;

/// Memory size validation and byte conversion used by gate limit comparison.
pub(crate) mod gate_proof_memory_size;

/// Container limit extraction and comparison for gate proof records.
pub(crate) mod gate_proof_limits;

/// Gate evidence JSON record reading and passed record shape.
pub(crate) mod gate_proof_records;

/// Gate evidence directory listing and accepted evidence decision.
pub(crate) mod gate_proof_evidence;

/// The accepted gate proof record validation,
/// evidence decision and limit comparison.
pub mod gate_proof;

/// The records one gate's TypeScript checks leave beside its log.
pub mod gate_verdict_check_answer_types;

/// Exported constants and bounds of the gate verdict readers.
pub mod gate_verdict_constants;

/// The one refusal type the gate verdict readers and command answer with.
pub mod gate_verdict_error;

/// Gate log lines reduced to the verdict lines a person reads.
pub mod gate_verdict_lines;

/// Reading a gate's log file,
/// where an absent file is empty text.
pub mod gate_verdict_log;

/// Bounded polling for a gate log's verdict.
pub mod gate_verdict_wait;

/// Command-line splitting and whole-number reading for the gate verdict command.
pub mod gate_verdict_arguments;

/// Naming rules for one gate's answer folder,
/// unit,
/// file names and check labels.
pub mod gate_verdict_check_answer_names;

/// Reading one gate's answer records back from the folder its log path names.
pub mod gate_verdict_check_answer_read;

/// Writing one gate's answer records atomically beside its log.
pub mod gate_verdict_check_answer_write;

/// The status lines one gate's verdict prints about the checks beside it.
pub mod gate_verdict_check_lines;

/// Asking systemd whether one user unit still runs.
pub mod gate_verdict_unit_running;
