//! What:
//!  Internal implementation library for the native unified linter.
//! Why:
//!  The executable and its verification drivers must exercise the same implementation.
//! This is not a supported public linter API.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Internal implementation entry imported by the executable and tests.
//! ```

/// What:
///  The configuration-value merge module,
///  visible to artifact and fuzz consumers.
/// Why:
///  Verification must exercise the exact implementation rather than a copied model.
/// Its visibility is internal integration plumbing,
///  not a stable user-facing library contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as configMerge from './config-merge';
/// ```
#[doc(hidden)]
pub mod config_merge;

/// Accepted command grammar with native path values.
#[doc(hidden)]
pub mod cli_options;
/// The diagnostic code the closure check reports,
///  exported so the executable's black-box tests need not repeat the string.
#[doc(hidden)]
pub use closure_findings::RULE as CLOSURE_RULE;

/// The lockfile name and table header the stale-binary hint measures,
///  exported for the executable's black-box tests.
#[doc(hidden)]
pub use config_pin::{
    LOCK_NAME,
    TOOL_TABLE,
};

/// The diagnostic codes the executable's black-box tests assert,
///  exported so they need not repeat the strings.
#[doc(hidden)]
pub use directive_findings::{
    NON_SUPPRESSIBLE,
    UNUSED,
};

