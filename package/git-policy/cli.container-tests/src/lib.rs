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

/// Shared constants and result types for the disk-weight helpers.
pub mod container_image_disk_weight_types;

/// Read-only control-group file probes for disk-weight support.
pub mod container_image_cgroup_files;

/// Rootful and rootless cgroup hierarchy support checks for `io.weight`.
pub mod container_image_cgroup_support;

/// Lowest disk-weight Podman arguments and control-group support dispatch.
pub mod container_image_disk_weight;

/// Container limits.
/// Memory and CPU arithmetic and validation.
pub mod container_image_limits;

/// Podman argument arrays built from container limits.
pub mod container_image_limit_arguments;

/// Parsing of container-limit options from task arguments.
pub mod container_image_limit_options;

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
