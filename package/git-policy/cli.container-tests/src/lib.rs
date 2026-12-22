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

/// Typed guest script refusals with their TypeScript error class names.
pub mod guest_script_refusal;

/// Backend words and folders the guest script helpers pass to `mvm`.
pub mod guest_script_backend_words;

/// The chosen guest name and host log folder one run uses.
pub mod guest_script_chosen_run;

/// Node POSIX path joining and base-name lookup for host logs.
pub mod guest_script_host_paths;

/// Time bounds,
/// poll spacing and status constants of the guest script helpers.
pub mod guest_script_time_bounds;

/// Quoting,
/// guest command lines and detached script file text.
pub mod guest_script_script_text;

/// Pulled guest arm log line,
/// marker and text questions.
pub mod guest_script_arm_log;

/// Guest shared-folder preparation,
/// once per guest name and process.
pub mod guest_script_shared_folder;

/// Step command text,
/// kept failed logs and failure refusals.
pub mod guest_script_step_ending;

/// One guest script command through `mvm exec`.
pub mod guest_script_single_command;

/// Detached guest log arguments,
/// last line,
/// pull,
/// probe and discard.
pub mod guest_script_detached_log_files;

/// Writing,
/// pushing and starting a detached guest script.
pub mod guest_script_detached_start;

/// Waiting for a detached guest script and judging its pulled log.
pub mod guest_script_detached_await;