/// The `cargo` processes of the closure check.
mod closure_cargo;
/// The offline dependency probe of the closure check:
///  whether every platform's dependencies are already in the cargo cache.
mod closure_cargo_dependencies;
/// The offline check that the Dylint driver exists or can be built from the cargo cache.
mod closure_driver;
/// Where this machine keeps its Dylint driver,
///  and what it reports about the driver and the cargo cache.
mod closure_driver_probe;
/// Mapping of compiler reports to findings with the configured severity.
mod closure_findings;
/// The lockfile a git answer is measured against.
mod closure_lockfile;
/// The per-package prerequisite manifest of the closure check.
mod closure_manifest;
/// What a failed offline cargo answer says,
///  and the messages the dependency probe makes of it.
mod closure_offline_answer;
/// Grouping of the files that select the closure check by owning package.
mod closure_packages;
/// Machine prerequisite checks of the closure check.
mod closure_probe;
/// The libghostty offline inputs that the terminal's fetch task prepared.
mod closure_probe_ghostty;
/// The prerequisites that prepare a build:
///  the IDE artifacts and the Android cross-compilation.
mod closure_probe_platform;
/// Cargo's JSON records read into closure-check reports.
mod closure_report;
/// The closure check as a step of a lint run.
mod closure_step;
/// One package's outcome of the closure check,
///  with the skip and failure words it carries.
mod closure_step_package;
/// Internal data-shape checks,
///  including duplicate decoded keys.
mod config_data;
/// Internal typed configuration errors shared by the executable and verification drivers.
#[doc(hidden)]
pub mod config_error;
/// Internal nearest-file and explicit configuration discovery.
#[doc(hidden)]
pub mod config_lookup;
/// Internal compiled file-pattern matching and effective rule settings.
#[doc(hidden)]
pub mod config_match;
/// Internal measurement of the repository-pinned tool version behind the stale-binary hint.
mod config_pin;
/// Internal ordered JSONC configuration parser.
#[doc(hidden)]
pub mod configuration;
/// Internal fixed-registry rule-option validation.
mod configuration_rules;
/// The work counts the crate's cost controls read,
///  carried by a test build alone.
#[cfg(test)]
mod counted_work;
/// Internal typed JSONL findings shared by rule execution and processor mapping.
#[doc(hidden)]
pub mod diagnostic;
/// Inline disable directives:
///  the filter that suppresses covered findings and reports broken or unused directives.
mod directive_apply;
/// Findings about directives themselves,
///  with stable identifiers.
mod directive_findings;
/// Unused-directive reporting settings shared by the command line and file plans.
#[doc(hidden)]
pub mod directive_options;
/// The directive comment grammar.
mod directive_parse;
/// Active directives and the findings about the broken ones.
mod directive_resolve;
/// Candidate comments found by a real Rust or Markdown parse.
mod directive_scan;
/// Internal all-or-nothing grouped source edits.
#[doc(hidden)]
pub mod edits;
/// Native source-file discovery with explicit ignore and failure boundaries.
#[doc(hidden)]
pub mod file_discovery;
/// Bounded cycle-aware fixpoint execution over exact source snapshots.
#[doc(hidden)]
pub mod fix_loop;
/// The line a gitignore pattern is compiled as,
///  for every consumer of the gitignore matcher.
#[doc(hidden)]
pub mod gitignore_pattern;
/// One line of a layout rule's allow list:
///  the shape it reads as and the words that spell it.
mod layout_allow_entries;
/// The words that spell each shape of a line,
///  and the reading of an arrow a name holding a space sets off with whitespace.
mod layout_allow_entries_arrows;
/// The package folder a list is read against,
///  with the longest name it holds and whether a folder holds a module file.
mod layout_allow_entries_package_folder;
/// The notes a message writes when a line or a folder name holds a character a reader cannot see.
mod layout_allow_entries_unseen_character_notes;
/// The findings a layout rule tolerates today,
///  read from the file its `allow` option names.
mod layout_allow_list;
/// The reading of a dead line one edit would leave,
///  and the words and runs that reading is built from.
mod layout_allow_list_dead_entry_edits;
/// The findings for the allow-list entries that tolerate nothing.
mod layout_allow_list_dead_entry_findings;
/// The sentences a dead line earns:
///  the file name advice and the characters a repair takes out.
mod layout_allow_list_dead_entry_messages;
/// Reading one allow-list file,
///  under the byte cap its reader accepts.
mod layout_allow_list_reading;
/// Where a Cargo package's code starts:
///  its library root and executable roots.
mod layout_crate_roots;
/// The file rule:
///  no loops between the files of a folder,
///  and a top doc that lists them in dependency order.
mod layout_file_order;
/// The uses between a folder's files,
///  with the reference that proves each,
///  and the loops those uses make.
mod layout_file_order_file_loops;
/// What the allow list tolerates of a folder's file uses,
///  and the uses a tolerated loop holds.
mod layout_file_order_tolerated_uses;
/// The findings about how a folder's top doc lists its files.
mod layout_file_order_top_doc_list;
/// The shape of a finding of a layout rule.
mod layout_finding;
/// The files of each folder,
///  its index file,
///  and the code check of index files and executable roots.
mod layout_folder_index_files;
/// The folder rule:
///  `uses` links that match the folders the code uses,
///  and no loop between folders.
mod layout_folder_links;
/// The findings about the links of one folder,
///  its glob re-exports,
///  and the source folders below a `uses` folder.
mod layout_folder_links_entries;
/// The loops each source folder and each entry of a group sits in,
///  and the searches over the uses that answer it.
mod layout_folder_links_loops;
/// The loop a group's own file closes,
///  and the uses that sit inside it.
mod layout_folder_links_own_file_loops;
/// What the allow list tolerates of a package's folder uses,
///  and the uses a tolerated loop holds.
mod layout_folder_links_tolerated_uses;
/// The folders each folder uses with a proving reference,
///  and loops among folders or entries.
mod layout_folder_uses;
/// Which folders are groups,
///  and the entry each folder belongs to.
mod layout_group_entries;
/// Group folders:
///  a folder that holds child folders is a shelf,
///  never linked or named by a folder,
///  and its entries form no loop.
mod layout_group_folders;
/// The `uses` summary of a group folder.
mod layout_group_summary_links;
/// What an index file (`mod.rs`,
///  or a crate root that is a folder's index) holds besides the index.
mod layout_index_file_items;
/// The bounded,
/// one-read line spans a layout finding points at.
mod layout_line_spans;
/// The `uses` folder of one source folder,
///  entry by entry.
mod layout_link_entries;
/// Loops in a directed graph.
mod layout_loops;
/// The module tree of a package,
///  built by following `mod` lines.
mod layout_module_tree;
/// Uses of one module by another,
///  with a proving reference.
mod layout_module_uses;
/// Module paths resolved through the module tree.
mod layout_path_resolution;
/// The module paths a file's code names.
mod layout_reference_paths;
/// The `mod` lines and references of one module body.
mod layout_source_facts;
/// The two layout rules as a step of a lint run.
mod layout_step;
/// The diagnostics and `--debug` notes a layout rule's findings become,
///  and the failure a list that cannot be read turns into.
mod layout_step_diagnostics;
/// Which packages a layout run checks,
///  the severity each rule was selected with,
///  and the allow list each of them names.
mod layout_step_packages;
/// The names of a package that no allow-list line could hold,
///  with the reason each cannot be written.
mod layout_step_unlistable_names;
/// The file list in a folder's top doc.
mod layout_top_doc;
/// Which characters print as nothing a reader can see,
///  so every message spells them.
mod layout_unseen_characters;
/// Prose fix boundary that must not create new Markdown block syntax.
mod markdown_block_start;
/// Byte-addressed prose break points and abbreviation exclusions.
mod markdown_break_points;
/// Internal code-fence normalization.
#[doc(hidden)]
pub mod markdown_code;
/// Copyable prompt-only shell examples with byte-preserving grouped fixes.
#[doc(hidden)]
pub mod markdown_commands;
/// Used and unique reference definitions with localized removal fixes.
#[doc(hidden)]
pub mod markdown_definitions;
/// Selected Markdown rules over one shared parse,
///  in registry order.
#[doc(hidden)]
pub mod markdown_dispatch;
/// Duplicate headings scoped by their textual ancestor path.
#[doc(hidden)]
pub mod markdown_duplicate_headings;
/// Shared Markdown diagnostic construction.
mod markdown_finding;
/// Fragment joins that put a word the old hard wrap cut back with its clause.
mod markdown_fragment_joins;
/// Internal report-only heading checks.
#[doc(hidden)]
pub mod markdown_headings;
/// Repository `.lfsconfig` endpoint declarations.
#[doc(hidden)]
pub mod markdown_lfs_config;
/// Repository discovery and per-file LFS target resolution.
#[doc(hidden)]
pub mod markdown_lfs_context;
/// Every image destination a Markdown file writes,
///  in the forms a reader sees as an image.
mod markdown_lfs_destinations;
/// The single LFS endpoint normalizer.
#[doc(hidden)]
pub mod markdown_lfs_endpoint;
/// HTML start tags of one Markdown fragment,
///  with each attribute value's own byte range.
mod markdown_lfs_html_tags;
/// Object URLs for images whose target is LFS-tracked.
#[doc(hidden)]
pub mod markdown_lfs_image_url;
/// Pointer and content object ids.
mod markdown_lfs_oid;
/// Gitignore-syntax matching for tracked paths and rule exclusions.
#[doc(hidden)]
pub mod markdown_lfs_patterns;
/// SHA-256 of smudged file bytes.
mod markdown_lfs_sha256;
/// The URLs of one HTML `srcset` value,
///  each with its own byte range.
mod markdown_lfs_srcset;
/// Lexical classification of image destinations.
mod markdown_lfs_target;
/// The kinds of line break that decide whether the class at no boundary reports.
mod markdown_line_break_kinds;
/// Internal link normalization checks.
#[doc(hidden)]
pub mod markdown_links;
/// Report non-closing fence delimiters inside larger code blocks.
mod markdown_non_closing_fence_delimiter;
/// One paragraph's inline nodes folded once into the byte ranges its words stand in.
mod markdown_paragraph_prose;
/// Measured incumbent lexical-boundary conformance fixtures.
#[cfg(test)]
mod markdown_parity_tests;
/// Owned Markdown line and UTF-16 position indexes.
mod markdown_positions;
/// Paragraph/container ancestry for prose line-break fixes.
mod markdown_prose_context;
/// Detect horizontal whitespace that only indents ordinary root paragraphs.
mod markdown_prose_indent;
/// Heading punctuation checks with complete source escape/entity edits.
#[doc(hidden)]
pub mod markdown_punctuation;
/// Typed Markdown rule selection from validated merged JSONC.
#[doc(hidden)]
pub mod markdown_rule_settings;
/// Prose line breaks that replace their separating space,
/// with token,
///  delimiter and block guards.
#[doc(hidden)]
pub mod markdown_semantic_breaks;
/// A line break at no prose break point that a join can repair,
///  reported as a class of its own.
#[doc(hidden)]
pub mod markdown_semantic_breaks_at_no_boundary;
/// Internal native Markdown/MDX parser interface.
#[doc(hidden)]
pub mod markdown_source;
/// Bounded ancestor and descendant walks over one parsed document,
///  beside the parse whose fields they read.
mod markdown_source_walk;
/// Pipe-table reporting.
#[doc(hidden)]
pub mod markdown_tables;
/// Validated arena traversal lists built by the source adapter's walk.
mod markdown_traversal;
/// The whitespace set of JavaScript trim,
/// shared by the LFS rules.
mod markdown_trim_space;
/// Native literal and glob command-input expansion.
#[doc(hidden)]
pub mod path_inputs;
/// Input-expansion consumer controls.
#[cfg(test)]
mod path_inputs_tests;
/// Internal finalization of matched partial rule settings.
mod resolved_rules;
/// Host rules plus always-on processors for one source snapshot.
#[doc(hidden)]
pub mod run_check;
/// The `shell/` rules over one extracted workflow step.
mod run_check_shell;
/// Mode selection and the complete lint invocation with injected environment.
#[doc(hidden)]
pub mod run_command;
/// The in-process entry:
///  fix one in-memory source under an in-memory configuration with the executable's own code.
pub mod run_embedded;
/// Core processing-failure and refused-fix findings.
#[doc(hidden)]
pub mod run_failure;
/// Per-file read,
///  bounded fix loop and atomic rewrite.
#[doc(hidden)]
pub mod run_file;
/// Output controls,
///  debug notes and semantic-engine creation shared by every lint mode.
#[doc(hidden)]
pub mod run_finish;
/// Strict JSON rendering of an effective configuration.
#[doc(hidden)]
pub mod run_json;
/// Per-run sharing of LFS repository facts.
#[doc(hidden)]
pub mod run_lfs;
/// Rule listing,
///  starter configuration and effective-configuration printing.
#[doc(hidden)]
pub mod run_modes;
/// The table of every shipped rule and its capabilities.
mod run_modes_rule_table;
/// JSONL routing,
///  stdin-fix source output and exit-status accounting.
#[doc(hidden)]
pub mod run_output;
/// Absolute,
///  display and configuration-relative names,
///  and language by extension.
#[doc(hidden)]
pub mod run_paths;
/// Memoized configuration lookup and per-file plans.
#[doc(hidden)]
pub mod run_plan;
/// Real arguments,
///  streams and exit status.
#[doc(hidden)]
pub mod run_process;
/// Linting one in-memory source for both standard-input mode and the embedding entry.
mod run_source;
/// Standard-input linting and fixing.
mod run_stdin;
/// Bounded worker threads with per-file panic containment.
#[doc(hidden)]
pub mod run_workers;
/// Atomic replacement that keeps permission bits.
#[doc(hidden)]
pub mod run_write;
/// Syntax-only Rust execution without initializing a Cargo workspace.
#[doc(hidden)]
pub mod rust_dispatch;
/// Declaration-site checks used by the full semantic explicit-types rule.
#[cfg(feature = "semantic")]
#[doc(hidden)]
pub mod rust_explicit_declarations;
/// Generic argument checking by actual declaration identity.
#[cfg(feature = "semantic")]
mod rust_explicit_generics;
/// Written inference-hole validation against resolved types.
#[cfg(feature = "semantic")]
mod rust_explicit_inference;
/// Full explicit-type policy over a registered semantic parse.
#[cfg(feature = "semantic")]
#[doc(hidden)]
pub mod rust_explicit_types;
/// Invocation-level Rust dispatch and lazy workspace caching.
#[cfg(feature = "semantic")]
#[doc(hidden)]
pub mod rust_file_engine;
/// The same router in a build without the `semantic` feature.
#[cfg(not(feature = "semantic"))]
#[doc(hidden)]
#[path = "rust_file_engine_syntax.rs"]
pub mod rust_file_engine;
/// Generic parameter ownership and argument-spelling helpers.
#[cfg(feature = "semantic")]
mod rust_generic_arguments;
/// Semantic disambiguation of type-shaped generic constant placeholders.
#[cfg(feature = "semantic")]
mod rust_inferred_constants;
/// Cargo-manifest facts that need no compiler front end.
#[doc(hidden)]
pub mod rust_manifest;
/// Typed Rust rule selection from validated merged JSONC.
#[doc(hidden)]
pub mod rust_rule_settings;
/// Internal fixed Rust rule implementations.
#[doc(hidden)]
pub mod rust_rules;
/// Typed semantic workspace and query failures.
#[doc(hidden)]
pub mod rust_semantic_error;
/// Production session for selected-file analysis and exact source overlays.
#[cfg(feature = "semantic")]
#[doc(hidden)]
pub mod rust_semantic_session;
/// Internal shared Rust parse and code-line indexing.
#[doc(hidden)]
pub mod rust_source;
/// Internal syntax-only requirement that unit tests live in sidecar files.
#[doc(hidden)]
pub mod rust_tests_in_sidecars;
/// Read-only compiler and installed rust-src discovery.
#[cfg(feature = "semantic")]
#[doc(hidden)]
pub mod rust_toolchain;
/// Internal source-anchored explicit-type findings and semantic coverage errors.
#[cfg(feature = "semantic")]
mod rust_type_diagnostic;
/// Fixed Cargo workspace preparation and generated-input error handling.
#[cfg(feature = "semantic")]
#[doc(hidden)]
pub mod rust_workspace;

