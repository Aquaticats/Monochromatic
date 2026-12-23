//! What:
//!  Declares every split round reader module.
//! Why:
//!  Keeping the split round declarations in one list leaves the crate root inside the code-line budget.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_the_split_round_readers";
//! ```

/// The typed refusals of the shared crate-split source readers.
#[path = "split_placement_inputs_error.rs"]
pub mod split_placement_inputs_error;

/// The reading context,
/// source record,
/// round reading shapes and constants shared by the crate-split rounds.
#[path = "split_placement_inputs_reading.rs"]
pub mod split_placement_inputs_reading;

/// The shared JSON object guard,
/// member lookup and placement row reader.
#[path = "split_placement_inputs_data_shapes.rs"]
pub mod split_placement_inputs_data_shapes;

/// The crate source walk and file or folder questions shared by the rounds.
#[path = "split_placement_inputs_sources.rs"]
pub mod split_placement_inputs_sources;

/// The decided row reader over `layout-placement/decided`.
#[path = "split_placement_inputs_decided_rows.rs"]
pub mod split_placement_inputs_decided_rows;

/// The program folder group reader over the plan's `program_groups` map.
#[path = "split_placement_inputs_groups_of_program_folders.rs"]
pub mod split_placement_inputs_groups_of_program_folders;

/// The public surface re-exporting the shared crate-split reader contracts.
#[path = "split_placement_inputs.rs"]
pub mod split_placement_inputs;

/// The typed folder and command refusals of the split scan and linter rounds.
#[path = "split_scan_and_linter_rounds_error.rs"]
pub mod split_scan_and_linter_rounds_error;

/// The linter finding record and standard-output parser.
#[path = "split_scan_and_linter_rounds_linter_findings.rs"]
pub mod split_scan_and_linter_rounds_linter_findings;

/// The folders handed to the linter and the lifted Rust source count.
#[path = "split_scan_and_linter_rounds_linter_folders.rs"]
pub mod split_scan_and_linter_rounds_linter_folders;

/// Round four's call-shape reading.
#[path = "split_scan_and_linter_rounds_round_four.rs"]
pub mod split_scan_and_linter_rounds_round_four;

/// The typed linter runner seam and shared supervisor default.
#[path = "split_scan_and_linter_rounds_linter_runner.rs"]
pub mod split_scan_and_linter_rounds_linter_runner;

/// Round two's linter reading and its injected-runner entry.
#[path = "split_scan_and_linter_rounds_round_two.rs"]
pub mod split_scan_and_linter_rounds_round_two;

/// The public surface re-exporting the split scan and linter round contracts.
#[path = "split_scan_and_linter_rounds.rs"]
pub mod split_scan_and_linter_rounds;

/// Names,
/// quotes,
/// dotted paths and inline-table fields of a manifest.
#[path = "split_manifest_syntax_names.rs"]
pub mod split_manifest_syntax_names;

/// Dependency table and section header reading for a manifest.
#[path = "split_manifest_syntax_tables.rs"]
pub mod split_manifest_syntax_tables;

/// Walked entries,
/// line entries and package answers of a manifest table.
#[path = "split_manifest_syntax_entries.rs"]
pub mod split_manifest_syntax_entries;

/// Dependency entries of a manifest's own dependency tables.
#[path = "split_manifest_syntax_lines.rs"]
pub mod split_manifest_syntax_lines;

/// Package names and path dependency facts read from a manifest.
#[path = "split_manifest_syntax_paths.rs"]
pub mod split_manifest_syntax_paths;

/// Public manifest dependency grammar exports for the crate-split readings.
#[path = "split_manifest_syntax.rs"]
pub mod split_manifest_syntax;

/// The plain refusal shared by the lifted crate names readers.
#[path = "split_lifted_crate_names_error.rs"]
pub mod split_lifted_crate_names_error;

/// One text folded onto one line with whitespace runs as single spaces.
#[path = "split_lifted_crate_names_one_line.rs"]
pub mod split_lifted_crate_names_one_line;

