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

/// Shared records,
/// refusals and public surface of source-folder placement.
pub mod source_placement;

/// Pure group record types consumed by placement path rules.
pub mod source_placement_group_record;

/// Line and word scanners shared by placement readers.
pub mod source_placement_text_lines;

/// JSON object shape guard for planning data.
pub mod source_placement_reading_a_json_object;

/// Module name,
/// sidecar and folder index predicates for a file name.
pub mod source_placement_the_names_of_a_file;

/// Comment and literal blanking for Rust source text.
pub mod source_placement_code_regions;

/// Planning data rows,
/// folder targets and single-item targets.
pub mod source_placement_reading_the_planning_data;

/// Decided placement rows read from the decided folder.
pub mod source_placement_reading_the_decided_rows;

/// Test target root paths read from the crate manifest.
pub mod source_placement_reading_the_crates_manifest;

/// Source folder files,
/// path declarations and manifest roots.
pub mod source_placement_reading_the_source_tree;

/// Data path level and standing path key spelling.
pub mod source_placement_data_path_level;

/// Group record file read into shelves,
/// libraries and rows.
pub mod source_placement_reading_the_group_record;

/// Placed file target path,
/// shelf and module path.
pub mod source_placement_the_path_a_placed_file_takes;

/// Old index marker,
/// reason and record shapes.
pub mod source_placement_old_index_parts;

/// Old index line,
/// identifier and declaration readers.
pub mod source_placement_old_index_lines;

/// Old index body items and findings reader.
pub mod source_placement_old_index_body;

/// Old index top doc,
/// list and body parser.
pub mod source_placement_old_index_parse;

/// Re-exported names of an old index use item.
pub mod source_placement_old_index_reexports;

/// Renaming carried old-index lines.
pub mod source_placement_old_index_renaming;

/// Use-path readers and absolute path rewrites for carried items.
pub mod source_placement_old_index_use_paths;

/// Carrying old-index mod lines and use items.
pub mod source_placement_old_index_carrying_body;

/// Writing refused old-index findings as sentences.
pub mod source_placement_old_index_findings;

/// Carrying old-index list entries.
pub mod source_placement_old_index_carrying_list;

/// Writing one new index per target folder.
pub mod source_placement_old_index_writing;

/// Index `mod` lines declared beside the index or inside a body.
pub mod source_placement_reading_the_mod_lines_of_an_index;

/// The subject one sidecar follows.
pub mod source_placement_reading_the_subject_of_a_sidecar;

/// A file's standing folder,
/// targets and decided row.
pub mod source_placement_reading_where_a_file_stands;

/// Targets the rows of an index's files name.
pub mod source_placement_the_rows_an_index_reads;

/// Target folders one folder's own index goes into.
pub mod source_placement_the_target_folders_of_an_index;

/// The row rules of one file's own module.
pub mod source_placement_the_row_of_a_files_own_module;

/// The row of a sidecar whose subject is a sidecar.
pub mod source_placement_the_row_of_a_subject_sidecar;

/// The row one sidecar takes from its subject.
pub mod source_placement_the_row_of_a_sidecar;

/// Placement of one file as a row,
/// split,
/// refusal or own rules.
pub mod source_placement_one_files_placement;

/// Placement of every line an old index declares.
pub mod source_placement_the_modules_an_old_index_declares;

/// Placing or splitting one folder's own index.
pub mod source_placement_splitting_a_folders_index;

/// Placing every file of one source folder.
pub mod source_placement_placing_a_folders_files;
