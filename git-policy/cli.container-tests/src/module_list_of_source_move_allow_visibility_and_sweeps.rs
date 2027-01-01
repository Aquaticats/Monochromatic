//! What:
//!  Declares the source move allow-list and visibility readers and the sweep steps.
//! Why:
//!  Every allow-list and visibility and sweep module is declared here with its path beside this file.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_source_move_allow_visibility_and_sweeps";
//! ```

/// Ordered string maps and sets matching JavaScript insertion order.
#[path = "source_move_allow_collections.rs"]
pub mod source_move_allow_collections;

/// Typed allow-list change set and narrow input records.
#[path = "source_move_allow_model.rs"]
pub mod source_move_allow_model;

/// Allow-list refusal type and word reader.
#[path = "source_move_allow_refusal.rs"]
pub mod source_move_allow_refusal;

/// Path spelling and ordering helpers for the allow-list port.
#[path = "source_move_allow_paths.rs"]
pub mod source_move_allow_paths;

/// Production-text,
/// folder-name and entry-walking readers.
#[path = "source_move_allow_source_text.rs"]
pub mod source_move_allow_source_text;

/// Crate-path scanners for uses and moved item names.
#[path = "source_move_allow_scan.rs"]
pub mod source_move_allow_scan;

/// Shared path,
/// text and scanner helpers for the allow-list port.
#[path = "source_move_allow_text.rs"]
pub mod source_move_allow_text;

/// Allow-list line proofs and the refusal sentence.
#[path = "source_move_allow_proof.rs"]
pub mod source_move_allow_proof;

/// The folders a allow-list line names.
#[path = "source_move_allow_folders.rs"]
pub mod source_move_allow_folders;

/// Use proofs and split use lines.
#[path = "source_move_allow_use_proof.rs"]
pub mod source_move_allow_use_proof;

/// Summary-missing line expansion.
#[path = "source_move_allow_summary_missing.rs"]
pub mod source_move_allow_summary_missing;

/// Per-line allow-list context.
#[path = "source_move_allow_context.rs"]
pub mod source_move_allow_context;

/// Allow-list branch for a nested folder.
#[path = "source_move_allow_folder_named.rs"]
pub mod source_move_allow_folder_named;

/// Group,
/// summary and group-file allow-list branches.
#[path = "source_move_allow_group_lines.rs"]
pub mod source_move_allow_group_lines;

/// Link and glob allow-list branches.
#[path = "source_move_allow_link_lines.rs"]
pub mod source_move_allow_link_lines;

/// Missing-link allow-list branches.
#[path = "source_move_allow_missing_lines.rs"]
pub mod source_move_allow_missing_lines;

/// Two-ended allow-list line branch.
#[path = "source_move_allow_two_ended.rs"]
pub mod source_move_allow_two_ended;

/// Allow-list line dispatch.
#[path = "source_move_allow_lines.rs"]
pub mod source_move_allow_lines;

/// Post-move folder graph,
/// loop walk and line counts.
#[path = "source_move_allow_graph.rs"]
pub mod source_move_allow_graph;

/// Allow-list reconciliation and stale-line refusal.
#[path = "source_move_allow_reconcile.rs"]
pub mod source_move_allow_reconcile;

/// Allow-list planning and report generation.
#[path = "source_move_allow_plan.rs"]
pub mod source_move_allow_plan;

/// Typed visibility,
/// link and refusal inputs and answers.
#[path = "source_move_visibility_types.rs"]
pub mod source_move_visibility_types;

/// Regex-free visibility,
/// declaration and word-boundary scanners.
#[path = "source_move_visibility_rust_scanner.rs"]
pub mod source_move_visibility_rust_scanner;

/// POSIX path arithmetic and link-target resolution.
#[path = "source_move_visibility_source_paths.rs"]
pub mod source_move_visibility_source_paths;

/// Narrow Rust item declarations read from one text.
#[path = "source_move_visibility_narrow_items.rs"]
pub mod source_move_visibility_narrow_items;

/// Restricted Rust fields and their owning types.
#[path = "source_move_visibility_restricted_fields.rs"]
pub mod source_move_visibility_restricted_fields;