/// JavaScript object shape and value ordering over the order-preserving JSON tree.
#[path = "split_lifted_crate_names_json_object_values.rs"]
pub mod split_lifted_crate_names_json_object_values;

/// The plan's lifted and folded library lists,
/// read as an answer or a refusal.
#[path = "split_lifted_crate_names_lifted_libraries.rs"]
pub mod split_lifted_crate_names_lifted_libraries;

/// The folder,
/// manifest,
/// crate name and Rust path of one lifted library.
#[path = "split_lifted_crate_names_library_names.rs"]
pub mod split_lifted_crate_names_library_names;

/// The sentences rounds 10 and 11 print about a library's lift.
#[path = "split_lifted_crate_names_sentences.rs"]
pub mod split_lifted_crate_names_sentences;

/// Every standing lifted package with its two layout allow lists.
#[path = "split_lifted_crate_names_standing_packages.rs"]
pub mod split_lifted_crate_names_standing_packages;

/// The line,
/// name,
/// path and folding readers the split's syntax scans share.
#[path = "split_syntax_in_code_lines.rs"]
pub mod split_syntax_in_code_lines;

/// Literal and comment pieces of one text and the end of a block comment.
#[path = "split_syntax_in_code_pieces.rs"]
pub mod split_syntax_in_code_pieces;

/// Held comments,
/// line-comment runs and block-comment margins of one text.
#[path = "split_syntax_in_code_comments.rs"]
pub mod split_syntax_in_code_comments;

/// Item declarations,
/// declaration positions and declared item names of one code text.
#[path = "split_syntax_in_code_declarations.rs"]
pub mod split_syntax_in_code_declarations;

/// Line declarations,
/// field and parameter scans,
/// re-export paths and code blanking.
#[path = "split_syntax_in_code_scans.rs"]
pub mod split_syntax_in_code_scans;

/// Inline module bodies,
/// declared item names and published imports of one text.
#[path = "split_module_exports_inline_modules_in_a_text.rs"]
pub mod split_module_exports_inline_modules_in_a_text;

/// Whether a re-export path stays inside the inline module bodies of one file.
#[path = "split_module_exports_whether_a_path_stays_inside_a_body.rs"]
pub mod split_module_exports_whether_a_path_stays_inside_a_body;

/// The characters a Rust path is written with,
/// name runs and the UTF-16 and byte position conversions.
#[path = "split_rust_path_tokens_characters.rs"]
pub mod split_rust_path_tokens_characters;

/// Which comment holds one place of a text,
/// where that comment ends and whether a star is a block comment margin.
#[path = "split_rust_path_tokens_comment_places.rs"]
pub mod split_rust_path_tokens_comment_places;

/// The entries of one `use` brace list,
/// with nested lists,
/// globs,
/// aliases and comment limits.
#[path = "split_rust_path_tokens_entries.rs"]
pub mod split_rust_path_tokens_entries;

/// The `crate::`,
/// `self::` and `super::` paths one text writes,
/// including each brace list entry as its own path.
#[path = "split_rust_path_tokens_paths_in_text.rs"]
pub mod split_rust_path_tokens_paths_in_text;

/// Split placement destination target folder keys and standing paths.
#[path = "split_placement_destinations_target_folder_rules.rs"]
pub mod split_placement_destinations_target_folder_rules;

/// Split placement destination index,
/// split rule and one-target lookup.
#[path = "split_placement_destinations_placement_index.rs"]
pub mod split_placement_destinations_placement_index;

/// Split placement destination row lookup in the placement order.
#[path = "split_placement_destinations_row_lookup.rs"]
pub mod split_placement_destinations_row_lookup;

/// Split placement destination reporting and crate folding.
#[path = "split_placement_destinations_reporting.rs"]
pub mod split_placement_destinations_reporting;

/// Split placement destination row and doubled-place fault checks.
#[path = "split_placement_destinations_faults.rs"]
pub mod split_placement_destinations_faults;

/// Public facade of the split placement destination rules.
#[path = "split_placement_destinations.rs"]
pub mod split_placement_destinations;

/// The line and path helpers the split printed manifest names readers share.
#[path = "split_printed_manifest_names_text_and_paths.rs"]
pub mod split_printed_manifest_names_text_and_paths;

