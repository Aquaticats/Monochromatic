//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  The path of the global Git configuration file every fixture Git reads.
///  `pub mod` compiles the file of the same name and lets the test targets of this crate name it.
/// Why:
///  The fixtures of this crate's library and of its test targets share that one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as fixtureGlobalGitConfiguration from './fixture_global_git_configuration';
/// ```
pub mod fixture_global_git_configuration;

/// Declares the module list in `module_list_of_container_images_and_test_base_builds.rs`.
mod module_list_of_container_images_and_test_base_builds;
/// Re-exports every public module declared in `module_list_of_container_images_and_test_base_builds.rs` under its crate root name.
pub use module_list_of_container_images_and_test_base_builds::*;

/// Declares the module list in `module_list_of_guest_machine_scripts_and_source_groups.rs`.
mod module_list_of_guest_machine_scripts_and_source_groups;
/// Re-exports every public module declared in `module_list_of_guest_machine_scripts_and_source_groups.rs` under its crate root name.
pub use module_list_of_guest_machine_scripts_and_source_groups::*;

/// Declares the module list in `module_list_of_release_fuzz_install_and_support_checks.rs`.
mod module_list_of_release_fuzz_install_and_support_checks;
/// Re-exports every public module declared in `module_list_of_release_fuzz_install_and_support_checks.rs` under its crate root name.
pub use module_list_of_release_fuzz_install_and_support_checks::*;

/// Declares the module list in `module_list_of_source_move_allow_visibility_and_sweeps.rs`.
mod module_list_of_source_move_allow_visibility_and_sweeps;
/// Re-exports every public module declared in `module_list_of_source_move_allow_visibility_and_sweeps.rs` under its crate root name.
pub use module_list_of_source_move_allow_visibility_and_sweeps::*;

/// Declares the module list in `module_list_of_source_move_models_paths_and_applications.rs`.
mod module_list_of_source_move_models_paths_and_applications;
/// Re-exports every public module declared in `module_list_of_source_move_models_paths_and_applications.rs` under its crate root name.
pub use module_list_of_source_move_models_paths_and_applications::*;

/// Declares the module list in `module_list_of_source_placement_and_module_indexes.rs`.
mod module_list_of_source_placement_and_module_indexes;
/// Re-exports every public module declared in `module_list_of_source_placement_and_module_indexes.rs` under its crate root name.
pub use module_list_of_source_placement_and_module_indexes::*;

/// Declares the module list in `module_list_of_the_gate_proof_verdict_manifest_and_checks.rs`.
mod module_list_of_the_gate_proof_verdict_manifest_and_checks;
/// Re-exports every public module declared in `module_list_of_the_gate_proof_verdict_manifest_and_checks.rs` under its crate root name.
pub use module_list_of_the_gate_proof_verdict_manifest_and_checks::*;

/// Declares the module list in `module_list_of_the_remote_machines_and_verdicts.rs`.
mod module_list_of_the_remote_machines_and_verdicts;
/// Re-exports every public module declared in `module_list_of_the_remote_machines_and_verdicts.rs` under its crate root name.
pub use module_list_of_the_remote_machines_and_verdicts::*;

/// Declares the module list in `module_list_of_the_split_round_readers.rs`.
mod module_list_of_the_split_round_readers;
/// Re-exports every public module declared in `module_list_of_the_split_round_readers.rs` under its crate root name.
pub use module_list_of_the_split_round_readers::*;

/// Replay the Git container captures on the shared engine's argument and CPU limits.
#[cfg(test)]
mod container_image_limits_tests;

/// Check the shared filesystem probes against the Git test fixtures.
#[cfg(test)]
mod container_image_disk_weight_tests;

/// Container limit extraction and comparison for gate proof records.
pub(crate) mod gate_proof_limits;

/// Gate evidence JSON record reading and passed record shape.
pub(crate) mod gate_proof_records;

/// Gate evidence directory listing and accepted evidence decision.
pub(crate) mod gate_proof_evidence;

/// Deserializing JSON text into the ordered value with serde's streaming visitor.
mod gate_profile_ordered_json_reading;

