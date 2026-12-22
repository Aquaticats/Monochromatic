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

/// Rented machine commit refusal type.
pub mod rented_commit_error;
/// Bounded promptless host Git queries and their test seam.
pub mod rented_commit_git_query;
/// URL parsing subset used by anonymous remote address derivation.
pub mod rented_commit_url;
/// Full commit hash recognition and anonymous remote URL derivation.
pub mod rented_commit_address;
/// Single-quote shell word spelling used by checkout scripts.
pub mod rented_commit_shell_quote;
/// Whether a worktree commit is already published at its remote.
pub mod rented_commit_published;
/// Remote name lookup,
/// branch holding lookup and the plain push command.
pub mod rented_commit_remote;
/// Checkout lines,
/// fetch script text and anonymous Git environment lines.
pub mod rented_commit_checkout;
/// Fetch-or-archive commit source planning before a machine is made.
pub mod rented_commit_source;
