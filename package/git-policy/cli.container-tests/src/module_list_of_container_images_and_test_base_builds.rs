//! What:
//!  Declares the container image records and the test base image and snapshot builds.
//! Why:
//!  Every image and test base build module is declared here with its path beside this file.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_container_images_and_test_base_builds";
//! ```

/// SHA-256 digest helper for image tags and fixture checks.
#[path = "container_image_sha256.rs"]
pub mod container_image_sha256;

/// Repository names,
/// build-argument names and exported host paths of the test base images.
#[path = "container_image_base_image_constants.rs"]
pub mod container_image_base_image_constants;

/// Locked Rust toolchain parsing and content-addressed image tags.
#[path = "container_image_base_image.rs"]
pub mod container_image_base_image;

/// Naming rules for resolved base image references and fuzz Containerfiles.
#[path = "container_image_base_image_names.rs"]
pub mod container_image_base_image_names;

/// Release-gate container limits and complete argument arrays.
#[path = "container_image_gate_limits.rs"]
pub mod container_image_gate_limits;

/// Generated test Containerfile text.
/// Layered-build lines and wrapper snapshot constants.
#[path = "container_image_containerfile.rs"]
pub mod container_image_containerfile;

/// Repository settings-file name lookup for the gate image.
#[path = "container_image_settings_file.rs"]
pub mod container_image_settings_file;

/// What:
///  Finds the shared `pacman` mirror-retry wrapper writer and builds the mount one derived base build carries.
/// Why:
///  The wrapper belongs to `package/test-harness/core-matrix`,
///  so every derived base build asks that owner's program for the file instead of copying its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts --directory <context>
/// ```
#[path = "pacman_mirror_retry_wrapper_mount.rs"]
pub mod pacman_mirror_retry_wrapper_mount;

/// What:
///  The typed errors of the base image command group with their captured class names.
/// Why:
///  Callers branch on a deadline ending while tests compare the exact name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError, CommandStoppedAtItsDeadlineError } from './native-verification-process.ts';
/// ```
#[path = "base_image_command_error.rs"]
pub mod base_image_command_error;

/// What:
///  One command run through the shared program watch library with optional capture and deadline.
/// Why:
///  Every Podman query and build of the base image group runs through one process path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
#[path = "base_image_command_process.rs"]
pub mod base_image_command_process;

/// What:
///  Host CachyOS image resolution by glibc loader report with injectable inputs.
/// Why:
///  No shared Rust resolver exists yet,
///  and the fuzz base image and base lookup need one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveBaseImage } from '@monochromatic-dev/test-harness-core-matrix/ts/cachyos-image.ts';
/// ```
#[path = "base_image_command_resolver.rs"]
pub mod base_image_command_resolver;

/// What:
///  Local image lookup,
///  the CachyOS pull and the shared container limit arguments.
/// Why:
///  This is the store part of `native-test-base-the-base-image.ts` and its reuse by the gate base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { localImageIds, pullCachyosLatest } from './native-test-base-the-base-image.ts';
/// ```
#[path = "base_image_command_store.rs"]
pub mod base_image_command_store;

/// What:
///  Locked toolchain reading,
///  derived image builds and the gate and end-to-end lookups.
/// Why:
///  This is the build part of `native-test-base.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureTestBase, ensureEndToEndBase } from './native-test-base.ts';
/// ```
#[path = "base_image_command_derived.rs"]
pub mod base_image_command_derived;

/// What:
///  Re-exports the reusable records and functions of the base image command group.
/// Why:
///  Callers import one facade while the implementation stays in two sibling files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureTestBase, ensureEndToEndBase } from './native-test-base.ts';
/// ```
#[path = "base_image_command.rs"]
pub mod base_image_command;

/// What:
///  The fuzz sidecars' base image resolution and pull under measured deadlines.
/// Why:
///  This is the runtime behavior of `native-fuzz-base-image.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fuzzBaseImage } from './native-fuzz-base-image.ts';
/// ```
#[path = "base_image_command_fuzz.rs"]
pub mod base_image_command_fuzz;

