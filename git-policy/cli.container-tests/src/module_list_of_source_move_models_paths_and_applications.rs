//! What:
//!  Declares the source move model and path records and the source layout and application steps.
//! Why:
//!  Every source move model and application module is declared here with its path beside this file.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_source_move_models_paths_and_applications";
//! ```

/// Node POSIX path join and relative results for the mover path rules.
#[path = "source_move_model_node_paths.rs"]
pub mod source_move_model_node_paths;

/// Runtime constants and sentinels of the source move model.
#[path = "source_move_model_constants.rs"]
pub mod source_move_model_constants;

/// Refusal class and typed failures of the source move model.
#[path = "source_move_model_error.rs"]
pub mod source_move_model_error;

/// JSON wire shape of the group record inside mover records.
#[path = "source_move_model_group_wire.rs"]
pub mod source_move_model_group_wire;

/// Report records one source-folder move answers with.
#[path = "source_move_model_report_records.rs"]
pub mod source_move_model_report_records;

/// Plan,
/// option,
/// block,
/// path and undo records of the mover.
#[path = "source_move_model_records.rs"]
pub mod source_move_model_records;

/// Allow-list line options,
/// context and answer records.
#[path = "source_move_model_allow_line_records.rs"]
pub mod source_move_model_allow_line_records;

/// Path helpers of the source-folder mover.
#[path = "source_move_model_path_of_each_move.rs"]
pub mod source_move_model_path_of_each_move;

/// Files one folder keeps,
/// with sidecars and staying placements.
#[path = "source_move_model_files_a_folder_keeps.rs"]
pub mod source_move_model_files_a_folder_keeps;

/// Typed integration seams for sibling modules the model calls.
#[path = "source_move_model_boundaries.rs"]
pub mod source_move_model_boundaries;

/// Target folder maps and nested-folder rewrite pairs of a move.
#[path = "source_move_model_folder_paths_of_a_move.rs"]
pub mod source_move_model_folder_paths_of_a_move;

/// Target tree block reader and checked line and word lookups.
#[path = "source_move_model_reading_the_target_blocks.rs"]
pub mod source_move_model_reading_the_target_blocks;

/// Target folder files,
/// standing files and test-only mounted names.
#[path = "source_move_model_files_a_target_folder_holds.rs"]
pub mod source_move_model_files_a_target_folder_holds;

/// Placement reading with single-item proof and collision checks.
#[path = "source_move_model_reading_the_placement.rs"]
pub mod source_move_model_reading_the_placement;

/// Files one folder leaves,
/// read from its rows and placements.
#[path = "source_move_model_files_a_folder_leaves.rs"]
pub mod source_move_model_files_a_folder_leaves;

/// Paths one source-folder move writes,
/// worked out before any write.
#[path = "source_move_model_paths_a_move_writes.rs"]
pub mod source_move_model_paths_a_move_writes;

/// Authoritative shared data model of the source-folder mover.
#[path = "source_move_model.rs"]
pub mod source_move_model;

/// Narrow source-move path records,
/// rewrites,
/// refinements and reference-facing spellings.
#[path = "source_move_path_types.rs"]
pub mod source_move_path_types;

/// Linear string matchers preserving literals,
/// attributes and byte offsets.
#[path = "source_move_path_lexing.rs"]
pub mod source_move_path_lexing;

/// POSIX path helpers shared by the source-move path rewrites.
#[path = "source_move_path_paths.rs"]
pub mod source_move_path_paths;

/// Path pairs a move rewrites and the folders it carries away.
#[path = "source_move_path_rewrites.rs"]
pub mod source_move_path_rewrites;

/// Include literals,
/// braced `use` prefixes,
/// `super::` paths and changed lines.
#[path = "source_move_path_includes.rs"]
pub mod source_move_path_includes;

/// Braced `use` prefix rewrites for moved folders.
#[path = "source_move_path_braced_uses.rs"]
pub mod source_move_path_braced_uses;

/// `super::` sibling path rewrites for moved files.
#[path = "source_move_path_super_rewrites.rs"]
pub mod source_move_path_super_rewrites;

/// Reading one file's text when it stands there.
#[path = "source_move_path_file_reading.rs"]
pub mod source_move_path_file_reading;

/// Declared `#[path]` module pairs of placed files.
#[path = "source_move_path_path_attributes_declared.rs"]
pub mod source_move_path_path_attributes_declared;

/// Rewrites of a moved file's `#[path]` values.
#[path = "source_move_path_path_attributes_of_file.rs"]
pub mod source_move_path_path_attributes_of_file;

/// Folder spellings a file writes and folder module chains.
#[path = "source_move_path_spellings.rs"]
pub mod source_move_path_spellings;

/// Folder disagreement refusals,
/// renamed-use preservation and whole-path replacement.
#[path = "source_move_path_folder_twice.rs"]
pub mod source_move_path_folder_twice;