/// The shell dialects,
///  the constructs the workflow rules ban and the reading of a `shell:` value.
#[doc(hidden)]
pub mod shell_dialect;
/// Typed selection of the `shell/` rules from validated merged JSONC.
#[doc(hidden)]
pub mod shell_rule_settings;
/// The `shell/` rules over one extracted run body.
#[doc(hidden)]
pub mod shell_rules;
/// The scan that finds banned constructs in one shell run body.
#[doc(hidden)]
pub mod shell_scan;
/// The `cmd.exe` scanner.
mod shell_scan_cmd;
/// The POSIX-family and fish scanner.
mod shell_scan_posix;
/// The state a POSIX-family or fish scan keeps,
///  and the movement its steps share.
mod shell_scan_posix_state;
/// The PowerShell scanner.
mod shell_scan_powershell;

/// Line reading for the workflow walk.
mod workflow_lines;
/// The records the workflow walk returns.
mod workflow_model;
/// Reading the values of `run:` and `shell:` keys.
mod workflow_run;
/// The meaning of a key at a path in a workflow or composite action.
mod workflow_shape;
/// The structural walk that finds every step of a workflow or composite action.
mod workflow_walk;
/// The keys and sequence items one workflow walk keeps open,
///  and how a line moves that stack.
mod workflow_walk_frames;