/// A moved file text with proved narrow items widened.
#[path = "source_move_visibility_widened_text.rs"]
pub mod source_move_visibility_widened_text;

/// Every widening read from a crate tree and its summary.
#[path = "source_move_visibility_widenings_of_move.rs"]
pub mod source_move_visibility_widenings_of_move;

/// Source-root folders and folder entry names without following links.
#[path = "source_move_visibility_source_tree.rs"]
pub mod source_move_visibility_source_tree;

/// Folders used by rewritten source text.
#[path = "source_move_visibility_links_of_a_move.rs"]
pub mod source_move_visibility_links_of_a_move;

/// Links of a standing folder whose files partly leave.
#[path = "source_move_visibility_links_of_files_leaving.rs"]
pub mod source_move_visibility_links_of_files_leaving;

/// Links a move renames,
/// makes and removes.
#[path = "source_move_visibility_link_moves.rs"]
pub mod source_move_visibility_link_moves;

/// Collisions and retired-index refusals before a first write.
#[path = "source_move_visibility_taken_targets.rs"]
pub mod source_move_visibility_taken_targets;

/// Already-aimed links,
/// taken link names and symlink tests.
#[path = "source_move_visibility_link_targets.rs"]
pub mod source_move_visibility_link_targets;

/// Narrow report view traits read by the source-move sweep and runner printers.
#[path = "source_move_sweep_report_views.rs"]
pub mod source_move_sweep_report_views;

/// The typed boundary failure and refusal classification of the source-move sweep.
#[path = "source_move_sweep_failure.rs"]
pub mod source_move_sweep_failure;

/// Entry existence and folder name filesystem probes for the source-move sweep.
#[path = "source_move_sweep_paths.rs"]
pub mod source_move_sweep_paths;

/// The sweep command's parsed words and defaults.
#[path = "source_move_sweep_options.rs"]
pub mod source_move_sweep_options;

/// The folders standing under a source root and the folders a sweep reads.
#[path = "source_move_sweep_folders_standing.rs"]
pub mod source_move_sweep_folders_standing;

/// The visited and unnamed folder lists of one sweep.
#[path = "source_move_sweep_folders_visits.rs"]
pub mod source_move_sweep_folders_visits;

/// The `uses/` graph and bottom-first folder order of one sweep.
#[path = "source_move_sweep_order.rs"]
pub mod source_move_sweep_order;

/// The target folders of the data and already-at-target check.
#[path = "source_move_sweep_folders_placed.rs"]
pub mod source_move_sweep_folders_placed;

/// Typed boundary values and callbacks connecting concrete movers.
#[path = "source_move_sweep_boundary.rs"]
pub mod source_move_sweep_boundary;

/// Everything a sweep reads before its first folder moves.
#[path = "source_move_sweep_reading.rs"]
pub mod source_move_sweep_reading;

/// The walk over one sweep's folders,
/// one move at a time.
#[path = "source_move_sweep_walk.rs"]
pub mod source_move_sweep_walk;

/// What one every-folder run prints and its failure decision.
#[path = "source_move_sweep_printing.rs"]
pub mod source_move_sweep_printing;

/// What one file-keyed run prints.
#[path = "source_move_sweep_file_report.rs"]
pub mod source_move_sweep_file_report;

/// What one single-folder run prints.
#[path = "source_move_sweep_folder_report.rs"]
pub mod source_move_sweep_folder_report;

/// The file-keyed runner's parsed words and `clap` parser.
#[path = "source_move_sweep_file_words.rs"]
pub mod source_move_sweep_file_words;

/// The file-keyed runner with typed move and guard callbacks.
#[path = "source_move_sweep_file_runner.rs"]
pub mod source_move_sweep_file_runner;

/// The single-folder runner's parsed words and `clap` parser.
#[path = "source_move_sweep_folder_runner.rs"]
pub mod source_move_sweep_folder_runner;

/// The every-folder command with typed move and guard callbacks.
#[path = "source_move_sweep_command.rs"]
pub mod source_move_sweep_command;

/// Shared defaults and unconnected-operation helpers for the source-move binaries.
#[path = "source_move_sweep_binary.rs"]
pub mod source_move_sweep_binary;