/// What:
///  The one definition of the error types that hold only a sentence.
/// Why:
///  The gate,
///  rented-machine and source-move readers of this package and of `cli.e2e`
///  report a class name beside one refusal sentence in the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Refusal extends Error { override name = 'Refusal'; }
/// ```
mod message_only_error;

/// What:
///  ECMAScript whitespace,
///  number parsing and number text helpers used by the gate readers.
/// Why:
///  Captured TypeScript output follows JavaScript text and number rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // text.trim(); Number(word); Number.isSafeInteger(value); String(number);
/// ```
pub mod rented_options_javascript_text;

/// What:
///  Unit controls for JavaScript text rules,
///  extra option branches and memory filtering.
/// Why:
///  These branches are exercised directly where the recorded corpus has no case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // direct assertions over the pure rented gate helpers
/// ```
#[cfg(test)]
#[path = "rented_options_tests.rs"]
mod rented_options_tests;

/// What:
///  Path resolution and path text helpers shared by the fuzz plan modules.
/// Why:
///  Executable discovery and symlink copying must spell paths as Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { resolve } from 'node:path';
/// ```
mod fuzz_options_paths;

/// What:
///  The ECMAScript string-to-number conversion for the per-target seconds option.
/// Why:
///  The TypeScript parser accepts hexadecimal,
///  exponent and whitespace spellings through `Number`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Number(text);
/// ```
mod fuzz_options_javascript_number;

/// What:
///  Recursive file,
///  directory and verbatim-symlink copying for the fuzz build context.
/// Why:
///  The input copy preserves relative links and file modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { cp } from 'node:fs/promises';
/// ```
mod fuzz_options_copy_entry;

/// Path,
/// key and shelf helpers of the placement row reader.
pub(crate) mod crate_loop_placement_rows_helpers;

/// What:
///  Bounded reads of one child's captured output pipe.
/// Why:
///  A command or container client stops reading at its capture limit.
pub(crate) mod gate_child_captured_stream;

/// What:
///  Stopping a bounded program's process group and reaping its child.
/// Why:
///  A deadline or overflow ends every helper the client started.
pub(crate) mod gate_child_process_group;

/// What:
///  Gate task options,
///  limits and test filter parsed as the TypeScript entry point reads them.
/// Why:
///  The assembled pair starts only after the options are validated.
mod gate_live_wrapper_arguments;

/// What:
///  The evidence directory and shared container bounds of one live gate run.
/// Why:
///  The run manifest,
///  containers and cleanup all name the same evidence path.
mod gate_live_wrapper_evidence;

/// What:
///  The gate test image context,
///  build,
///  inspection and replaced image cleanup.
/// Why:
///  The live run keeps the TypeScript image step order over the shared base layer.
mod gate_live_wrapper_image;

/// What:
///  The full assembled live gate run from startup through passed evidence.
/// Why:
///  The wrapper pair operation drives one complete test-native-container flow.
mod gate_live_wrapper_run_pair;

/// Shared readers and scratch folders for the gate checks fixture tests.
#[cfg(test)]
pub(crate) mod gate_checks_fixture_support;

/// Scripted test base command layers for the captured test base controls.
#[cfg(test)]
pub(crate) mod gate_checks_test_base_fixture_support;

/// Disposable repository mirrors and assertions for the test base controls.
#[cfg(test)]
pub(crate) mod gate_checks_test_base_mirror_support;

/// What:
///  The public inputs of one live gate checks pair run.
/// Why:
///  The pair contract carries checked limits,
///  run containers,
///  manifest,
///  toolchain,
///  image,
///  filter and hooks as one typed record.
pub(crate) mod gate_live_pair_inputs;

/// What:
///  The production naming adapter of the live gate pair.
/// Why:
///  The container runner consumes sibling container names and lines through its hook.
pub(crate) mod gate_live_pair_naming;

/// What:
///  The production memory meter adapter of the live gate pair.
/// Why:
///  The container runner consumes the sibling memory watch through its hook.
pub(crate) mod gate_live_pair_memory;

/// What:
///  The check layer implementation over actual gate container runs.
/// Why:
///  The pair runner supervises the suite and Clippy containers and records Started IDs.
pub(crate) mod gate_live_pair_layers;