/// Disposable native filesystem helpers used only by tests.
#[cfg(test)]
mod test_fs;

/// A deadline that turns a probe that never finishes into a failing test.
#[cfg(test)]
mod test_deadline;

/// Compiles the stub `cargo` that the closure-check tests run instead of the real one.
#[cfg(test)]
mod closure_stub_support;

/// Shared orchestration fixtures:
///  disposable trees,
///  parsed command lines and JSONL decoding.
#[cfg(test)]
mod run_test_support;

/// End-to-end controls for the shell rules over workflows and composite actions.
#[cfg(test)]
mod run_workflow_tests;

/// End-to-end directive controls through real rules,
///  processors,
///  the semantic engine,
///  the fix loop and the command.
#[cfg(test)]
mod run_directive_tests;

/// Full semantic annotation controls,
///  including source-overlay cache changes.
#[cfg(test)]
#[cfg(feature = "semantic")]
mod rust_explicit_types_tests;
/// Disposable Cargo-backed contexts for the semantic rule's conformance suite.
#[cfg(test)]
#[cfg(feature = "semantic")]
mod rust_semantic_test_support;

/// Production Cargo discovery,
///  generated-source and failure boundary controls.
#[cfg(test)]
#[cfg(feature = "semantic")]
mod rust_workspace_tests;