/// The typed refusal of the split printed manifest names reading.
#[path = "split_printed_manifest_names_reading_error.rs"]
pub mod split_printed_manifest_names_reading_error;

/// The published-name list and module paths of the crate's source files.
#[path = "split_printed_manifest_names_published_names.rs"]
pub mod split_printed_manifest_names_published_names;

/// The code-region boundary,
/// signature,
/// parameter and call readers of byte tests.
#[path = "split_printed_manifest_names_byte_test_code_regions.rs"]
pub mod split_printed_manifest_names_byte_test_code_regions;

/// The byte-test declarations one source text holds.
#[path = "split_printed_manifest_names_byte_test_declarations.rs"]
pub mod split_printed_manifest_names_byte_test_declarations;

/// The narrow boundary to the existing crate-split placement modules.
#[path = "split_printed_manifest_names_placement.rs"]
pub mod split_printed_manifest_names_placement;

/// The lifted-library file filter of round eight.
#[path = "split_printed_manifest_names_round_eight_libraries.rs"]
pub mod split_printed_manifest_names_round_eight_libraries;

/// The byte-test reading of round eight and its printed clauses.
#[path = "split_printed_manifest_names_round_eight_byte_test_reading.rs"]
pub mod split_printed_manifest_names_round_eight_byte_test_reading;

/// The round eight line of the crate split.
#[path = "split_printed_manifest_names_round_eight.rs"]
pub mod split_printed_manifest_names_round_eight;

/// What:
///  The crate source walk record and shared names of the split's source readings.
/// Why:
///  Every source path,
///  standing,
///  subject and target folder reading shares them.
#[path = "split_rust_source_paths_sources.rs"]
pub mod split_rust_source_paths_sources;

/// What:
///  Source path names,
///  module chains and the crate each file belongs to.
/// Why:
///  Split readings name files by their path under `src` and follow declarations.
#[path = "split_rust_source_paths_paths.rs"]
pub mod split_rust_source_paths_paths;

/// What:
///  The modules standing in each source folder of the crate.
/// Why:
///  The split rule joins a module with placed modules in its own folder.
#[path = "split_rust_source_paths_standing.rs"]
pub mod split_rust_source_paths_standing;

/// What:
///  The files each source declares through `#[path]` and an index's `mod` lines.
/// Why:
///  Sidecar subjects and placement readings read declarations from source text.
#[path = "split_rust_source_paths_declarations.rs"]
pub mod split_rust_source_paths_declarations;

/// What:
///  Sidecar subjects and the test target roots the manifest names.
/// Why:
///  A sidecar follows its declaring file while a test target takes its own row.
#[path = "split_rust_source_paths_sidecar_subjects.rs"]
pub mod split_rust_source_paths_sidecar_subjects;

/// What:
///  Where each target folder of the plan's data stands after the move.
/// Why:
///  A row's folder name is compared at the shelf path or lifted spelled folder.
#[path = "split_rust_source_paths_target_folders.rs"]
pub mod split_rust_source_paths_target_folders;

/// What:
///  The tree facts and mover reading one placement is handed.
/// Why:
///  A placing combines the plan's data with the tree's own standing and subjects.
#[path = "split_rust_source_paths_placement_facts.rs"]
pub mod split_rust_source_paths_placement_facts;

/// What:
///  The public facade of the split rust source path modules.
/// Why:
///  One import reaches every reusable record and function this group ported.
#[path = "split_rust_source_paths.rs"]
pub mod split_rust_source_paths;

/// What:
///  The refusal of reading the placement data and its tree facts.
/// Why:
///  Callers branch on the TypeScript error name,
///  sentence,
///  code and path.
#[path = "split_placement_tree_error.rs"]
pub mod split_placement_tree_error;

/// What:
///  The planning placement rows and folder target strings readers.
/// Why:
///  The placement data reading keeps JavaScript entry order while it walks.
#[path = "split_placement_tree_placement_data_rows.rs"]
pub mod split_placement_tree_placement_data_rows;

