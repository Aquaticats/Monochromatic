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

/// Order-preserving JSON tree for the crate-loop fixture readers.
pub mod crate_loop_json_order;

/// Characters,
/// comments,
/// names and path chains of one Rust source text.
pub mod crate_loop_source_characters;

/// String,
/// raw string,
/// byte string and character literal readers.
pub mod crate_loop_source_literals;

/// Use-tree entries,
/// aliases and globs.
pub mod crate_loop_use_declaration;

/// One-file scan of declared names,
/// use paths and crate-rooted paths.
pub mod crate_loop_file_scan;

/// Rust `mod` declarations,
/// path attributes and test gates.
pub mod crate_loop_module_declarations;

/// Compiler-style file lookup for one module declaration.
pub mod crate_loop_module_file_location;

/// Crate roots and library name from a Cargo manifest.
pub mod crate_loop_crate_manifest;

/// The crate module tree from manifest roots and declarations.
pub mod crate_loop_module_tree;

/// Directed graphs and their strongly connected sets.
pub mod crate_loop_graph_sets;

/// Graph loops,
/// loop membership and mutual pairs.
pub mod crate_loop_graphs;

/// Use and unfollowed-use records.
pub mod crate_loop_use_shapes;

/// Written crate path resolution against the module tree.
pub mod crate_loop_path_resolution;

/// Defining files through re-exports and macros.
pub mod crate_loop_defining_file;

/// All uses one tree's release files write.
pub mod crate_loop_uses;

/// Folder ids,
/// group data parsing and uses between folders.
pub mod crate_loop_folders;

/// Least-move cut of a mutual folder pair.
pub mod crate_loop_folders_cut;

/// Reading record shapes for loops,
/// pairs and counts.
pub mod crate_loop_reading_shapes;

/// Placement,
/// counting and graph steps of one reading.
pub mod crate_loop_reading_steps;

/// Placement data,
/// group shelf and decided-row reading.
pub mod crate_loop_placement_data;

/// One file's placement in the plan's order.
pub mod crate_loop_placement_rows;

/// Path,
/// key and shelf helpers of the placement row reader.
pub(crate) mod crate_loop_placement_rows_helpers;

/// Mutual folder pairs and what ends each.
pub mod crate_loop_folder_pairs;

/// The whole crate-loop reading of one tree.
pub mod crate_loop_reading;

/// Printed lines of the loops command.
pub mod crate_loop_printed;

/// The `split:loops` command arguments and output.
pub mod crate_loop_command;