/// Shared consumer-level regressions for the initial Markdown rule ports.
#[cfg(test)]
mod markdown_basic_tests;

/// Deep embedded-source extraction and original-host projection seam.
#[doc(hidden)]
pub mod processors;
/// Syntax checking that excludes processor-generated scaffolding.
mod processors_check;
/// Authored native Rustdoc discovery and prefix preservation.
mod processors_docs;
/// Native Markdown/MDX Rust-fence discovery.
mod processors_fences;
/// Exact physical-line copying shared by processor adapters.
mod processors_lines;
/// Immutable processor source and mapping records.
mod processors_model;
/// Hidden-line and synthetic-main doctest preparation.
mod processors_prepare;
/// Atomic grouped fixes with native container re-extraction.
mod processors_projection;
/// Byte-safe processor group validation and source reconstruction.
mod processors_rewrite;
/// Composed authored positions and original-host column conventions.
mod processors_spans;
/// Virtual shell files for the steps of a workflow or composite action.
mod processors_workflow;

/// Controls that the package task file passes bare nextest filters to the container runner.
#[cfg(test)]
mod task_file_tests;

/// Registers the unit-test scratch root,
/// placed in the build directory instead of `/tmp`.
#[cfg(test)]
mod test_scratch;

/// Disposable Cargo packages and tree builders for the layout tests.
#[cfg(test)]
mod layout_test_support;