/// What:
///  Clap grammars and limit validation for the base image CLI commands.
/// Why:
///  Option parsing and refusal sentences stay one implementation for both commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseContainerLimitOptions } from './container-limits.ts';
/// ```
#[path = "base_image_command_cli_arguments.rs"]
pub mod base_image_command_cli_arguments;

/// What:
///  The `build-git-test-image` command body and evidence record.
/// Why:
///  The runnable base-test-image CLI wraps this reusable body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // build-git-test-image.ts body
/// ```
#[path = "base_image_command_build_test_image.rs"]
pub mod base_image_command_build_test_image;

/// What:
///  The `native-test-base-download-control` command body.
/// Why:
///  The runnable download control CLI wraps this reusable body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-test-base-download-control.ts body
/// ```
#[path = "base_image_command_download_control.rs"]
pub mod base_image_command_download_control;

/// Typed refusals with the captured TypeScript error names and sentences.
#[path = "source_snapshot_error.rs"]
pub mod source_snapshot_error;

/// Bounded shell-free Cargo and tar command execution through the shared supervisor.
#[path = "source_snapshot_command.rs"]
pub mod source_snapshot_command;

/// Wrapper crate snapshot entries and recursive verbatim-symlink copying.
#[path = "source_snapshot_wrapper.rs"]
pub mod source_snapshot_wrapper;

/// Build and install the Rust catalog and Git helpers inside the isolated image.
#[path = "concurrent_image_programs.rs"]
pub mod concurrent_image_programs;

/// Gate source snapshot with the repository settings and placement files.
#[path = "source_snapshot_test_tree.rs"]
pub mod source_snapshot_test_tree;

/// Vendored registry dependency mapping for the offline image.
#[path = "source_snapshot_vendor.rs"]
pub mod source_snapshot_vendor;

/// Locked cargo-nextest release,
/// cache and extraction.
#[path = "source_snapshot_nextest.rs"]
pub mod source_snapshot_nextest;

/// HTTPS download of the pinned cargo-nextest archive.
#[path = "nextest_archive_over_https.rs"]
pub mod nextest_archive_over_https;

/// Dependency stand-ins and layered Cargo build lines.
#[path = "source_snapshot_layered.rs"]
pub mod source_snapshot_layered;

/// Typed fresh-build refusals with their TypeScript class names and sentences.
#[path = "fresh_build_error.rs"]
pub mod fresh_build_error;

/// Cargo metadata answer reading,
/// member lookup and target directory refusal.
#[path = "fresh_build_workspace.rs"]
pub mod fresh_build_workspace;

/// Captured and streamed command execution for the fresh-build step.
#[path = "fresh_build_process.rs"]
pub mod fresh_build_process;

/// The fresh-build profile parser,
/// artifact guard and build step.
#[path = "fresh_build_steps.rs"]
pub mod fresh_build_steps;

/// The fresh-build command-line parser and printed outcome.
#[path = "fresh_build_command.rs"]
pub mod fresh_build_command;

/// What:
///  The typed refusals of the concurrent end-to-end image runner.
/// Why:
///  Captured rejection cases compare the TypeScript error class name and sentence.
#[path = "concurrent_image_error.rs"]
pub mod concurrent_image_error;

/// What:
///  The command line and environment options of the concurrent image runner.
/// Why:
///  Base,
///  image and run actions share the captured limit flags and usage refusal.
#[path = "concurrent_image_arguments.rs"]
pub mod concurrent_image_arguments;

/// What:
///  The monotonic clock seam of the concurrent image runner.
/// Why:
///  The base action prints elapsed seconds and tests inject a fixed reading.
#[path = "concurrent_image_clock.rs"]
pub mod concurrent_image_clock;

/// What:
///  The typed request and rendered native Containerfile of the concurrent image runner.
/// Why:
///  All actions share one injected request record and image naming text.
#[path = "concurrent_image_request.rs"]
pub mod concurrent_image_request;