/// Test-file predicate and production text readers.
#[path = "source_move_path_production_text.rs"]
pub mod source_move_path_production_text;

/// Files a move rewrites,
/// level moves and source texts.
#[path = "source_move_path_files_to_rewrite.rs"]
pub mod source_move_path_files_to_rewrite;

/// One file's single path-rewriting pass.
#[path = "source_move_path_rewrite_text.rs"]
pub mod source_move_path_rewrite_text;

/// Every file's rewritten text after a move with typed collaborator points.
#[path = "source_move_path_new_text_types.rs"]
pub mod source_move_path_new_text_types;

/// Every file's rewritten text after a move.
#[path = "source_move_path_new_text.rs"]
pub mod source_move_path_new_text;

/// Typed failures of the source move apply family.
#[path = "source_move_apply_error.rs"]
pub mod source_move_apply_error;

/// Failed process exit code and output tail helpers.
#[path = "source_move_apply_process_error.rs"]
pub mod source_move_apply_process_error;

/// Node path spelling helpers for the source move apply family.
#[path = "source_move_apply_paths.rs"]
pub mod source_move_apply_paths;

/// Narrow option and Git context records of the source move apply family.
#[path = "source_move_apply_options.rs"]
pub mod source_move_apply_options;

/// Folder planning and presence checks for applying a move.
#[path = "source_move_apply_folders.rs"]
pub mod source_move_apply_folders;

/// Reading one file's text or its missing answer.
#[path = "source_move_apply_texts.rs"]
pub mod source_move_apply_texts;

/// Git command boundary with an injected backend.
#[path = "source_move_apply_git_command.rs"]
pub mod source_move_apply_git_command;

/// Shared Git boundary wrapper for commit helpers.
#[path = "source_move_apply_commit_paths_git_boundary.rs"]
pub mod source_move_apply_commit_paths_git_boundary;

/// Bounded check command boundary.
#[path = "source_move_apply_check.rs"]
pub mod source_move_apply_check;

/// Narrow apply plan records and integration traits.
#[path = "source_move_apply_plan_types.rs"]
pub mod source_move_apply_plan_types;

/// Refusing a move from an uncommitted tree.
#[path = "source_move_apply_refuse_dirty_tree.rs"]
pub mod source_move_apply_refuse_dirty_tree;

/// Repository paths,
/// emptied folders and staging.
#[path = "source_move_apply_commit_paths.rs"]
pub mod source_move_apply_commit_paths;

/// Uncommitted-path refusal,
/// unstaging and committing.
#[path = "source_move_apply_commit.rs"]
pub mod source_move_apply_commit;

/// Undo log recording and restoring move writes.
#[path = "source_move_apply_undo_log.rs"]
pub mod source_move_apply_undo_log;

/// Every path an apply plan writes in touch order.
#[path = "source_move_apply_written_paths.rs"]
pub mod source_move_apply_written_paths;

/// Rename and link re-aiming step of plan application.
#[path = "source_move_apply_plan_moves.rs"]
pub mod source_move_apply_plan_moves;

/// Text,
/// list,
/// removal,
/// folder and link steps of plan application.
#[path = "source_move_apply_plan_files.rs"]
pub mod source_move_apply_plan_files;

/// Applying a plan to a disposable crate root.
#[path = "source_move_apply_plan.rs"]
pub mod source_move_apply_plan;

/// Bounded formatter run over written Rust files.
#[path = "source_move_apply_format.rs"]
pub mod source_move_apply_format;

/// What:
///  Node POSIX path `relative` matching the layout readers' error sentences.
/// Why:
///  Module and lifted file places are named relative to a crate or repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { relative } from 'node:path';
/// ```
#[path = "source_layout_node_paths.rs"]
pub mod source_layout_node_paths;

/// The source layout refusal classes and the failures a layout read propagates.
#[path = "source_layout_error.rs"]
pub mod source_layout_error;

/// Reading `[lib]` and `[[bin]]` paths and the edition from a manifest.
#[path = "source_layout_manifest_paths.rs"]
pub mod source_layout_manifest_paths;

/// The no-link source tree walk in UTF-16 code-unit order.
#[path = "source_layout_source_tree.rs"]
pub mod source_layout_source_tree;

/// The planning data's crate names and the program crate's own name.
#[path = "source_layout_crate_names.rs"]
pub mod source_layout_crate_names;

/// The one source folder every manifest target path shares.
#[path = "source_layout_source_folder.rs"]
pub mod source_layout_source_folder;

/// The lifted and folded crate lists of the libraries file.
#[path = "source_layout_lifted_crates.rs"]
pub mod source_layout_lifted_crates;

/// The program crate's name,
/// source root and edition read from the layout files.
#[path = "source_layout.rs"]
pub mod source_layout;

