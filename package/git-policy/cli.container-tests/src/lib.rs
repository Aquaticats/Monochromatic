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

/// Operating-system error codes for absent,
/// removed and wrong-shaped control-group paths.
pub mod scope_accounting_file_error_codes;

/// Which figures and counters one control-group reading answered and whether a new reading answers them all.
pub mod scope_accounting_whole_readings;

/// Where one check scope's control group lives in the hierarchy.
pub mod scope_accounting_cgroup_path;

/// One check scope's figures,
/// bounds and counters read from its control group.
pub mod scope_accounting_cgroup_reader;

/// Sentences naming a scope's task,
/// memory or CPU bound when it failed a check.
pub mod scope_accounting_bound_lines;

/// Labels one process by its argument array,
/// naming nextest's exact test name.
pub mod scope_accounting_process_labels;

/// Leftover processes in a check scope,
/// their names and the wait for them to end.
pub mod scope_accounting_leftover_processes;

/// Background accounting watch that keeps the last whole reading of a scope.
pub mod scope_accounting_watch;

/// What one scoped command answered and what its client printed.
pub mod scope_accounting_command_outcome;

/// Bounded start and wait of one scoped command's client.
pub mod scope_accounting_program_exit;