/// What:
///  The walked tree facts one placement reading is handed.
/// Why:
///  Standing modules,
///  sidecar subjects and `#[path]` declarers come from one walk.
#[path = "split_placement_tree_tree_facts.rs"]
pub mod split_placement_tree_tree_facts;

/// What:
///  Each source folder's own files and its files with every folder below it.
/// Why:
///  A sidecar subject reads a folder's own files and an index split reads its descendants.
#[path = "split_placement_tree_files_of_each_folder.rs"]
pub mod split_placement_tree_files_of_each_folder;

/// What:
///  The plan's placement data joined with the tree facts and mover reading.
/// Why:
///  One call reads every map and fact a placement reading is handed.
#[path = "split_placement_tree_placement_data.rs"]
pub mod split_placement_tree_placement_data;

/// What:
///  The public facade of the split placement tree modules.
/// Why:
///  Follow-up placement rules import one module for the tree and data readings.
#[path = "split_placement_tree.rs"]
pub mod split_placement_tree;

/// The level the plan's path keys carry and the key spelling checks.
#[path = "split_file_placement_level.rs"]
pub mod split_file_placement_level;

/// The placement rule,
/// answer,
/// refusal and prepared folder file record.
#[path = "split_file_placement_types.rs"]
pub mod split_file_placement_types;

/// The folders the plan names as target folders.
#[path = "split_file_placement_target_folders.rs"]
pub mod split_file_placement_target_folders;

/// The mover's one rule for an old index or a sidecar.
#[path = "split_file_placement_mover_rule.rs"]
pub mod split_file_placement_mover_rule;

/// One file's placement over the plan's rows and the tree's facts.
#[path = "split_file_placement_placements.rs"]
pub mod split_file_placement_placements;

/// Public facade of the split file placement reading.
#[path = "split_file_placement.rs"]
pub mod split_file_placement;

/// The target folder paths the sidecar and old-index checks compare.
#[path = "split_sidecar_positions_target_folders.rs"]
pub mod split_sidecar_positions_target_folders;

/// The sidecar and old-index reading.
#[path = "split_sidecar_positions_leftovers.rs"]
pub mod split_sidecar_positions_leftovers;

/// The input source walk conversion for the tree facts readers.
#[path = "split_sidecar_positions_tree_sources.rs"]
pub mod split_sidecar_positions_tree_sources;

/// The round-seven refusal type and its wrapped errors.
#[path = "split_sidecar_positions_round_seven_error.rs"]
pub mod split_sidecar_positions_round_seven_error;

/// Round seven over the placement tree and placement reading.
#[path = "split_sidecar_positions_round_seven.rs"]
pub mod split_sidecar_positions_round_seven;

/// Public facade of the split sidecar positions group.
#[path = "split_sidecar_positions.rs"]
pub mod split_sidecar_positions;

/// What:
///  The crate order,
///  crate spelling,
///  program and order predicates and module path resolution.
/// Why:
///  Library use readings share these answers for crate names and module chains.
#[path = "split_library_code_uses_library_uses.rs"]
pub mod split_library_code_uses_library_uses;

/// What:
///  The paths one text writes by a split crate's own name.
/// Why:
///  A lifted library's file reaches another crate through its written crate name.
#[path = "split_library_code_uses_crate_names_in_a_text.rs"]
pub mod split_library_code_uses_crate_names_in_a_text;

/// What:
///  The use categories,
///  path beginnings,
///  labels and count readouts of the library code use reading.
/// Why:
///  Counted path records and their printed lines share one shape.
#[path = "split_library_code_uses_library_path_counts.rs"]
pub mod split_library_code_uses_library_path_counts;

/// What:
///  The counted paths of one program-crate file and one lifted library file.
/// Why:
///  Round five assigns each path its use from the file's own place.
#[path = "split_library_code_uses_library_file_uses.rs"]
pub mod split_library_code_uses_library_file_uses;

/// What:
///  The public facade of the split library code use modules.
/// Why:
///  One import reaches every reusable record and function this group ported.
#[path = "split_library_code_uses.rs"]
pub mod split_library_code_uses;