/// Finding one Rust module's file by the module's own name.
#[path = "source_layout_rust_module.rs"]
pub mod source_layout_rust_module;

/// The configuration block parser for JSONC linter configuration text.
#[path = "source_layout_jsonc_configuration.rs"]
pub mod source_layout_jsonc_configuration;

/// One lifted package's layout block and its two rules' faults.
#[path = "source_layout_layout_block.rs"]
pub mod source_layout_layout_block;

/// The repository linter configuration's layout block reading.
#[path = "source_layout_layout_blocks.rs"]
pub mod source_layout_layout_blocks;

/// The typed failure of the repair layout readers.
#[path = "source_layout_repair_error.rs"]
pub mod source_layout_repair_error;

/// The lifted libraries' own sources under their package folders.
#[path = "source_layout_lifted_library_sources.rs"]
pub mod source_layout_lifted_library_sources;

/// The shared placement facts the repair layout readers need.
#[path = "source_layout_repair_placement.rs"]
pub mod source_layout_repair_placement;

/// The repair library's test files and their module names.
#[path = "source_layout_repair_library_tests.rs"]
pub mod source_layout_repair_library_tests;

/// Placing crate files named by their own file names.
#[path = "source_layout_repair_placings.rs"]
pub mod source_layout_repair_placings;

/// What:
///  Maps every sibling source-move error family into the sweep boundary failure.
/// Why:
///  The composition layer joins readers,
///  planners and appliers whose errors differ.
#[path = "source_move_composition_errors.rs"]
pub mod source_move_composition_errors;

/// What:
///  Converts the records of an allow-list between move families.
/// Why:
///  The allow-list conversions stand apart from the rest of the glue.
#[path = "source_move_composition_conversions_of_the_allow_list.rs"]
pub mod source_move_composition_conversions_of_the_allow_list;

/// What:
///  Converts records between sibling move families.
/// Why:
///  Placement,
///  path,
///  visibility,
///  allow-list,
///  index and model records differ in shape.
#[path = "source_move_composition_conversions.rs"]
pub mod source_move_composition_conversions;

/// What:
///  Concrete implementations of the sibling traits the move components call.
/// Why:
///  Path planning,
///  rewriting,
///  placement reading and application each declare a seam.
#[path = "source_move_composition_boundaries.rs"]
pub mod source_move_composition_boundaries;

/// What:
///  Concrete text collaborators,
///  link targets and spelling disagreements.
/// Why:
///  The new-text pass and plan application call these typed sibling seams.
#[path = "source_move_composition_text.rs"]
pub mod source_move_composition_text;

/// What:
///  The concrete source layout reader and the sweep layout callback.
/// Why:
///  The move model takes a layout seam while the source layout reader owns the file rules.
#[path = "source_move_composition_layout.rs"]
pub mod source_move_composition_layout;

/// What:
///  The path,
///  text and link stage of one composition plan.
/// Why:
///  The list and index stage reads its owned records without rereading the tree.
#[path = "source_move_composition_plan_paths.rs"]
pub mod source_move_composition_plan_paths;

/// What:
///  Report fields both folder and file moves derive from a plan.
/// Why:
///  Both moves convert item lists and widening answers into the same records.
#[path = "source_move_composition_report_parts.rs"]
pub mod source_move_composition_report_parts;

/// What:
///  Report-view implementations for the shared source-move report records.
/// Why:
///  The sweep and runner printers read reports through small view traits.
#[path = "source_move_composition_report.rs"]
pub mod source_move_composition_report;

/// What:
///  The reusable planMove composition.
/// Why:
///  One call works out every path,
///  rewrite,
///  list and index before disk changes.
#[path = "source_move_composition_plan.rs"]
pub mod source_move_composition_plan;

/// What:
///  Convert a composition plan into the apply family's plan.
/// Why:
///  The apply family keeps its own narrow plan and ordered text records.
#[path = "source_move_composition_apply_plan.rs"]
pub mod source_move_composition_apply_plan;

/// What:
///  The reusable makeTheMove composition.
/// Why:
///  One call applies,
///  formats,
///  checks,
///  commits and rolls back on a stop.
#[path = "source_move_composition_apply.rs"]
pub mod source_move_composition_apply;

/// What:
///  The reusable moveSourceFolder composition.
/// Why:
///  One folder's dry run or real move reports and commits through one path.
#[path = "source_move_composition_folder.rs"]
pub mod source_move_composition_folder;

/// What:
///  The reusable moveSourceFiles composition.
/// Why:
///  A file-keyed move leaves its folder standing and follows each file's sidecars.
#[path = "source_move_composition_files.rs"]
pub mod source_move_composition_files;

/// What:
///  Concrete functions for every unconnected callback of the three sweep binaries.
/// Why:
///  The binaries parse options and connect typed callbacks.
#[path = "source_move_composition_callbacks.rs"]
pub mod source_move_composition_callbacks;
