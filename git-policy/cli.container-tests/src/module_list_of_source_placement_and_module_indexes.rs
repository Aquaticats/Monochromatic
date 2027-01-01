//! What:
//!  Declares the source placement readers and the module index and crate loop records.
//! Why:
//!  Every placement and module index module is declared here with its path beside this file.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_source_placement_and_module_indexes";
//! ```

/// Pure group record types consumed by placement path rules.
#[path = "source_placement_group_record.rs"]
pub mod source_placement_group_record;

/// Line and word scanners shared by placement readers.
#[path = "source_placement_text_lines.rs"]
pub mod source_placement_text_lines;

/// JSON object shape guard for planning data.
#[path = "source_placement_reading_a_json_object.rs"]
pub mod source_placement_reading_a_json_object;

/// Module name,
/// sidecar and folder index predicates for a file name.
#[path = "source_placement_the_names_of_a_file.rs"]
pub mod source_placement_the_names_of_a_file;

/// Comment and literal blanking for Rust source text.
#[path = "source_placement_code_regions.rs"]
pub mod source_placement_code_regions;

/// Test target root paths read from the crate manifest.
#[path = "source_placement_reading_the_crates_manifest.rs"]
pub mod source_placement_reading_the_crates_manifest;

/// Group record file read into shelves,
/// libraries and rows.
#[path = "source_placement_reading_the_group_record.rs"]
pub mod source_placement_reading_the_group_record;

/// Old index marker,
/// reason and record shapes.
#[path = "source_placement_old_index_parts.rs"]
pub mod source_placement_old_index_parts;

/// Old index line,
/// identifier and declaration readers.
#[path = "source_placement_old_index_lines.rs"]
pub mod source_placement_old_index_lines;

/// Old index body items and findings reader.
#[path = "source_placement_old_index_body.rs"]
pub mod source_placement_old_index_body;

/// Old index top doc,
/// list and body parser.
#[path = "source_placement_old_index_parse.rs"]
pub mod source_placement_old_index_parse;

/// Re-exported names of an old index use item.
#[path = "source_placement_old_index_reexports.rs"]
pub mod source_placement_old_index_reexports;

/// Renaming carried old-index lines.
#[path = "source_placement_old_index_renaming.rs"]
pub mod source_placement_old_index_renaming;

/// Use-path readers and absolute path rewrites for carried items.
#[path = "source_placement_old_index_use_paths.rs"]
pub mod source_placement_old_index_use_paths;

/// Carrying old-index mod lines and use items.
#[path = "source_placement_old_index_carrying_body.rs"]
pub mod source_placement_old_index_carrying_body;

/// Writing refused old-index findings as sentences.
#[path = "source_placement_old_index_findings.rs"]
pub mod source_placement_old_index_findings;

/// Carrying old-index list entries.
#[path = "source_placement_old_index_carrying_list.rs"]
pub mod source_placement_old_index_carrying_list;

/// Writing one new index per target folder.
#[path = "source_placement_old_index_writing.rs"]
pub mod source_placement_old_index_writing;

/// Index `mod` lines declared beside the index or inside a body.
#[path = "source_placement_reading_the_mod_lines_of_an_index.rs"]
pub mod source_placement_reading_the_mod_lines_of_an_index;

/// Shared records,
/// refusals and public surface of source-folder placement.
#[path = "source_placement.rs"]
pub mod source_placement;

/// Planning data rows,
/// folder targets and single-item targets.
#[path = "source_placement_reading_the_planning_data.rs"]
pub mod source_placement_reading_the_planning_data;

/// Decided placement rows read from the decided folder.
#[path = "source_placement_reading_the_decided_rows.rs"]
pub mod source_placement_reading_the_decided_rows;

/// Source folder files,
/// path declarations and manifest roots.
#[path = "source_placement_reading_the_source_tree.rs"]
pub mod source_placement_reading_the_source_tree;

/// Data path level and standing path key spelling.
#[path = "source_placement_data_path_level.rs"]
pub mod source_placement_data_path_level;

/// Placed file target path,
/// shelf and module path.
#[path = "source_placement_the_path_a_placed_file_takes.rs"]
pub mod source_placement_the_path_a_placed_file_takes;

/// A file's standing folder,
/// targets and decided row.
#[path = "source_placement_reading_where_a_file_stands.rs"]
pub mod source_placement_reading_where_a_file_stands;

/// Targets the rows of an index's files name.
#[path = "source_placement_the_rows_an_index_reads.rs"]
pub mod source_placement_the_rows_an_index_reads;

/// Target folders one folder's own index goes into.
#[path = "source_placement_the_target_folders_of_an_index.rs"]
pub mod source_placement_the_target_folders_of_an_index;

/// The row rules of one file's own module.
#[path = "source_placement_the_row_of_a_files_own_module.rs"]
pub mod source_placement_the_row_of_a_files_own_module;