/// The library manifest path and tree-relative name helpers of the crate split.
/// Why:
///  Round thirteen and the manifest uses reading share these two path facts.
#[path = "split_dependency_uses_library_and_folder_readings.rs"]
pub mod split_dependency_uses_library_and_folder_readings;

/// The forbidden dependency entries of each standing lifted library's manifest.
/// Why:
///  Round five counts manifest entries that name the program or a below library.
#[path = "split_dependency_uses_library_manifest_uses.rs"]
pub mod split_dependency_uses_library_manifest_uses;

/// The crate each lifted library's own package holds as its files declare it.
/// Why:
///  Round five resolves lifted crate paths against these module chains and items.
#[path = "split_dependency_uses_lifted_crates.rs"]
pub mod split_dependency_uses_lifted_crates;

/// The public facade of the split dependency uses modules.
/// Why:
///  One import reaches every reusable record and function this group ported.
#[path = "split_dependency_uses.rs"]
pub mod split_dependency_uses;

/// The lifted libraries' own sources read with the shared crate-split readers.
#[path = "split_library_source_rounds_lifted_sources.rs"]
pub mod split_library_source_rounds_lifted_sources;

/// Counting the re-export lines one file writes outside its inline bodies.
#[path = "split_library_source_rounds_re_export_lines.rs"]
pub mod split_library_source_rounds_re_export_lines;

/// Round one:
/// the named step 2 changes read as item declarations.
#[path = "split_library_source_rounds_round_one.rs"]
pub mod split_library_source_rounds_round_one;

/// Round six:
/// re-export lines outside a mod.rs in crate and lifted packages.
#[path = "split_library_source_rounds_round_six.rs"]
pub mod split_library_source_rounds_round_six;

/// Round twelve:
/// the unbounded wait ledger in program and lifted packages.
#[path = "split_library_source_rounds_round_twelve.rs"]
pub mod split_library_source_rounds_round_twelve;

/// Public facade of the split library source rounds group.
#[path = "split_library_source_rounds.rs"]
pub mod split_library_source_rounds;

/// What:
///  The program package names a lifted package may not depend on.
/// Why:
///  Lifted package manifests and files are checked against names read from the
///  program's own manifest and the plan's folded list.
#[path = "split_package_contents_program_packages.rs"]
pub mod split_package_contents_program_packages;

/// What:
///  The page,
///  task file,
///  dependency checks and program path check of one lifted package.
/// Why:
///  Step ten of the crate split asks these package facts of every lift.
#[path = "split_package_contents_package_facts.rs"]
pub mod split_package_contents_package_facts;

/// What:
///  How many Rust sources one lifted library's package holds.
/// Why:
///  A lift that wrote no source of its own is not done.
#[path = "split_package_contents_package_source_count.rs"]
pub mod split_package_contents_package_source_count;

/// What:
///  One sentence for each lifted package fact that does not hold.
/// Why:
///  Round lines print every package fault in one stable order.
#[path = "split_package_contents_why_package_falls_short.rs"]
pub mod split_package_contents_why_package_falls_short;

/// What:
///  The public facade of the split package contents readers.
/// Why:
///  One import reaches every record and function this group ported.
#[path = "split_package_contents.rs"]
pub mod split_package_contents;

/// What:
///  The typed refusals of the program dependency lines and round thirteen readers.
/// Why:
///  Manifest,
///  placement and source refusals share one error channel.
#[path = "split_program_dependencies_error.rs"]
pub mod split_program_dependencies_error;

/// What:
///  The typed records the program dependency lines reading returns.
/// Why:
///  Follow-up bindings read lines,
///  files and counts through public records.
#[path = "split_program_dependencies_types.rs"]
pub mod split_program_dependencies_types;

/// What:
///  The crate path writers and lifted crate map reader.
/// Why:
///  Round thirteen asks one word-boundary path predicate for every crate.
#[path = "split_program_dependencies_crate_paths.rs"]
pub mod split_program_dependencies_crate_paths;

/// What:
///  The program files and the lifted libraries' files one placing gives.
/// Why:
///  Both sides of the split come from one placement and source walk.
#[path = "split_program_dependencies_two_sides.rs"]
pub mod split_program_dependencies_two_sides;