/// What:
///  The typed host command and context layer of the concurrent image runner.
/// Why:
///  Production uses the shared supervisor while tests record inert commands.
#[path = "concurrent_image_layers.rs"]
pub mod concurrent_image_layers;

/// What:
///  The base,
///  image and run actions of the concurrent end-to-end suite runner.
/// Why:
///  The Rust equivalent of the host runner starts its suite consumer through a typed choice.
#[path = "concurrent_image_actions.rs"]
pub mod concurrent_image_actions;

/// Share the image build,
/// command environment and process exit path between consumers.
#[path = "concurrent_image_host.rs"]
pub mod concurrent_image_host;

/// The typed refusals of the gate test-container workflow.
/// Why:
///  Callers report each stage's own TypeScript class name and sentence.
#[path = "test_container_workflow_error.rs"]
pub mod test_container_workflow_error;

/// The argument and test-filter decisions of the gate test-container workflow.
/// Why:
///  Options are parsed and refused before any sidecar or image work begins.
#[path = "test_container_workflow_arguments.rs"]
pub mod test_container_workflow_arguments;

/// The explicit-environment base image layer of the gate test-container workflow.
/// Why:
///  Every base image command receives the workflow's local child environment.
#[path = "test_container_workflow_base_layers.rs"]
pub mod test_container_workflow_base_layers;

/// Building context fill,
/// image build,
/// manifest and check stages of the workflow.
/// Why:
///  Each stage stays a flat module while the main workflow keeps one step order.
#[path = "test_container_workflow_context.rs"]
pub mod test_container_workflow_context;

/// Test image build,
/// inspect and replaced-image cleanup.
/// Why:
///  The built image ID and cleanup lines feed the manifest and stdout order.
#[path = "test_container_workflow_image.rs"]
pub mod test_container_workflow_image;

/// Evidence directory,
/// manifest and passed record writes.
/// Why:
///  Manifest writes carry container IDs as they arrive and passed.json only on success.
#[path = "test_container_workflow_evidence.rs"]
pub mod test_container_workflow_evidence;

/// The gate checks pair bound to the workflow's bounds,
/// run and manifest.
/// Why:
///  One bounds computation serves both the manifest and the two containers.
#[path = "test_container_workflow_checks.rs"]
pub mod test_container_workflow_checks;

/// The complete gate test-container workflow and its public input and outcome.
/// Why:
///  This is the callable Rust equivalent of test-native-container.ts.
#[path = "test_container_workflow.rs"]
pub mod test_container_workflow;

/// The production binding of the workflow to a checkout and process environment.
/// Why:
///  The runnable binary and callers share one tested entry body.
#[path = "test_container_workflow_driver.rs"]
pub mod test_container_workflow_driver;

/// Shared logging,
/// state and answer helpers of the inert workflow stand-in.
/// Why:
///  The stand-in roles share one call log,
/// scenario reader and wait bound.
#[path = "test_container_workflow_standin_common.rs"]
pub mod test_container_workflow_standin_common;

/// The inert Podman stand-in role of the workflow controls.
/// Why:
///  Image,
/// container and manifest sequencing replay without a container engine.
#[path = "test_container_workflow_standin_podman.rs"]
pub mod test_container_workflow_standin_podman;

/// The Cargo,
/// rustup,
/// Node resolver and dispatch roles of the workflow stand-in.
/// Why:
///  Sidecar locks,
/// vendoring,
/// resolver and toolchain answers stay offline.
#[path = "test_container_workflow_standin_other_roles.rs"]
pub mod test_container_workflow_standin_other_roles;

/// Shared call recording and prepared-answer replay for the stand-in programs.
/// Why:
///  Every inert stand-in appends one JSON line per call and emits its scripted answers through one rule.
#[path = "stand_in_program_calls_and_answers.rs"]
pub mod stand_in_program_calls_and_answers;