/// The row of a sidecar whose subject is a sidecar.
#[path = "source_placement_the_row_of_a_subject_sidecar.rs"]
pub mod source_placement_the_row_of_a_subject_sidecar;

/// Placement of every line an old index declares.
#[path = "source_placement_the_modules_an_old_index_declares.rs"]
pub mod source_placement_the_modules_an_old_index_declares;

/// The subject one sidecar follows.
#[path = "source_placement_reading_the_subject_of_a_sidecar.rs"]
pub mod source_placement_reading_the_subject_of_a_sidecar;

/// The row one sidecar takes from its subject.
#[path = "source_placement_the_row_of_a_sidecar.rs"]
pub mod source_placement_the_row_of_a_sidecar;

/// Placement of one file as a row,
/// split,
/// refusal or own rules.
#[path = "source_placement_one_files_placement.rs"]
pub mod source_placement_one_files_placement;

/// Placing or splitting one folder's own index.
#[path = "source_placement_splitting_a_folders_index.rs"]
pub mod source_placement_splitting_a_folders_index;

/// Placing every file of one source folder.
#[path = "source_placement_placing_a_folders_files.rs"]
pub mod source_placement_placing_a_folders_files;

/// Marker constants,
/// reasons and typed records of splitting one folder index.
#[path = "module_index_parts.rs"]
pub mod module_index_parts;

/// Working records of the body,
/// list and written-index answers.
#[path = "module_index_reading_parts.rs"]
pub mod module_index_reading_parts;

/// Refusal sentences and line ordering for unsplit old index lines.
#[path = "module_index_refusal_sentences.rs"]
pub mod module_index_refusal_sentences;

/// UTF-16 code unit positions and slices matching JavaScript string indexing.
#[path = "module_index_text_units.rs"]
pub mod module_index_text_units;

/// Line predicates,
/// identifier scans and UTF-16 positions for old index lines.
#[path = "module_index_line_text.rs"]
pub mod module_index_line_text;

/// Renaming one carried declaration,
/// path attribute,
/// `use` item,
/// list entry or fence.
#[path = "module_index_renaming.rs"]
pub mod module_index_renaming;

/// `mod` declarations,
/// `use` items,
/// brace counts and `#[path]` values read from old index lines.
#[path = "module_index_line_declarations.rs"]
pub mod module_index_line_declarations;

/// One old index body read into carried items and refused-line findings.
#[path = "module_index_body_reading.rs"]
pub mod module_index_body_reading;

/// Path and use scanning helpers for carrying old body lines to target folders.
#[path = "module_index_item_carrying.rs"]
pub mod module_index_item_carrying;

/// One old index read into top-doc paragraphs,
/// fence,
/// list entries,
/// items and findings.
#[path = "module_index_old_index_reading.rs"]
pub mod module_index_old_index_reading;

/// Re-exported names of `use` items and of every re-exporting old index item.
#[path = "module_index_reexports.rs"]
pub mod module_index_reexports;

/// Carrying one old body's `mod` lines and `use` items to target folders.
#[path = "module_index_carried_items.rs"]
pub mod module_index_carried_items;

/// Carrying one old list's entries to target folders and mapping files to modules.
#[path = "module_index_entry_carrying.rs"]
pub mod module_index_entry_carrying;

/// Building one new index per target folder and reporting target folders.
#[path = "module_index_index_writing.rs"]
pub mod module_index_index_writing;

/// Splitting one old folder index into one index per target folder.
#[path = "module_index_one_index_per_target_folder.rs"]
pub mod module_index_one_index_per_target_folder;

/// Narrow records,
/// sentinels and refusal type of the source-move index planning group.
#[path = "source_move_index_types.rs"]
pub mod source_move_index_types;

/// File reads and path helpers shared by the source-move index planners.
#[path = "source_move_index_files_and_paths.rs"]
pub mod source_move_index_files_and_paths;

/// Target folder files,
/// sentences and index merging used by the source-move index planners.
#[path = "source_move_index_target_folder_files.rs"]
pub mod source_move_index_target_folder_files;

/// Index file lists,
/// entries and entry lines of the source-move index planners.
#[path = "source_move_index_file_list.rs"]
pub mod source_move_index_file_list;

/// Dependency order of one target folder's files.
#[path = "source_move_index_dependency_order.rs"]
pub mod source_move_index_dependency_order;

/// Shelf doc line breaking and level sentences.
#[path = "source_move_index_top_docs_of_a_shelf.rs"]
pub mod source_move_index_top_docs_of_a_shelf;

/// Writing the index of each shelf a move creates or adds a child to.
#[path = "source_move_index_shelf_indexes.rs"]
pub mod source_move_index_shelf_indexes;

/// Re-exports of files leaving a folder and relative include rewrites.
#[path = "source_move_index_crate_root_reexports.rs"]
pub mod source_move_index_crate_root_reexports;