/// What:
///  The taken crate map and the manifest lines that must go.
/// Why:
///  Round thirteen reads which crates the libraries took from the files.
#[path = "split_program_dependencies_line_lists.rs"]
pub mod split_program_dependencies_line_lists;

/// What:
///  The dependency lines the program's manifest keeps or owes.
/// Why:
///  The manifest is read once for both questions round thirteen asks.
#[path = "split_program_dependencies_program_keeps.rs"]
pub mod split_program_dependencies_program_keeps;

/// What:
///  Round thirteen of the crate split.
/// Why:
///  Step eleven keeps the program crate's own sections and dependencies.
#[path = "split_program_dependencies_round_thirteen.rs"]
pub mod split_program_dependencies_round_thirteen;

/// What:
///  The public facade of the program dependency lines and round thirteen group.
/// Why:
///  One import reaches every record and function this group ported.
#[path = "split_program_dependencies.rs"]
pub mod split_program_dependencies;

/// What:
///  The refusals of reading a library's lifted paths and lift state.
/// Why:
///  Callers branch on the TypeScript class name and print one sentence.
#[path = "split_lifted_path_claims_error.rs"]
pub mod split_lifted_path_claims_error;

/// What:
///  The public records of a lifted library's path claims.
/// Why:
///  Follow-up rounds bind to these typed records.
#[path = "split_lifted_path_claims_types.rs"]
pub mod split_lifted_path_claims_types;

/// What:
///  The conversions into the existing tree facts and declarations readers.
/// Why:
///  One conversion serves every lifted path reading.
#[path = "split_lifted_path_claims_conversions.rs"]
pub mod split_lifted_path_claims_conversions;

/// What:
///  The target path,
///  sentence and missing-file shapes of a lifted file claim.
/// Why:
///  These pure shapes answer where a row puts a file and how a line speaks.
#[path = "split_lifted_path_claims_shapes.rs"]
pub mod split_lifted_path_claims_shapes;

/// What:
///  The sidecar path a library's package keeps beside its subject.
/// Why:
///  A sidecar the lift lost still has an expected path.
#[path = "split_lifted_path_claims_sidecars.rs"]
pub mod split_lifted_path_claims_sidecars;

/// What:
///  Every path a lifted library's files must stand at.
/// Why:
///  A lift compares its files with every row and declaration.
#[path = "split_lifted_path_claims_expected_files.rs"]
pub mod split_lifted_path_claims_expected_files;

/// What:
///  The paths one lift owes and the paths no file stands at.
/// Why:
///  Round eleven reads the paths a lift wrote.
#[path = "split_lifted_path_claims_owed.rs"]
pub mod split_lifted_path_claims_owed;

/// What:
///  The program manifest dependency check and program files naming a crate.
/// Why:
///  Both read one library's crate name out of the program's text.
#[path = "split_lifted_path_claims_manifest_names.rs"]
pub mod split_lifted_path_claims_manifest_names;

/// What:
///  Whether each lifted library has left the program crate.
/// Why:
///  Rounds 3,
///  9,
///  10 and 11 read one record per library.
#[path = "split_lifted_path_claims_readings.rs"]
pub mod split_lifted_path_claims_readings;

/// The public facade of the split lifted path claims group.
/// Why:
///  One import reaches every record and function this group ported.
#[path = "split_lifted_path_claims.rs"]
pub mod split_lifted_path_claims;

/// What:
///  The typed refusal of round five's reading of the crate split.
/// Why:
///  Callers read the TypeScript error class name,
///  sentence,
///  code and path through one channel.
#[path = "split_round_five_error.rs"]
pub mod split_round_five_error;

/// What:
///  The placed files and module lookups round five collects.
/// Why:
///  Crate relative paths resolve against these module chains and placements.
#[path = "split_round_five_known.rs"]
pub mod split_round_five_known;

/// What:
///  The counted paths of crate and lifted package library files.
/// Why:
///  Round five counts every path a library file writes.
#[path = "split_round_five_files.rs"]
pub mod split_round_five_files;

