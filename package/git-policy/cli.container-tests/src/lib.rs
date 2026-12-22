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

/// One old index body read into carried items and refused-line findings.
pub mod module_index_body_reading;
/// Carrying one old body's `mod` lines and `use` items to target folders.
pub mod module_index_carried_items;
/// Carrying one old list's entries to target folders and mapping files to modules.
pub mod module_index_entry_carrying;
/// Building one new index per target folder and reporting target folders.
pub mod module_index_index_writing;
/// Path and use scanning helpers for carrying old body lines to target folders.
pub mod module_index_item_carrying;
/// `mod` declarations,
/// `use` items,
/// brace counts and `#[path]` values read from old index lines.
pub mod module_index_line_declarations;
/// Line predicates,
/// identifier scans and UTF-16 positions for old index lines.
pub mod module_index_line_text;
/// One old index read into top-doc paragraphs,
/// fence,
/// list entries,
/// items and findings.
pub mod module_index_old_index_reading;
/// Splitting one old folder index into one index per target folder.
pub mod module_index_one_index_per_target_folder;
/// Marker constants,
/// reasons and typed records of splitting one folder index.
pub mod module_index_parts;
/// Working records of the body,
/// list and written-index answers.
pub mod module_index_reading_parts;
/// Re-exported names of `use` items and of every re-exporting old index item.
pub mod module_index_reexports;
/// Refusal sentences and line ordering for unsplit old index lines.
pub mod module_index_refusal_sentences;
/// Renaming one carried declaration,
/// path attribute,
/// `use` item,
/// list entry or fence.
pub mod module_index_renaming;
/// UTF-16 code unit positions and slices matching JavaScript string indexing.
pub mod module_index_text_units;