/// Crate root declarations,
/// replacement and manifest path rewrites.
#[path = "source_move_index_crate_root.rs"]
pub mod source_move_index_crate_root;

/// The crate root's text after a move.
#[path = "source_move_index_crate_roots_text.rs"]
pub mod source_move_index_crate_roots_text;

/// Published-name list and item row rewriting.
#[path = "source_move_index_published_name_list.rs"]
pub mod source_move_index_published_name_list;

/// Re-exports of moved indexes.
#[path = "source_move_index_old_index_reexports.rs"]
pub mod source_move_index_old_index_reexports;

/// The page keeping the top docs of replaced indexes.
#[path = "source_move_index_top_docs_of_replaced.rs"]
pub mod source_move_index_top_docs_of_replaced;

/// The index of one target folder.
#[path = "source_move_index_one_target_folder.rs"]
pub mod source_move_index_one_target_folder;

/// The indexes of a folder whose files leave it.
#[path = "source_move_index_split_folder_indexes.rs"]
pub mod source_move_index_split_folder_indexes;

/// Planning every target folder's index after a move.
#[path = "source_move_index_plan.rs"]
pub mod source_move_index_plan;

/// Order-preserving JSON tree for the crate-loop fixture readers.
#[path = "crate_loop_json_order.rs"]
pub mod crate_loop_json_order;

/// Characters,
/// comments,
/// names and path chains of one Rust source text.
#[path = "crate_loop_source_characters.rs"]
pub mod crate_loop_source_characters;

/// String,
/// raw string,
/// byte string and character literal readers.
#[path = "crate_loop_source_literals.rs"]
pub mod crate_loop_source_literals;

/// Use-tree entries,
/// aliases and globs.
#[path = "crate_loop_use_declaration.rs"]
pub mod crate_loop_use_declaration;

/// One-file scan of declared names,
/// use paths and crate-rooted paths.
#[path = "crate_loop_file_scan.rs"]
pub mod crate_loop_file_scan;

/// Rust `mod` declarations,
/// path attributes and test gates.
#[path = "crate_loop_module_declarations.rs"]
pub mod crate_loop_module_declarations;

/// Compiler-style file lookup for one module declaration.
#[path = "crate_loop_module_file_location.rs"]
pub mod crate_loop_module_file_location;

/// Crate roots and library name from a Cargo manifest.
#[path = "crate_loop_crate_manifest.rs"]
pub mod crate_loop_crate_manifest;

/// The crate module tree from manifest roots and declarations.
#[path = "crate_loop_module_tree.rs"]
pub mod crate_loop_module_tree;

/// Directed graphs and their strongly connected sets.
#[path = "crate_loop_graph_sets.rs"]
pub mod crate_loop_graph_sets;

/// Graph loops,
/// loop membership and mutual pairs.
#[path = "crate_loop_graphs.rs"]
pub mod crate_loop_graphs;

/// Use and unfollowed-use records.
#[path = "crate_loop_use_shapes.rs"]
pub mod crate_loop_use_shapes;

/// Written crate path resolution against the module tree.
#[path = "crate_loop_path_resolution.rs"]
pub mod crate_loop_path_resolution;

/// Defining files through re-exports and macros.
#[path = "crate_loop_defining_file.rs"]
pub mod crate_loop_defining_file;

/// All uses one tree's release files write.
#[path = "crate_loop_uses.rs"]
pub mod crate_loop_uses;

/// Folder ids,
/// group data parsing and uses between folders.
#[path = "crate_loop_folders.rs"]
pub mod crate_loop_folders;

/// Least-move cut of a mutual folder pair.
#[path = "crate_loop_folders_cut.rs"]
pub mod crate_loop_folders_cut;

/// Reading record shapes for loops,
/// pairs and counts.
#[path = "crate_loop_reading_shapes.rs"]
pub mod crate_loop_reading_shapes;

/// Placement,
/// counting and graph steps of one reading.
#[path = "crate_loop_reading_steps.rs"]
pub mod crate_loop_reading_steps;

/// Placement data,
/// group shelf and decided-row reading.
#[path = "crate_loop_placement_data.rs"]
pub mod crate_loop_placement_data;

/// Mutual folder pairs and what ends each.
#[path = "crate_loop_folder_pairs.rs"]
pub mod crate_loop_folder_pairs;

/// Printed lines of the loops command.
#[path = "crate_loop_printed.rs"]
pub mod crate_loop_printed;

/// One file's placement in the plan's order.
#[path = "crate_loop_placement_rows.rs"]
pub mod crate_loop_placement_rows;

/// The whole crate-loop reading of one tree.
#[path = "crate_loop_reading.rs"]
pub mod crate_loop_reading;

/// The `split:loops` command arguments and output.
#[path = "crate_loop_command.rs"]
pub mod crate_loop_command;