/// What:
///  The uses and forbidden entries round five finds.
/// Why:
///  The printed reason and verdict read one typed record.
#[path = "split_round_five_found.rs"]
pub mod split_round_five_found;

/// What:
///  The reason sentence and done verdict of round five.
/// Why:
///  Every count and first forbidden entry prints in one stable sentence.
#[path = "split_round_five_reason.rs"]
pub mod split_round_five_reason;

/// What:
///  Round five of the crate split.
/// Why:
///  Step five reads whether each library stands alone.
#[path = "split_round_five_reading.rs"]
pub mod split_round_five_reading;

/// What:
///  The public facade of the split round five group.
/// Why:
///  One import reaches round five,
///  its records and its refusal for follow-up bindings.
#[path = "split_round_five.rs"]
pub mod split_round_five;

/// What:
///  The typed refusals of rounds three,
///  nine,
///  ten and eleven.
/// Why:
///  Callers branch on the class name and print one captured sentence.
#[path = "split_file_and_library_readings_error.rs"]
pub mod split_file_and_library_readings_error;

/// What:
///  The lifted library reading fields the library sentences print.
/// Why:
///  Rounds ten and eleven share one conversion into the sentence record.
#[path = "split_file_and_library_readings_sentence_readings.rs"]
pub mod split_file_and_library_readings_sentence_readings;

/// What:
///  The package allow-list readings and shared clauses.
/// Why:
///  Rounds three and nine read the same standing packages and list paths.
#[path = "split_file_and_library_readings_layout_lists.rs"]
pub mod split_file_and_library_readings_layout_lists;

/// What:
///  Round three of the crate split.
/// Why:
///  Step three empties the file-loop allow lists.
#[path = "split_file_and_library_readings_round_three.rs"]
pub mod split_file_and_library_readings_round_three;

/// What:
///  Round nine of the crate split.
/// Why:
///  Step eight empties the folder-rule allow lists.
#[path = "split_file_and_library_readings_round_nine.rs"]
pub mod split_file_and_library_readings_round_nine;

/// What:
///  Round ten of the crate split.
/// Why:
///  Step nine lifts the test-folders library.
#[path = "split_file_and_library_readings_round_ten.rs"]
pub mod split_file_and_library_readings_round_ten;

/// What:
///  Round eleven of the crate split.
/// Why:
///  Step ten lifts every library the plan names.
#[path = "split_file_and_library_readings_round_eleven.rs"]
pub mod split_file_and_library_readings_round_eleven;

/// The public facade of the split file and library readings group.
/// Why:
///  Follow-up bindings import every round and record from one path.
#[path = "split_file_and_library_readings.rs"]
pub mod split_file_and_library_readings;

/// What:
///  The conversions between the shared reader records and the records the crate-split round readers take.
/// Why:
///  The command reads the crate's sources once and hands the same walk to all thirteen rounds.
#[path = "split_remaining_command_reading_types.rs"]
pub mod split_remaining_command_reading_types;

/// What:
///  The whole reading of the crate split's thirteen rounds from one tree.
/// Why:
///  The command and its summaries count against the plan's own order.
#[path = "split_remaining_command_reading.rs"]
pub mod split_remaining_command_reading;

/// What:
///  The printed line of one round reading and the summary of a run.
/// Why:
///  A reading of nothing is never printed as done.
#[path = "split_remaining_command_line.rs"]
pub mod split_remaining_command_line;

/// What:
///  The command line of the split remaining-rounds command.
/// Why:
///  Options parse with clap and keep the captured refusal sentences.
#[path = "split_remaining_command_arguments.rs"]
pub mod split_remaining_command_arguments;

/// What:
///  Running the split remaining-rounds command over one repository root.
/// Why:
///  The binary and fixture tests share one tested command core.
#[path = "split_remaining_command_run.rs"]
pub mod split_remaining_command_run;

/// The public facade of the split remaining-rounds command group.
/// Why:
///  Follow-up bindings import the command,
///  its reading and its records from one path.
#[path = "split_remaining_command.rs"]
pub mod split_remaining_command;
