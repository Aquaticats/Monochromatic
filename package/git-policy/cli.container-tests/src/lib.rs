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

/// Replay the Git container captures on the shared engine's argument and CPU limits.
#[cfg(test)]
mod container_image_limits_tests;

/// Check the shared filesystem probes against the Git test fixtures.
#[cfg(test)]
mod container_image_disk_weight_tests;

/// Release-gate container limits and complete argument arrays.
pub mod container_image_gate_limits;

/// Generated test Containerfile text.
/// Layered-build lines and wrapper snapshot constants.
pub mod container_image_containerfile;

/// Repository settings-file name lookup for the gate image.
pub mod container_image_settings_file;

/// What:
///  The typed errors of the base image command group with their captured class names.
/// Why:
///  Callers branch on a deadline ending while tests compare the exact name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError, CommandStoppedAtItsDeadlineError } from './native-verification-process.ts';
/// ```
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
pub mod base_image_command_download_control;

/// Memory size validation and byte conversion used by gate limit comparison.
pub(crate) mod gate_proof_memory_size;

/// Container limit extraction and comparison for gate proof records.
pub(crate) mod gate_proof_limits;

/// Gate evidence JSON record reading and passed record shape.
pub(crate) mod gate_proof_records;

/// Gate evidence directory listing and accepted evidence decision.
pub(crate) mod gate_proof_evidence;

/// The accepted gate proof record validation,
/// evidence decision and limit comparison.
pub mod gate_proof;

/// The records one gate's Rust checks leave beside its log.
pub mod gate_verdict_check_answer_types;

/// Exported constants and bounds of the gate verdict readers.
pub mod gate_verdict_constants;

/// The one refusal type the gate verdict readers and command answer with.
pub mod gate_verdict_error;

/// Gate log lines reduced to the verdict lines a person reads.
pub mod gate_verdict_lines;

/// Reading a gate's log file,
/// where an absent file is empty text.
pub mod gate_verdict_log;

/// Bounded polling for a gate log's verdict.
pub mod gate_verdict_wait;

/// Command-line splitting and whole-number reading for the gate verdict command.
pub mod gate_verdict_arguments;

/// Naming rules for one gate's answer folder,
/// unit,
/// file names and check labels.
pub mod gate_verdict_check_answer_names;

/// Reading one gate's answer records back from the folder its log path names.
pub mod gate_verdict_check_answer_read;

/// Writing one gate's answer records atomically beside its log.
pub mod gate_verdict_check_answer_write;

/// The status lines one gate's verdict prints about the checks beside it.
pub mod gate_verdict_check_lines;

/// Asking systemd whether one user unit still runs.
pub mod gate_verdict_unit_running;

/// The exported constants of the gate syscall profile module.
pub mod gate_profile_constants;

/// Ordered JSON reading and writing that keeps host profile field order and JavaScript spelling.
pub mod gate_profile_ordered_json;

/// Deserializing JSON text into the ordered value with serde's streaming visitor.
mod gate_profile_ordered_json_reading;

/// Writing the ordered value with tab indentation and `JSON.stringify` escaping.
pub mod gate_profile_ordered_json_writing;

/// The typed records the gate syscall profile readers and writers exchange.
pub mod gate_profile_records;

/// The Linux signal names a signaled podman query prints.
pub mod gate_profile_signal_name;

/// The typed refusals of the gate syscall profile readers and writer.
pub mod gate_profile_error;

/// JSON parsing and the profile and podman report shape checks.
pub mod gate_profile_rule_shapes;

/// Profile parsing,
/// mount rule selection and selected-rule name editing.
pub mod gate_profile_rule_editing;

/// Deriving the gate's profile from the host's own seccomp profile.
pub mod gate_profile_derivation;

/// Running one bounded podman security query through the shared program supervisor.
pub mod gate_profile_podman_command;

/// Reading podman's reported security settings and the injectable query seam.
pub mod gate_profile_podman_report;

/// Choosing the container seccomp profile,
/// arguments and printed lines.
pub mod gate_profile_syscall_profile;

/// Bounds and file modes every guest driver shares.
/// What:
///     The module holds the host-command timeout,
/// guest timeout margin,
///     poll interval,
/// swap size,
/// recipe step bound and private modes
///     (sibling modules build command text and backend records).
/// Why:
///     One bounds module lets the eventual Rust guest runner share the same
///     values as the old drivers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bounds from './mvm-guest-bounds.ts';
/// ```
pub mod guest_options_bounds;

/// The one typed refusal of a guest driver's steps.
/// What:
///     The module holds `GuestDriverError`,
/// its refusal constructor and
///     `CaughtGuestValue` wrapping (sibling modules build reboot refusals
///     and backend refusals).
/// Why:
///     Every guest step reports a sentence about one throwaway guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as error from './mvm-guest-error.ts';
/// ```
pub mod guest_options_error;

/// The host-side facts one guest run names.
/// What:
///     The module holds `GuestLogFolder` and `GuestFacts` (sibling modules
///     carry driver options and recipe requests).
/// Why:
///     A command that needs only the guest name or log folder can take the
///     smaller typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as guestFacts from './mvm-guest-guest-facts.ts';
/// ```
pub mod guest_options_guest_facts;

/// The command line every guest driver reads.
/// What:
///     The module holds `RunArguments`,
/// `GuestDriverOptions`,
/// the flag scan
///     and shared flag lookup (sibling modules build other guest text).
/// Why:
///     Every driver's step word and shared flags use one first-occurrence
///     rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as options from './mvm-guest-options.ts';
/// ```
pub mod guest_options_options;

/// Reading a machine name and a round's machine names from `mvm list`.
/// What:
///     The module holds `holds_guest_name` and
///     `names_of_the_prefix_in_a_listing` (sibling modules build guest
///     commands and backend records).
/// Why:
///     A driver refuses a guest name another run holds and finds its own
///     round's machines by prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as listing from './mvm-guest-listing.ts';
/// ```
pub mod guest_options_listing;

/// The backend kinds,
/// their records,
/// hostnames and provider records.
/// What:
///     The module holds backend kind records,
/// hostname rules,
/// push destinations and virtual provider record reads (sibling module
///     resolves the run's backend word and refuses an unsupported one).
/// Why:
///     Every guest step needs one backend's `mvm` words,
/// root words and
///     shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as backend from './mvm-guest-backend.ts';
/// ```
pub mod guest_options_backend;

/// Resolving the run's backend word and environment to a typed backend.
/// What:
///     The module holds `resolve_guest_backend`,
/// `guest_backend_word_of` and the typed backend choice refusal (sibling module owns the
///     backend records).
/// Why:
///     A guest starts only when its backend is named by the run's word or
///     the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend, guestBackendWordOf } from './mvm-guest-backend.ts';
/// ```
pub mod guest_options_backend_resolution;

/// Guest command lines,
/// detached script files and status lines.
/// What:
///     The module holds timeout arithmetic,
/// shell quoting,
/// guest command lines,
/// detached script builders and `DONE=` status parsing (sibling
///     module builds reboot lines from guest command lines).
/// Why:
///     Every piece of text a guest driver hands a shell or reads back out of
///     a log lives where tests can hold it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as commandLine from './mvm-guest-command-line.ts';
/// ```
pub mod guest_options_command_line;

/// Reboot and boot-id guest lines and their checks.
/// What:
///     The module holds reboot and boot-id command lines,
/// boot-id shape reading,
/// shown boot prefixes and same-boot refusals (sibling module
///     builds ordinary guest command lines).
/// Why:
///     The words a reboot is asked with and the boot id that proves it
///     stay testable without a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as reboot from './mvm-guest-reboot-request.ts';
/// ```
pub mod guest_options_reboot_request;

/// The ZFS binding's guest recipe path and step argument words.
/// What:
///     The module holds the recipe driver path,
/// the typed step request and
///     the argument words and failure sentence (sibling modules supply
///     backend records and guest facts).
/// Why:
///     A driver's recipe steps need the guest name,
/// log folder and backend
///     words in one exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as recipeStep from './mvm-guest-recipe-step.ts';
/// ```
pub mod guest_options_recipe_step;

/// The eventual runner's typed command line parsed with `clap`.
/// What:
///     The module holds the `GuestDriverCommand` parser and conversion to
///     the shared driver options (sibling module holds the legacy word
///     scan used by captured fixtures).
/// Why:
///     A Rust runner gets typed flags and clap's own help and errors for
///     mistyped words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clapCommand from './guest-options-clap.ts';
/// ```
pub mod guest_options_clap;

/// What:
///  The one error a refused gate command line carries.
/// Why:
///  Every option refusal throws this class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { RentedMachineError } from './native-rented-machine-error.ts';
/// ```
pub mod rented_options_rented_machine_error;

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
pub(crate) mod rented_options_javascript_text;

/// What:
///  The gate end mark shared by the timeline and summary readers.
/// Why:
///  Both readers locate the gate's own end line by this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GATE_END_MARK } from './native-rented-gate-script.ts';
/// ```
pub mod rented_options_shared_constants;

/// What:
///  The five backend kinds the sizing and image functions branch on.
/// Why:
///  Their behavior depends on the kind and on nothing else of a guest backend record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GuestBackendKind } from './mvm-guest-backend.ts';
/// ```
pub mod rented_options_guest_backend_kind;

/// What:
///  The hundredth-second rounding shared by the timeline and summary.
/// Why:
///  Printed stage lengths follow JavaScript rounding of millisecond spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { secondsRounded } from './native-rented-gate-step.ts';
/// ```
pub mod rented_options_step_seconds;

/// What:
///  The readers for timestamped gate log lines and machine samples.
/// Why:
///  Timeline and summary consumers work on these parsed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { timedLinesOf, machineSamplesOf } from './native-rented-gate-log-lines.ts';
/// ```
pub mod rented_options_log_lines;

/// What:
///  The gate's image-build,
///  compile,
///  suite and Clippy spans and highest memory reading.
/// Why:
///  The summary prints each stage or says it is not shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateStagesOf, highestMemoryMibOf } from './native-rented-gate-timeline.ts';
/// ```
pub mod rented_options_timeline;

/// What:
///  The machine size,
///  flavor verdict and size line of a rented gate call.
/// Why:
///  Sizing floors and backend flavor refusals are pure configuration decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateMachineVcpusOf, gateMachineSizeWords, ovhFlavorInEffect, gateFlavorVerdict, gateMachineSizeLineOf } from './native-rented-gate-machine-size.ts';
/// ```
pub mod rented_options_machine_size;

/// What:
///  The catalogue image and kernel lines of a rented gate machine.
/// Why:
///  Image choice and printed reason depend only on the backend kind and machine name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateMachineCreateWords, gateMachineImageLineOf, gateMachineKernelLineOf } from './native-rented-gate-machine-image.ts';
/// ```
pub mod rented_options_machine_image;

/// What:
///  The rented gate option parser,
///  prefix validation and machine name verdict.
/// Why:
///  Every refusal is decided before a provider or machine is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { rentedGateOptionsOf, gatePrefixVerdict, gateNameVerdict } from './native-rented-gate-options.ts';
/// ```
pub mod rented_options_command_line;

/// What:
///  The reader for controls a gate log names as not run.
/// Why:
///  The summary reports them without counting any as passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // notRunControlLinesFromLinesOf and notRunControlLinesOf in './native-rented-gate-summary.ts';
/// ```
pub mod rented_options_not_run_controls;

/// What:
///  The gate report lines for stages,
///  wall time,
///  status,
///  controls and log tail.
/// Why:
///  A reader compares these lines across runs and fixtures record their exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateStatusLineOf, stageLinesOf, pidNamespaceControlLinesOf, pidNamespaceControlsRan, notRunControlLinesFromLinesOf, notRunControlLinesOf, gateTailOf } from './native-rented-gate-summary.ts';
/// ```
pub mod rented_options_summary;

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

/// Clap parsing for the release host command's test filters and dropped
/// separators.
pub mod release_host_command_arguments;

/// The two refusal classes and the stable TypeScript error names.
pub mod release_smoke_error;

/// Lexical absolute-path resolution shared by the release smoke modules.
pub mod release_smoke_paths;

/// Route outcomes,
/// their answer summary and bounded one-shot command starts.
pub mod release_smoke_running_a_command;

/// Option parsing for the release smoke command line.
pub mod release_smoke_arguments;

/// The three wrapper routes,
/// their checks and their verdicts.
pub mod release_smoke_checks;

/// Real tar archive extraction and executable discovery for release archives.
pub mod release_smoke_archive;

/// What the shared one-shot supervisor keeps and does not keep for release smoke runs.
pub mod smoke_execution_runner_support;

/// The typed response and invocation records of the native fixture program.
pub mod smoke_execution_fixture_response;

/// The typed names and run records shared by host control execution modules.
pub mod smoke_execution_host_control_records;

/// The host control requirements,
/// nextest line readers and required controls.
pub mod smoke_execution_host_control_requirements;

/// The host control run judgement,
/// notices,
/// refusals and gate.
pub mod smoke_execution_host_controls;

/// The host control task runner over `pants` and a typed stand-in program.
pub mod smoke_execution_host_control_run;

/// The release smoke command runner with environment override and capture limit.
pub mod smoke_execution_command_runner;

/// The release fixture archive builder with executable entries and tar refusal.
pub mod smoke_execution_release_archive_builder;

/// The release smoke command:
/// parsing,
/// archive way in,
/// route checks and statuses.
pub mod smoke_execution_release_smoke_program;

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
///  The registered fuzz target names and dictionaries in campaign order.
/// Why:
///  Option parsing filters this table without duplicating target names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const targets: readonly FuzzTarget[] = [ ... ];
/// ```
pub mod fuzz_options_targets;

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

/// What:
///  PATH executable discovery and package input copying for the fuzz build context.
/// Why:
///  The frontend copies only package inputs and the PATH-selected tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { copyInputs, executable } from './fuzz-inputs.ts';
/// ```
pub mod fuzz_options_inputs;

/// What:
///  The wrapper crate and entry list every container snapshot copies.
/// Why:
///  Input copying and image snapshots share one crate source table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
/// ```
pub mod fuzz_options_snapshot;

/// What:
///  The verification-reader crate list and entries a fuzz snapshot copies beside the wrapper crates.
/// Why:
///  Fuzz builds link the container-test,
///  end-to-end and mutation libraries,
///  while ordinary wrapper snapshots keep their shorter list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const verificationCrates = ['git-policy/cli.container-tests', 'git-policy/cli.e2e', 'git-policy/cli.mutation', 'mutation-test/cli-cargo-mutants'];
/// ```
pub mod fuzz_verification_inputs;

/// What:
///  Fuzz campaign option parsing with clap and typed rejections.
/// Why:
///  The frontend validates every option before any container starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseOptions } from './fuzz-options.ts';
/// ```
pub mod fuzz_options;

/// What:
///  Fuzz image names and container bound argument rendering.
/// Why:
///  Build and run phases share image selection and container limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildImage, runImage, limits, buildLimits } from './fuzz-images.ts';
/// ```
pub mod fuzz_options_images;

/// What:
///  Module file discovery by a module's own file name.
/// Why:
///  Planted controls find a source file without naming its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sourceFileOfModule } from './source-file-of-module.ts';
/// ```
pub mod fuzz_options_source_file;

/// Shared records and refusal errors of the sidecar lock check.
pub mod sidecar_locks_types;

/// Locale and code-unit string comparisons used by package and version sorting.
pub mod sidecar_locks_collation;

/// Cargo metadata package reading,
/// tree label reading and stale comparison.
pub mod sidecar_locks_packages;

/// Cargo query arguments,
/// refusal line selection and resolution reading.
pub mod sidecar_locks_cargo;

/// Lexical path resolution,
/// sibling sidecar discovery and manifest checks.
pub mod sidecar_locks_traversal;

/// Sidecar problem discovery,
/// repair task naming and diagnostic report lines.
pub mod sidecar_locks_problems;

/// Recorded manifest directories,
/// cargo metadata arguments and the first cargo error line of the tool lock check.
pub mod tool_lock_check_options;

/// Command-line parsing,
/// cargo metadata checks and report lines of the tool lock check.
pub mod tool_lock_check_command;

/// Shared package-directory option and working-directory default of the sidecar check commands.
pub mod sidecar_command_arguments;

/// Typed refusals of the sidecar compile check.
pub mod sidecar_command_compile_error;

/// Sidecar compile problem records,
/// cargo refusal line selection and diagnostic lines.
pub mod sidecar_command_compile_problem;

/// Cargo compile arguments,
/// sidecar compile refusal reading and sidecar problem discovery.
pub mod sidecar_command_compile_reader;

/// Sidecar compile report lines,
/// exit code and problem list.
pub mod sidecar_command_compile_report;

/// Operating-system error codes for absent,
/// removed and wrong-shaped control-group paths.
pub mod scope_accounting_file_error_codes;

/// Which figures and counters one control-group reading answered and whether a new reading answers them all.
pub mod scope_accounting_whole_readings;

/// Where one check scope's control group lives in the hierarchy.
pub mod scope_accounting_cgroup_path;

/// One check scope's figures,
/// bounds and counters read from its control group.
pub mod scope_accounting_cgroup_reader;

/// Sentences naming a scope's task,
/// memory or CPU bound when it failed a check.
pub mod scope_accounting_bound_lines;

/// Labels one process by its argument array,
/// naming nextest's exact test name.
pub mod scope_accounting_process_labels;

/// Leftover processes in a check scope,
/// their names and the wait for them to end.
pub mod scope_accounting_leftover_processes;

/// Background accounting watch that keeps the last whole reading of a scope.
pub mod scope_accounting_watch;

/// What one scoped command answered and what its client printed.
pub mod scope_accounting_command_outcome;

/// Bounded start and wait of one scoped command's client.
pub mod scope_accounting_program_exit;

/// What:
///  The refusal type installation helpers return for a person-actionable failure.
/// Why:
///  Captured install rejections name the same `NativeGateError` class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
pub mod installation_gate_error;

/// What:
///  ECMAScript-compatible whitespace trimming for installation text.
/// Why:
///  Captured timing and lock checks trim code points differently from Rust's `str::trim`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
pub mod installation_javascript_text;

/// What:
///  Release metadata,
///  version lines and semantic release precedence.
/// Why:
///  An install names releases and decides root-mode answers from this metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareReleases, rootModesFirstRelease } from './native-install-steps-the-release-version.ts';
/// ```
pub mod installation_release_version;

/// What:
///  Install step planning,
///  summary filtering and timing text.
/// Why:
///  The captured install steps and report lines are decided without running an installer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installSteps, summaryLinesOf } from './native-install-steps.ts';
/// ```
pub mod installation_steps;

/// What:
///  UTC second-precision formatting for `journalctl --since`.
/// Why:
///  The captured install report formats its sample-commit journal start in UTC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalSince } from './native-install-steps.ts';
/// ```
pub mod installation_journal_since;

/// What:
///  Machine-global toolchain lock paths,
///  row reading and repair planning.
/// Why:
///  An install moves an older wrapper lock row through this planned command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { globalLockPath, globalLockVersion, machineGlobalLockRepair } from './native-install-global-lock.ts';
/// ```
pub mod installation_global_lock;

/// What:
///  Bounded Git query for one checkout's common Git directory.
/// Why:
///  The install finds the shared timing record beside the repository's common Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitCommonDirectory } from './native-install-steps.ts';
/// ```
pub mod installation_git_common_directory;

/// What:
///  End trimming with the captured ECMAScript whitespace set.
/// Why:
///  The install prints lock diffs and journal answers with only trailing whitespace removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trimEnd();
/// ```
pub mod install_execution_text;

/// What:
///  Bounded command execution and captured failure sentences for an install.
/// Why:
///  The install and step runner start no shell,
///  keep every argument whole and name failed steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommand, runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
pub mod install_execution_command;

/// What:
///  The install step runner's exit line,
///  summary lines and refusal wrapping.
/// Why:
///  One step's printed report and returned streams are decided without process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStep } from './native-install-step-runner.ts';
/// ```
pub mod install_execution_step_runner;

/// What:
///  The install command line,
///  clap grammar,
///  captured refusals and deadline conversion.
/// Why:
///  A mistyped,
///  repeated or unbounded command line refuses before any step runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions, deadlineMillisecondsOption } from './native-gate-arguments.ts';
/// ```
pub mod install_execution_options;

/// What:
///  Checkout resolution,
///  path normalization and captured install timing constants.
/// Why:
///  The install finds its checkout from the option or folder tree without asking Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateRepositoryOf } from './native-gate-paths.ts';
/// ```
pub mod install_execution_paths;

/// What:
///  The printed lines of an install dry run.
/// Why:
///  A dry run shows the same steps and release checks and changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-install.ts dry-run branch
/// ```
pub mod install_execution_dry_run;

/// What:
///  Bounded Git queries for the lock diff,
///  common directory and installed version.
/// Why:
///  The install asks Git with promptless settings and the captured bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-install.ts askGit and version checks
/// ```
pub mod install_execution_git_query;

/// What:
///  The sample commit timing report and bounded service journal read.
/// Why:
///  An install prints the released wrapper's record and the journal of its sample commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-install.ts printSampleEvidence
/// ```
pub mod install_execution_sample_evidence;

/// What:
///  The installed wrapper version and root-mode word checks.
/// Why:
///  A wrong release or lost root-mode dispatch refuses before any lock commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-install.ts release checks
/// ```
pub mod install_execution_release_checks;

/// What:
///  The complete `native:install` flow over an injected command runner and clock.
/// Why:
///  The binary and tests run the same order of steps,
///  refusals and printed lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/git-policy/cli/bin/native-install.ts
/// ```
pub mod install_execution_install;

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

/// Test target root paths read from the crate manifest.
pub mod source_placement_reading_the_crates_manifest;

/// Group record file read into shelves,
/// libraries and rows.
pub mod source_placement_reading_the_group_record;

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

/// Shared records,
/// refusals and public surface of source-folder placement.
pub mod source_placement;

/// Planning data rows,
/// folder targets and single-item targets.
pub mod source_placement_reading_the_planning_data;

/// Decided placement rows read from the decided folder.
pub mod source_placement_reading_the_decided_rows;

/// Source folder files,
/// path declarations and manifest roots.
pub mod source_placement_reading_the_source_tree;

/// Data path level and standing path key spelling.
pub mod source_placement_data_path_level;

/// Placed file target path,
/// shelf and module path.
pub mod source_placement_the_path_a_placed_file_takes;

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

/// Placement of every line an old index declares.
pub mod source_placement_the_modules_an_old_index_declares;

/// The subject one sidecar follows.
pub mod source_placement_reading_the_subject_of_a_sidecar;

/// The row one sidecar takes from its subject.
pub mod source_placement_the_row_of_a_sidecar;

/// Placement of one file as a row,
/// split,
/// refusal or own rules.
pub mod source_placement_one_files_placement;

/// Placing or splitting one folder's own index.
pub mod source_placement_splitting_a_folders_index;

/// Placing every file of one source folder.
pub mod source_placement_placing_a_folders_files;

/// Marker constants,
/// reasons and typed records of splitting one folder index.
pub mod module_index_parts;

/// Working records of the body,
/// list and written-index answers.
pub mod module_index_reading_parts;

/// Refusal sentences and line ordering for unsplit old index lines.
pub mod module_index_refusal_sentences;

/// UTF-16 code unit positions and slices matching JavaScript string indexing.
pub mod module_index_text_units;

/// Line predicates,
/// identifier scans and UTF-16 positions for old index lines.
pub mod module_index_line_text;

/// Renaming one carried declaration,
/// path attribute,
/// `use` item,
/// list entry or fence.
pub mod module_index_renaming;

/// `mod` declarations,
/// `use` items,
/// brace counts and `#[path]` values read from old index lines.
pub mod module_index_line_declarations;

/// One old index body read into carried items and refused-line findings.
pub mod module_index_body_reading;

/// Path and use scanning helpers for carrying old body lines to target folders.
pub mod module_index_item_carrying;

/// One old index read into top-doc paragraphs,
/// fence,
/// list entries,
/// items and findings.
pub mod module_index_old_index_reading;

/// Re-exported names of `use` items and of every re-exporting old index item.
pub mod module_index_reexports;

/// Carrying one old body's `mod` lines and `use` items to target folders.
pub mod module_index_carried_items;

/// Carrying one old list's entries to target folders and mapping files to modules.
pub mod module_index_entry_carrying;

/// Building one new index per target folder and reporting target folders.
pub mod module_index_index_writing;

/// Splitting one old folder index into one index per target folder.
pub mod module_index_one_index_per_target_folder;

/// Narrow records,
/// sentinels and refusal type of the source-move index planning group.
pub mod source_move_index_types;

/// File reads and path helpers shared by the source-move index planners.
pub mod source_move_index_files_and_paths;

/// Target folder files,
/// sentences and index merging used by the source-move index planners.
pub mod source_move_index_target_folder_files;

/// Index file lists,
/// entries and entry lines of the source-move index planners.
pub mod source_move_index_file_list;

/// Dependency order of one target folder's files.
pub mod source_move_index_dependency_order;

/// Shelf doc line breaking and level sentences.
pub mod source_move_index_top_docs_of_a_shelf;

/// Writing the index of each shelf a move creates or adds a child to.
pub mod source_move_index_shelf_indexes;

/// Re-exports of files leaving a folder and relative include rewrites.
pub mod source_move_index_crate_root_reexports;

/// Crate root declarations,
/// replacement and manifest path rewrites.
pub mod source_move_index_crate_root;

/// The crate root's text after a move.
pub mod source_move_index_crate_roots_text;

/// Published-name list and item row rewriting.
pub mod source_move_index_published_name_list;

/// Re-exports of moved indexes.
pub mod source_move_index_old_index_reexports;

/// The page keeping the top docs of replaced indexes.
pub mod source_move_index_top_docs_of_replaced;

/// The index of one target folder.
pub mod source_move_index_one_target_folder;

/// The indexes of a folder whose files leave it.
pub mod source_move_index_split_folder_indexes;

/// Planning every target folder's index after a move.
pub mod source_move_index_plan;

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

/// Path,
/// key and shelf helpers of the placement row reader.
pub(crate) mod crate_loop_placement_rows_helpers;

/// Mutual folder pairs and what ends each.
pub mod crate_loop_folder_pairs;

/// Printed lines of the loops command.
pub mod crate_loop_printed;

/// One file's placement in the plan's order.
pub mod crate_loop_placement_rows;

/// The whole crate-loop reading of one tree.
pub mod crate_loop_reading;

/// The `split:loops` command arguments and output.
pub mod crate_loop_command;

/// Rented machine commit refusal type.
pub mod rented_commit_error;

/// Bounded promptless host Git queries and their test seam.
pub mod rented_commit_git_query;

/// URL parsing subset used by anonymous remote address derivation.
pub mod rented_commit_url;

/// Full commit hash recognition and anonymous remote URL derivation.
pub mod rented_commit_address;

/// Single-quote shell word spelling used by checkout scripts.
pub mod rented_commit_shell_quote;

/// Whether a worktree commit is already published at its remote.
pub mod rented_commit_published;

/// Remote name lookup,
/// branch holding lookup and the plain push command.
pub mod rented_commit_remote;

/// Checkout lines,
/// fetch script text and anonymous Git environment lines.
pub mod rented_commit_checkout;

/// Fetch-or-archive commit source planning before a machine is made.
pub mod rented_commit_source;

/// Typed guest script refusals with their TypeScript error class names.
pub mod guest_script_refusal;

/// Backend words and folders the guest script helpers pass to `mvm`.
pub mod guest_script_backend_words;

/// The chosen guest name and host log folder one run uses.
pub mod guest_script_chosen_run;

/// Node POSIX path joining and base-name lookup for host logs.
pub mod guest_script_host_paths;

/// Time bounds,
/// poll spacing and status constants of the guest script helpers.
pub mod guest_script_time_bounds;

/// Quoting,
/// guest command lines and detached script file text.
pub mod guest_script_script_text;

/// Pulled guest arm log line,
/// marker and text questions.
pub mod guest_script_arm_log;

/// Guest shared-folder preparation,
/// once per guest name and process.
pub mod guest_script_shared_folder;

/// Step command text,
/// kept failed logs and failure refusals.
pub mod guest_script_step_ending;

/// One guest script command through `mvm exec`.
pub mod guest_script_single_command;

/// Detached guest log arguments,
/// last line,
/// pull,
/// probe and discard.
pub mod guest_script_detached_log_files;

/// Writing,
/// pushing and starting a detached guest script.
pub mod guest_script_detached_start;

/// Waiting for a detached guest script and judging its pulled log.
pub mod guest_script_detached_await;

/// Path kinds and checkout marker name shared by the check result searches.
pub mod check_results_paths;

/// Task labels,
/// answer records and atomic record writers for one gate's checks.
pub mod check_results_answers;

/// Reading one gate's answer records back from the folder its log path names.
pub mod check_results_answers_reading;

/// The checkout and commit line one check prints,
/// and why it could not read one.
pub mod check_results_commit_line;

/// Task expectations,
/// unit test file discovery and suite pass line counting.
pub mod check_results_ran_expectations;

/// Complete passing suite line parsing and named suite and test expectations.
pub mod check_results_named_expectations;

/// What a passing check says it ran,
/// its refusals and named expectation verification.
pub mod check_results_ran_what_it_says;

/// Typed refusal branches of the image retention,
/// scratch and ID file helpers.
pub mod image_retention_refusal;

/// Disposable native check contexts that own and remove their own directories.
pub mod image_retention_scratch;

/// Gate container run identities,
/// labels and printed lines.
pub mod image_retention_gate_identity;

/// Image store listing parsing and replaced-image retention decisions.
pub mod image_retention_image_names;

/// Bounded container ID file wait,
/// cancellation and ID announcement.
pub mod image_retention_container_id_file;

/// Gate container roles,
/// ordered counters and memory reading records.
pub mod gate_measurements_types;

/// Where one gate container's control group lives in this host's hierarchy.
pub mod gate_measurements_cgroup_path;

/// Counter parsing and one container's own memory accounting.
pub mod gate_measurements_cgroup_memory;

/// The gate container memory watch and its memory kill line.
pub mod gate_measurements_memory;

/// Process naming,
/// status reading and heaviest-first container processes.
pub mod gate_measurements_processes;

/// Gate evidence directory discovery,
/// appended log reads and container ID files.
pub mod gate_measurements_evidence;

/// Records one gate peak recording keeps and writes.
pub mod gate_measurements_peaks_types;

/// Log reading,
/// role sampling and JSON peak lines for one poll.
pub mod gate_measurements_peaks_reading;

/// Recording gate container peaks until every role ends or the deadline comes.
pub mod gate_measurements_peaks_recording;

/// The `native-gate-container-peaks` command line and closing line.
pub mod gate_measurements_peaks_cli;

/// The operating-system error wrapper and Node error code names shared by the
/// gate manifest and evidence readers.
pub mod gate_manifest_io_error;

/// The gate manifest record shape and its atomic partial-file writer.
pub mod gate_manifest;

/// Gate path constants,
/// path kind checks,
/// checkout search and path selection.
pub mod gate_manifest_paths;

/// Evidence directory extraction,
/// appended log reads and container ID readers.
pub mod gate_manifest_evidence_directory;

/// Serialized gate manifest writer ordering.
pub mod gate_manifest_writer;

/// Gate run container identities,
/// CID files and records.
pub mod gate_manifest_run_containers;

/// The gate run manifest built from fixed fields and recorded container IDs.
pub mod gate_manifest_run_manifest;

/// Fixture root constants and tmpfs mount arguments.
pub mod gate_manifest_fixture_root;

/// Gate image repository,
/// tag lookup and launcher arguments.
pub mod gate_manifest_image_tag;

/// Gate refusal types and the verification refusal helpers return.
pub mod gate_arguments_error;

/// Gate and scope caps,
/// defaults and every refusal check.
pub mod gate_arguments_caps;

/// Gate command-line splitting,
/// whole-number and deadline readers,
/// and caps resolution.
pub mod gate_arguments;

/// The gate test filter,
/// unknown option refusal and suite container command words.
pub mod gate_arguments_test_filter;

/// Gate labels,
/// local timestamp stamps and unit names.
pub mod gate_arguments_unit_name;

/// The locked Rust toolchain and Clippy component the gate mounts.
pub mod gate_arguments_clippy_toolchain;

/// Typed clap arguments for the new gate and check-scope command lines.
pub mod gate_arguments_clap;

/// Typed refusals with the captured TypeScript error names and sentences.
pub mod source_snapshot_error;

/// Bounded shell-free Cargo and tar command execution through the shared supervisor.
pub mod source_snapshot_command;

/// Wrapper crate snapshot entries and recursive verbatim-symlink copying.
pub mod source_snapshot_wrapper;

/// Build and install the Rust catalog and Git helpers inside the isolated image.
pub mod concurrent_image_programs;

/// Gate source snapshot with the repository settings and placement files.
pub mod source_snapshot_test_tree;

/// Vendored registry dependency mapping for the offline image.
pub mod source_snapshot_vendor;

/// Pinned cargo-nextest archive checksum,
/// cache and extraction.
pub mod source_snapshot_nextest;

/// HTTPS download of the pinned cargo-nextest archive.
pub mod nextest_archive_over_https;

/// Dependency stand-ins and layered Cargo build lines.
pub mod source_snapshot_layered;

/// Typed fresh-build refusals with their TypeScript class names and sentences.
pub mod fresh_build_error;

/// Cargo metadata answer reading,
/// member lookup and target directory refusal.
pub mod fresh_build_workspace;

/// Captured and streamed command execution for the fresh-build step.
pub mod fresh_build_process;

/// The fresh-build profile parser,
/// artifact guard and build step.
pub mod fresh_build_steps;

/// The fresh-build command-line parser and printed outcome.
pub mod fresh_build_command;

/// Paths,
/// names and bounds shared by the service-manager proofs.
pub mod service_manager_proof_constants;

/// The refusal type of the service-manager proof commands.
pub mod service_manager_proof_error;

/// Typed machine records and the injected container identity.
pub mod service_manager_proof_machine_types;

/// The command execution seam and shared bounded runner.
pub mod service_manager_proof_command_runner;

/// The explicit proof context holding effects and accepted machines.
pub mod service_manager_proof_context;

/// Starting and provisioning the disposable proof container.
pub mod service_manager_proof_machine;

/// The earlier release's service unit text.
pub mod service_manager_proof_unit_text;

/// The worktree script and background caller lines.
pub mod service_manager_proof_worktrees;

/// The desktop stand-in,
/// its state and the manager reload records.
pub mod service_manager_proof_desktop;

/// The pair readers of both proof command lines.
pub mod service_manager_proof_options;

/// Clap-backed raw argument collection for the proof entries.
pub mod service_manager_proof_cli;

/// The install proof's status,
/// failed-unit and journal readers.
pub mod service_manager_proof_install_answers;

/// The reload scenario's commit,
/// desktop-reading and caller steps.
pub mod service_manager_proof_scenario_steps;

/// The fixture's planted manager-wide reload.
pub mod service_manager_proof_planted_reload;

/// One arm of the reload proof's scenario.
pub mod service_manager_proof_scenario;

/// The install proof's commit,
/// worktree and wrapper steps.
pub mod service_manager_proof_install_parts;

/// The install proof's steps and judgement.
pub mod service_manager_proof_install_proof;

/// The reload proof's arm runner and verdict.
pub mod service_manager_proof_run;

/// What:
///  Planted defect records,
///  exact edit matching and JavaScript replacement rules.
/// Why:
///  The planted controls apply text edits that must match exactly once and report exact refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { plants, type Plant } from './planted-table.ts';
/// ```
pub mod fuzz_controls_plant;

/// What:
///  The eighteen wrapper crate planted defects in captured table order.
/// Why:
///  The combined table keeps these rows ahead of the dependent-version and Markdown rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // wrapper rows spread into plants
/// ```
pub mod fuzz_controls_plants_wrapper;

/// What:
///  The three dependent-version planner planted defects in captured order.
/// Why:
///  The combined table spreads these rows after the wrapper rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { dependentVersionPlants } from './planted-dependent-version.ts';
/// ```
pub mod fuzz_controls_plants_dependent_version;

/// What:
///  The seven Markdown policy planted defects in captured order.
/// Why:
///  The combined table spreads these rows last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { markdownPlants } from './planted-markdown.ts';
/// ```
pub mod fuzz_controls_plants_markdown;

/// What:
///  The complete ordered planted-defect table.
/// Why:
///  The workflow indexes this list to number evidence logs and judge notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { plants } from './planted-table.ts';
/// ```
pub mod fuzz_controls_plant_table;

/// What:
///  Nextest result-line scanning and the parsed generator-controls outcome.
/// Why:
///  Failed names,
///  pass count,
///  combined output and the notice verdict feed the planted workflow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { controls, type ControlsOutcome } from './running-the-generator-controls-in-a-copy.ts';
/// ```
pub mod fuzz_controls_outcome;

/// What:
///  Running the generator controls through the shared process supervisor.
/// Why:
///  The command words,
///  working folder,
///  target folder and bounded wait match the TypeScript runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { controls } from './running-the-generator-controls-in-a-copy.ts';
/// ```
pub mod fuzz_controls_runner;

/// What:
///  The repository inputs a planted run copies into its fresh disposable copy.
/// Why:
///  Wrapper snapshot entries and cli.fuzz inputs must reach the copy before baseline controls run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ownInputs = ['package/git-policy/cli.fuzz/Cargo.toml', ...];
/// ```
pub mod fuzz_controls_planted_inputs;

/// What:
///  One planted-defect run over a fresh disposable copy and its observation record.
/// Why:
///  The workflow finds the module,
///  edits it,
///  restores it and writes its evidence log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { plants } from './planted-table.ts';
/// // await runPlant({ root, evidence, plant, index });
/// ```
pub mod fuzz_controls_planted_run;

/// What:
///  The complete planted-control workflow and its typed report or failure.
/// Why:
///  It checks the baseline,
///  runs plants in order,
///  writes results.json and refuses unnoticed defects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // planted-controls.ts top-level observations over a disposable copy
/// ```
pub mod fuzz_controls_planted_workflow;

/// What:
///  Source repository and working directory resolution for the fuzz controls executable.
/// Why:
///  The executable mirrors the TypeScript script location and process working directory rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // resolve(import.meta.dirname, '../../../..'); process.cwd();
/// ```
pub mod fuzz_controls_executable_location;

/// What:
///  The typed refusals of the fuzz controls executable.
/// Why:
///  The binary prints each refused stage with its TypeScript error class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // catch (error) { console.error(`${error.name}: ${error.message}`); }
/// ```
pub mod fuzz_controls_executable_error;

/// What:
///  Clap-backed command word collection for the fuzz controls executable.
/// Why:
///  The TypeScript script ignores extra command words and the Rust entry accepts them through clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
pub mod fuzz_controls_executable_arguments;

/// What:
///  The runnable fuzz controls executable workflow binding and output.
/// Why:
///  It connects the tested planted workflow and supervised controls runner to an injectable output sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // planted-controls.ts top-level output and refusals
/// ```
pub mod fuzz_controls_executable_run;

/// The typed refusal of the fuzz container command and its captured class names.
pub mod fuzz_command_error;

/// Output sinks the fuzz container command writes progress and warnings to.
pub mod fuzz_command_output;

/// Ordered child environments and Node-compatible host facts for the fuzz container command.
pub mod fuzz_command_environment;

/// The shared env,
/// working folder and output sink of one fuzz container run.
pub mod fuzz_command_runtime;

/// Shell-free commands,
/// bounded capture,
/// container creation and forced removal for the fuzz container command.
pub mod fuzz_command_process;

/// Host and fixed glibc loader report providers for base image resolution.
pub mod fuzz_command_base_image_loader;

/// CachyOS base image resolution,
/// pull and inspect for the fuzz container campaign.
pub mod fuzz_command_base_image;

/// Pinned cargo-nextest cache verification and context extraction.
pub mod fuzz_command_nextest;

/// Shared container bounds for fuzz build and run containers.
pub mod fuzz_command_bounds;

/// Generated fuzz Containerfiles and vendored Cargo configuration.
pub mod fuzz_command_containerfile;

/// Control proof,
/// instrumented compilation and target binary copies.
pub mod fuzz_command_compile;

/// Fuzz build context preparation and build image creation.
pub mod fuzz_command_build;

/// Fuzz run image construction from the compiled binaries and corpus.
pub mod fuzz_command_run_image;

/// Fuzzer target execution,
/// log tails and executed-unit reading.
pub mod fuzz_command_run;

/// Campaign manifest rendering.
pub mod fuzz_command_manifest;

/// The complete fuzz container campaign entry used by the CLI and fixture tests.
pub mod fuzz_command_campaign;

/// The sentence rules one target-folder row's `what_it_holds` meets.
pub mod source_groups_group_sentence_rules;

/// The group record read in document order,
/// reusing the shared shelf validation.
pub mod source_groups_group_record;

/// The JSON-with-comments linter configuration reader.
pub mod source_groups_layout_jsonc;

/// The constants,
/// shapes and field readers of one lifted package's layout block.
pub mod source_groups_layout_block_record;

/// Every fault one layout block of a lifted package draws.
pub mod source_groups_layout_block_faults;

/// What one linter configuration says about lifted packages' layout blocks.
pub mod source_groups_layout_configuration;

/// What one line of the folder rule's allow list means.
pub mod source_groups_folder_rule_line;

/// What the tree holds at an allow-list line's paths,
/// which folders are groups and the link plan.
pub mod source_groups_folder_rule_standing;

/// The loops of tolerated uses and the lines inside them.
pub mod source_groups_folder_rule_loops;

/// The answer one allow-list line gets:
/// a written link,
/// a refusal or a tree fault.
pub mod source_groups_link_answers;

/// Writing the allow-list links and deleting their lines.
pub mod source_groups_write_uses_links;

/// The folded and lifted crate lists read from the lifts file.
pub mod source_groups_group_libraries;

/// The target folders the placement data,
/// the decided rows and the lifts file name,
pub mod source_groups_group_row_sources;

/// Every disagreement between the group record and its placement lists.
pub mod source_groups_group_check;

/// Gate unit and container caps and their refusal sentences.
pub mod gate_scope_caps;

/// Gate worktree,
/// log folder,
/// checkout search and environment answers.
pub mod gate_scope_paths;

/// Gate option names,
/// deadlines and caps read from a parsed command line.
pub mod gate_scope_arguments;

/// Gate labels,
/// local stamps and systemd unit names.
pub mod gate_scope_unit_name;

/// The one gate unit's task,
/// shell command and start arguments.
pub mod gate_scope_unit;

/// Bounded shell-free command starts and refusal sentences for gate commands.
pub mod gate_scope_run;

/// The injected unit-launch operation over the shared runner.
pub mod gate_scope_unit_launcher;

/// The package checks started beside one gate.
pub mod gate_scope_checks_start;

/// Image listing parsing and retention decisions for one gate build.
pub mod gate_scope_image_retention;

/// Removal of the gate image one build replaced.
pub mod gate_scope_replaced_image;

/// Starting one release gate as a transient systemd unit.
pub mod gate_scope_start;

/// Shared clap refusal wording for gate launch command lines.
pub mod gate_scope_cli_options;

/// The shared exit path of the gate commands.
pub mod gate_scope_gate_main;

/// The `native:gate` launch command.
pub mod gate_scope_launch;

/// Clap option table and refusal mapping for the main tip command.
pub mod gate_scope_main_tip_options;

/// The `native:gate:main-tip` command.
pub mod gate_scope_main_tip;

/// What:
///  The shared typed records of the gate container runner,
///  ID file,
///  process reader and gate command runner.
/// Why:
///  One role,
///  identity and outcome shape is passed between the runner,
///  hooks and records.
pub mod gate_child_types;

/// What:
///  The typed naming integration point for the gate container runner and ID file.
/// Why:
///  Naming is a concurrent module,
///  and this group consumes its values through this hook.
pub mod gate_child_naming_hook;

/// What:
///  The typed memory measurement integration point for a running gate container.
/// Why:
///  Measurement is a concurrent module,
///  and this group starts,
///  stops and reports its watch through this hook.
pub mod gate_child_memory_hook;

/// What:
///  The verification refusal type of the gate container client and ID file.
/// Why:
///  Callers distinguish an ordinary verification failure from a deadline stop by
///  its TypeScript class name.
pub mod gate_child_error;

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
///  One shell-free program run with a deadline,
///  process group,
///  bounded capture and cleanup.
/// Why:
///  The command runner and container client share one bounded start and stop.
pub mod gate_child_bounded_process;

/// What:
///  The bounded gate command runner and its refusal sentence.
/// Why:
///  Gate steps ask programs one bounded question and quote a failure's last lines.
pub mod gate_child_command_runner;

/// What:
///  The container ID file wait,
///  unreadable-file refusal and printed lines.
/// Why:
///  A container's ID must appear before its output so a person can stop it.
pub mod gate_child_container_id_file;

/// What:
///  The processes of one running gate container,
///  named and charged heaviest first.
/// Why:
///  A memory sample names the holders through this process reader.
pub mod gate_child_container_processes;

/// What:
///  The two containers of one gate run and the IDs each client reported.
/// Why:
///  The run records each container's role,
///  identity and ID file in suite-then-clippy order.
pub mod gate_child_run_containers;

/// What:
///  One gate container's run,
///  ID announcement,
///  memory kill line and forced removal.
/// Why:
///  A stopped client leaves its container running unless the runner removes it.
pub mod gate_child_container;

/// Node POSIX path join and relative results for the mover path rules.
pub mod source_move_model_node_paths;

/// Runtime constants and sentinels of the source move model.
pub mod source_move_model_constants;

/// Refusal class and typed failures of the source move model.
pub mod source_move_model_error;

/// JSON wire shape of the group record inside mover records.
pub mod source_move_model_group_wire;

/// Report records one source-folder move answers with.
pub mod source_move_model_report_records;

/// Plan,
/// option,
/// block,
/// path and undo records of the mover.
pub mod source_move_model_records;

/// Allow-list line options,
/// context and answer records.
pub mod source_move_model_allow_line_records;

/// Path helpers of the source-folder mover.
pub mod source_move_model_path_of_each_move;

/// Files one folder keeps,
/// with sidecars and staying placements.
pub mod source_move_model_files_a_folder_keeps;

/// Typed integration seams for sibling modules the model calls.
pub mod source_move_model_boundaries;

/// Target folder maps and nested-folder rewrite pairs of a move.
pub mod source_move_model_folder_paths_of_a_move;

/// Target tree block reader and checked line and word lookups.
pub mod source_move_model_reading_the_target_blocks;

/// Target folder files,
/// standing files and test-only mounted names.
pub mod source_move_model_files_a_target_folder_holds;

/// Placement reading with single-item proof and collision checks.
pub mod source_move_model_reading_the_placement;

/// Files one folder leaves,
/// read from its rows and placements.
pub mod source_move_model_files_a_folder_leaves;

/// Paths one source-folder move writes,
/// worked out before any write.
pub mod source_move_model_paths_a_move_writes;

/// Authoritative shared data model of the source-folder mover.
pub mod source_move_model;

/// Narrow source-move path records,
/// rewrites,
/// refinements and reference-facing spellings.
pub mod source_move_path_types;

/// Linear string matchers preserving literals,
/// attributes and byte offsets.
pub mod source_move_path_lexing;

/// POSIX path helpers shared by the source-move path rewrites.
pub mod source_move_path_paths;

/// Path pairs a move rewrites and the folders it carries away.
pub mod source_move_path_rewrites;

/// Include literals,
/// braced `use` prefixes,
/// `super::` paths and changed lines.
pub mod source_move_path_includes;

/// Braced `use` prefix rewrites for moved folders.
pub mod source_move_path_braced_uses;

/// `super::` sibling path rewrites for moved files.
pub mod source_move_path_super_rewrites;

/// Reading one file's text when it stands there.
pub mod source_move_path_file_reading;

/// Declared `#[path]` module pairs of placed files.
pub mod source_move_path_path_attributes_declared;

/// Rewrites of a moved file's `#[path]` values.
pub mod source_move_path_path_attributes_of_file;

/// Folder spellings a file writes and folder module chains.
pub mod source_move_path_spellings;

/// Folder disagreement refusals,
/// renamed-use preservation and whole-path replacement.
pub mod source_move_path_folder_twice;

/// Test-file predicate and production text readers.
pub mod source_move_path_production_text;

/// Files a move rewrites,
/// level moves and source texts.
pub mod source_move_path_files_to_rewrite;

/// One file's single path-rewriting pass.
pub mod source_move_path_rewrite_text;

/// Every file's rewritten text after a move with typed collaborator points.
pub mod source_move_path_new_text_types;

/// Every file's rewritten text after a move.
pub mod source_move_path_new_text;

/// Typed failures of the source move apply family.
pub mod source_move_apply_error;

/// Failed process exit code and output tail helpers.
pub mod source_move_apply_process_error;

/// Node path spelling helpers for the source move apply family.
pub mod source_move_apply_paths;

/// Narrow option and Git context records of the source move apply family.
pub mod source_move_apply_options;

/// Folder planning and presence checks for applying a move.
pub mod source_move_apply_folders;

/// Reading one file's text or its missing answer.
pub mod source_move_apply_texts;

/// Git command boundary with an injected backend.
pub mod source_move_apply_git_command;

/// Shared Git boundary wrapper for commit helpers.
pub mod source_move_apply_commit_paths_git_boundary;

/// Bounded check command boundary.
pub mod source_move_apply_check;

/// Narrow apply plan records and integration traits.
pub mod source_move_apply_plan_types;

/// Refusing a move from an uncommitted tree.
pub mod source_move_apply_refuse_dirty_tree;

/// Repository paths,
/// emptied folders and staging.
pub mod source_move_apply_commit_paths;

/// Uncommitted-path refusal,
/// unstaging and committing.
pub mod source_move_apply_commit;

/// Undo log recording and restoring move writes.
pub mod source_move_apply_undo_log;

/// Every path an apply plan writes in touch order.
pub mod source_move_apply_written_paths;

/// Rename and link re-aiming step of plan application.
pub mod source_move_apply_plan_moves;

/// Text,
/// list,
/// removal,
/// folder and link steps of plan application.
pub mod source_move_apply_plan_files;

/// Applying a plan to a disposable crate root.
pub mod source_move_apply_plan;

/// Bounded formatter run over written Rust files.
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
pub mod source_layout_node_paths;

/// The source layout refusal classes and the failures a layout read propagates.
pub mod source_layout_error;

/// Reading `[lib]` and `[[bin]]` paths and the edition from a manifest.
pub mod source_layout_manifest_paths;

/// The no-link source tree walk in UTF-16 code-unit order.
pub mod source_layout_source_tree;

/// The planning data's crate names and the program crate's own name.
pub mod source_layout_crate_names;

/// The one source folder every manifest target path shares.
pub mod source_layout_source_folder;

/// The lifted and folded crate lists of the libraries file.
pub mod source_layout_lifted_crates;

/// The program crate's name,
/// source root and edition read from the layout files.
pub mod source_layout;

/// Finding one Rust module's file by the module's own name.
pub mod source_layout_rust_module;

/// The configuration block parser for JSONC linter configuration text.
pub mod source_layout_jsonc_configuration;

/// One lifted package's layout block and its two rules' faults.
pub mod source_layout_layout_block;

/// The repository linter configuration's layout block reading.
pub mod source_layout_layout_blocks;

/// The typed failure of the repair layout readers.
pub mod source_layout_repair_error;

/// The lifted libraries' own sources under their package folders.
pub mod source_layout_lifted_library_sources;

/// The shared placement facts the repair layout readers need.
pub mod source_layout_repair_placement;

/// The repair library's test files and their module names.
pub mod source_layout_repair_library_tests;

/// Placing crate files named by their own file names.
pub mod source_layout_repair_placings;

/// Release records and pinned tool versions the rented machine scripts install.
pub mod remote_prepare_release_types;

/// Constants of the releases a rented machine downloads and installs.
pub mod remote_prepare_downloaded_release_constants;

/// Install lines for manual pages,
/// git-lfs,
/// pnpm,
/// Pants,
/// the launcher and OpenSSH.
pub mod remote_prepare_downloaded_release_lines;

/// Machine paths,
/// releases and packages the rented preparation and gate scripts name.
pub mod remote_prepare_machine_constants;

/// Shell lines that download,
/// verify and prepare a running kernel's source tree.
pub mod remote_prepare_kernel_source_lines;

/// The everyday preparation script a rented machine runs before compiling this crate.
pub mod remote_prepare_prepare_script;

/// The locked tool releases read from chromapm.lock.json.
pub mod remote_prepare_machine_pins;

/// The extra gate preparation script a rented machine runs for a whole gate.
pub mod remote_prepare_gate_prepare_script;

/// A bounded shell-free host command and its gate-style refusal sentences.
pub mod remote_prepare_gate_command;

/// Account,
/// check and path words the rented gate scripts repeat.
pub mod remote_prepare_gate_script_words;

/// The tree-laying lines of the gate scripts,
/// archive or fetched commit.
pub mod remote_prepare_gate_tree_lines;

/// Sampler,
/// timeline mark and detached check-start lines of the gate scripts.
pub mod remote_prepare_gate_check_lines;

/// The whole-gate and checks-only scripts a rented machine runs.
pub mod remote_prepare_gate_scripts;

/// Snapshot entries and worktree-relative names for the worktree archive.
pub mod remote_prepare_snapshot_entries;

/// Host command seam and typed refusals for pushing snapshots.
pub mod remote_prepare_snapshot_host;

/// The worktree archive a rented machine receives when its remote cannot be fetched.
pub mod remote_prepare_worktree_snapshot;

/// The tracked-worktree archive a rented gate receives when its remote cannot be fetched.
pub mod remote_prepare_gate_snapshot;

/// The four PID-namespace controls,
/// marks and control program words.
pub mod remote_prepare_pid_control_words;

/// Reading one nextest call's answer for a PID-namespace control and running all four.
pub mod remote_prepare_pid_controls;

/// The NativeVerificationError refusal type of the image helpers.
pub mod remote_prepare_verification_error;

/// Running one verification command and turning failures into a typed refusal.
pub mod remote_prepare_verification_command;

/// One rented gate step's report line and timing.
pub mod remote_prepare_gate_step;

/// Container limits and podman argument arrays for the rented gate's containers.
pub mod remote_prepare_gate_images_bounds;

/// Pulling the CachyOS base image and reading the local copy the host holds.
pub mod remote_prepare_gate_images_pull;

/// Ensuring the derived gate base image exists for the pulled CachyOS base.
pub mod remote_prepare_gate_images_base;

/// Building the derived gate base image and reporting its stage.
pub mod remote_prepare_gate_images_derived;

/// Writing the Cargo dependency stand-in tree for the test image build context.
pub mod remote_prepare_gate_images_stubs;

/// Vendoring locked Cargo dependencies into the test image build context.
pub mod remote_prepare_gate_images_vendor;

/// Filling the test image's build context and writing its Containerfile.
pub mod remote_prepare_gate_images_context;

/// Building the rented gate's test image and its public image helpers.
pub mod remote_prepare_gate_images;

/// The fuzz sidecar compile lines the check action runs.
pub mod remote_prepare_sidecar_check;

/// The rented gate refusal type with its stable class name.
pub mod remote_verdict_error;

/// Constant names from the gate script module this group reads.
pub mod remote_verdict_script_constants;

/// The terminal and clock seam of a rented gate call.
pub mod remote_verdict_console;

/// Step reports and stage lines of a rented gate run.
pub mod remote_verdict_step;

/// Gate evidence paths and file-size lines.
pub mod remote_verdict_evidence;

/// Check answer lines and whole-gate verdict.
pub mod remote_verdict_verdict;

/// Typed machine and preparation operations for the gate run module.
pub mod remote_verdict_machine_operations;

/// Typed podman,
/// image and toolchain operations for the gate program.
pub mod remote_verdict_program_operations;

/// Gate preparation,
/// script run and machine file reads.
pub mod remote_verdict_run;

/// Container bounds and argument helpers of the gate program.
pub mod remote_verdict_program_bounds;

/// The gate program lifecycle on a rented machine.
pub mod remote_verdict_program;

/// Reading a gate call's files,
/// printing its report and verdict.
pub mod remote_verdict_gate_report;

/// One whole rented gate call and its verdict.
pub mod remote_verdict_gate;

/// Process and random-token helpers of the production integrations.
pub mod remote_verdict_production_process;

/// Production machine operations of the rented gate command.
pub mod remote_verdict_production_machine;

/// Whole-second conversion and refusal mappings of the production machine binding.
pub mod remote_verification_machine_binding_helpers;

/// Production interrupt watch of the rented gate command.
pub mod remote_verification_machine_interrupt_watch;

/// Production gate program operations.
pub mod remote_verdict_production_program;

/// Shell-free host command execution for the gate program.
pub mod remote_verification_program_command;

/// Production layer adapters behind the gate program operations.
pub mod remote_verification_program_layers;

/// The live steps one guest driver holds and the watch a signal ends.
pub mod guest_execution_live_steps;

/// The production signal backend and process-wide live-step holds.
pub mod guest_execution_live_steps_process;

/// Bounded waits for a grouped child through the shared supervisor.
pub mod guest_execution_program_runner_wait;

/// The create,
/// prepare,
/// work and destroy lifecycle of a whole guest run.
pub mod guest_execution_whole_run;

/// The injectable program runner and its shared-supervisor implementation.
pub mod guest_execution_program_runner;

/// The step and host command helpers over the injectable runner.
pub mod guest_execution_step_commands;

/// Host commands,
/// recipe steps and the checkout snapshot push.
pub mod guest_execution_host_command;

/// The hooks connecting guest CLI options,
/// backend words,
/// script arguments,
/// shared folders and detached completion.
pub mod guest_execution_guest_cli_hooks;

/// Detached script completion through the run's real `mvm` readers.
pub mod guest_execution_guest_cli_completion;

/// Ordered string maps and sets matching JavaScript insertion order.
pub mod source_move_allow_collections;

/// Typed allow-list change set and narrow input records.
pub mod source_move_allow_model;

/// Allow-list refusal type and word reader.
pub mod source_move_allow_refusal;

/// Path spelling and ordering helpers for the allow-list port.
pub mod source_move_allow_paths;

/// Production-text,
/// folder-name and entry-walking readers.
pub mod source_move_allow_source_text;

/// Crate-path scanners for uses and moved item names.
pub mod source_move_allow_scan;

/// Shared path,
/// text and scanner helpers for the allow-list port.
pub mod source_move_allow_text;

/// Allow-list line proofs and the refusal sentence.
pub mod source_move_allow_proof;

/// The folders a allow-list line names.
pub mod source_move_allow_folders;

/// Use proofs and split use lines.
pub mod source_move_allow_use_proof;

/// Summary-missing line expansion.
pub mod source_move_allow_summary_missing;

/// Per-line allow-list context.
pub mod source_move_allow_context;

/// Allow-list branch for a nested folder.
pub mod source_move_allow_folder_named;

/// Group,
/// summary and group-file allow-list branches.
pub mod source_move_allow_group_lines;

/// Link and glob allow-list branches.
pub mod source_move_allow_link_lines;

/// Missing-link allow-list branches.
pub mod source_move_allow_missing_lines;

/// Two-ended allow-list line branch.
pub mod source_move_allow_two_ended;

/// Allow-list line dispatch.
pub mod source_move_allow_lines;

/// Post-move folder graph,
/// loop walk and line counts.
pub mod source_move_allow_graph;

/// Allow-list reconciliation and stale-line refusal.
pub mod source_move_allow_reconcile;

/// Allow-list planning and report generation.
pub mod source_move_allow_plan;

/// Typed visibility,
/// link and refusal inputs and answers.
pub mod source_move_visibility_types;

/// Regex-free visibility,
/// declaration and word-boundary scanners.
pub mod source_move_visibility_rust_scanner;

/// POSIX path arithmetic and link-target resolution.
pub mod source_move_visibility_source_paths;

/// Narrow Rust item declarations read from one text.
pub mod source_move_visibility_narrow_items;

/// Restricted Rust fields and their owning types.
pub mod source_move_visibility_restricted_fields;

/// A moved file text with proved narrow items widened.
pub mod source_move_visibility_widened_text;

/// Every widening read from a crate tree and its summary.
pub mod source_move_visibility_widenings_of_move;

/// Source-root folders and folder entry names without following links.
pub mod source_move_visibility_source_tree;

/// Folders used by rewritten source text.
pub mod source_move_visibility_links_of_a_move;

/// Links of a standing folder whose files partly leave.
pub mod source_move_visibility_links_of_files_leaving;

/// Links a move renames,
/// makes and removes.
pub mod source_move_visibility_link_moves;

/// Collisions and retired-index refusals before a first write.
pub mod source_move_visibility_taken_targets;

/// Already-aimed links,
/// taken link names and symlink tests.
pub mod source_move_visibility_link_targets;

/// Narrow report view traits read by the source-move sweep and runner printers.
pub mod source_move_sweep_report_views;

/// The typed boundary failure and refusal classification of the source-move sweep.
pub mod source_move_sweep_failure;

/// Entry existence and folder name filesystem probes for the source-move sweep.
pub mod source_move_sweep_paths;

/// The sweep command's parsed words and defaults.
pub mod source_move_sweep_options;

/// The folders standing under a source root and the folders a sweep reads.
pub mod source_move_sweep_folders_standing;

/// The visited and unnamed folder lists of one sweep.
pub mod source_move_sweep_folders_visits;

/// The `uses/` graph and bottom-first folder order of one sweep.
pub mod source_move_sweep_order;

/// The target folders of the data and already-at-target check.
pub mod source_move_sweep_folders_placed;

/// Typed boundary values and callbacks connecting concrete movers.
pub mod source_move_sweep_boundary;

/// Everything a sweep reads before its first folder moves.
pub mod source_move_sweep_reading;

/// The walk over one sweep's folders,
/// one move at a time.
pub mod source_move_sweep_walk;

/// What one every-folder run prints and its failure decision.
pub mod source_move_sweep_printing;

/// What one file-keyed run prints.
pub mod source_move_sweep_file_report;

/// What one single-folder run prints.
pub mod source_move_sweep_folder_report;

/// The file-keyed runner's parsed words and `clap` parser.
pub mod source_move_sweep_file_words;

/// The file-keyed runner with typed move and guard callbacks.
pub mod source_move_sweep_file_runner;

/// The single-folder runner's parsed words and `clap` parser.
pub mod source_move_sweep_folder_runner;

/// The every-folder command with typed move and guard callbacks.
pub mod source_move_sweep_command;

/// Shared defaults and unconnected-operation helpers for the source-move binaries.
pub mod source_move_sweep_binary;

/// Error types shared by the rented machine controls.
pub mod remote_machine_error;

/// Host and machine path layout used by rented machine action scripts.
pub mod remote_machine_layout;

/// Action words,
/// fail modes and shell word lines.
pub mod remote_machine_action_words;

/// Guest action script,
/// tree manifests and memory sampler lines.
pub mod remote_machine_script;

/// Log page lines,
/// memory sample lines and peak memory.
pub mod remote_machine_log_pages;

/// Per-call log names inside a machine's shared folder.
pub mod remote_machine_log_names;

/// Deletion request lines and the interrupt notice watch.
pub mod remote_machine_interrupt_notice;

/// Rented machine options and account wrapping.
pub mod remote_machine_options;

/// Machine prefix checks and printed round sentences.
pub mod remote_machine_machines_of_a_round;

/// Injected external program runner and its bounded CLI adapter.
pub mod remote_machine_program_runner;

/// Backend listing reads and listing refusal sentences.
pub mod remote_machine_listing;

/// One guest recipe step through the injected runner.
pub mod remote_machine_recipe_step;

/// The check and Clippy actions in one rented container.
pub mod remote_machine_container_action;

/// One round's create over the injected runner.
pub mod remote_machine_create;

/// One round's destroy over the injected runner.
pub mod remote_machine_destroy;

/// Pinned tool releases read from the repository lockfile.
pub mod remote_machine_pins;

/// Log page reading and the bounded follow wait.
pub mod remote_machine_log_follow;

/// Detached script start through the injected runner.
pub mod remote_machine_detached;

/// Per-step orchestration of one rented machine call.
pub mod remote_machine_steps;

/// Peak memory reading from the machine samples.
pub mod remote_machine_peak_memory;

/// One complete rented machine call and its integration hooks.
pub mod remote_machine_main;

/// Snapshot host commands over the injected rented machine runner.
pub mod remote_machine_hooks_snapshot_hosts;

/// Production preparation and worktree snapshot hooks of a rented machine call.
pub mod remote_machine_hooks_production;

/// The verification refusal type shared by the ported gate checks modules.
pub mod gate_checks_error;

/// Bounded gate command runs,
/// outcomes and refusal sentences.
pub mod gate_checks_command;

/// The gate's two checks started and judged together.
pub mod gate_checks_pair;

/// The shared gate command exit path and line printer.
pub mod gate_checks_main;

/// Scope caps validation for a gate's checks unit.
pub mod gate_checks_caps;

/// Starting a gate's checks unit beside a gate.
pub mod gate_checks_start;

/// Pass one test selection for a two-pass mutation campaign.
pub mod gate_checks_pass_one;

/// Injected layers,
/// build context and path layout for the test base images.
pub mod gate_checks_test_base_layers;

/// Test base image pull,
/// inspect,
/// build and reuse decisions.
pub mod gate_checks_test_base_image;

/// The gate and end-to-end base image entry points and lock lookup.
pub mod gate_checks_test_base;

/// The gate base image download-step control runner.
pub mod gate_checks_test_base_download_control;

/// Clap command line types of the gate checks wrapper.
pub mod gate_checks_wrapper_cli;

/// The unbound wrapper layers that refuse every operation.
pub mod gate_checks_wrapper_unbound;

/// Parse and dispatch adapter for the ported gate checks operations.
pub mod gate_checks_wrapper;

/// Live execution layers for the test base,
/// pass one test selection and gate commands.
pub mod gate_live_base;

/// What:
///  The live implementation of the wrapper's layer record.
/// Why:
///  The standalone check_wrapper binary binds these layers for its operations.
pub mod gate_live_wrapper;

/// What:
///  The paths,
///  environment and programs one live gate run uses.
/// Why:
///  The binary derives them from its working directory while controls choose a disposable repository.
pub mod gate_live_wrapper_configuration;

/// What:
///  The typed refusals of the assembled live gate entry point.
/// Why:
///  Each refusal carries the TypeScript error class name and exact sentence.
pub mod gate_live_wrapper_error;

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

/// The typed refusal of a rented branch check with its class name and sentence.
pub mod remote_branch_error;

/// The supported known-failure pattern forms of a branch settings file.
pub mod remote_branch_pattern;

/// The printed lines of a rented branch check.
pub mod remote_branch_lines;

/// Machine text masking of one rented step's output.
pub mod remote_branch_mask_text;

/// Masking and judging one rented step's output.
pub mod remote_branch_mask;

/// The settings file one rented branch check reads.
pub mod remote_branch_settings;

/// Task words,
/// log names and the account-full test of a branch step.
pub mod remote_branch_task;

/// The typed command seam for Git,
/// rented tasks,
/// prefix listings and landing.
pub mod remote_branch_commands;

/// The branch worktree lookup,
/// creation,
/// removal and file checks.
pub mod remote_branch_worktree;

/// Worktree cleanliness,
/// main merge,
/// head reading and branch publication.
pub mod remote_branch_branching;

/// Landing command selection,
/// log writing and summary printing.
pub mod remote_branch_landing;

/// Machine prefix destroy and listing proof at the end of a branch check.
pub mod remote_branch_cleanup;

/// One rented branch step with account-full wait,
/// log and printed line.
pub mod remote_branch_step;

/// The caller options,
/// clock,
/// sleep and default root of one branch check.
pub mod remote_branch_options;

/// The branch check orchestration equivalent to `native:rented:branch`.
pub mod remote_branch;

/// The typed refusals of the shared crate-split source readers.
pub mod split_placement_inputs_error;

/// The reading context,
/// source record,
/// round reading shapes and constants shared by the crate-split rounds.
pub mod split_placement_inputs_reading;

/// The shared JSON object guard,
/// member lookup and placement row reader.
pub mod split_placement_inputs_data_shapes;

/// The crate source walk and file or folder questions shared by the rounds.
pub mod split_placement_inputs_sources;

/// The decided row reader over `layout-placement/decided`.
pub mod split_placement_inputs_decided_rows;

/// The program folder group reader over the plan's `program_groups` map.
pub mod split_placement_inputs_groups_of_program_folders;

/// The public surface re-exporting the shared crate-split reader contracts.
pub mod split_placement_inputs;

/// The typed folder and command refusals of the split scan and linter rounds.
pub mod split_scan_and_linter_rounds_error;

/// The linter finding record and standard-output parser.
pub mod split_scan_and_linter_rounds_linter_findings;

/// The folders handed to the linter and the lifted Rust source count.
pub mod split_scan_and_linter_rounds_linter_folders;

/// Round four's call-shape reading.
pub mod split_scan_and_linter_rounds_round_four;

/// The typed linter runner seam and shared supervisor default.
pub mod split_scan_and_linter_rounds_linter_runner;

/// Round two's linter reading and its injected-runner entry.
pub mod split_scan_and_linter_rounds_round_two;

/// The public surface re-exporting the split scan and linter round contracts.
pub mod split_scan_and_linter_rounds;

/// Names,
/// quotes,
/// dotted paths and inline-table fields of a manifest.
pub mod split_manifest_syntax_names;

/// Dependency table and section header reading for a manifest.
pub mod split_manifest_syntax_tables;

/// Walked entries,
/// line entries and package answers of a manifest table.
pub mod split_manifest_syntax_entries;

/// Dependency entries of a manifest's own dependency tables.
pub mod split_manifest_syntax_lines;

/// Package names and path dependency facts read from a manifest.
pub mod split_manifest_syntax_paths;

/// Public manifest dependency grammar exports for the crate-split readings.
pub mod split_manifest_syntax;

/// The plain refusal shared by the lifted crate names readers.
pub mod split_lifted_crate_names_error;

/// One text folded onto one line with whitespace runs as single spaces.
pub mod split_lifted_crate_names_one_line;

/// JavaScript object shape and value ordering over the order-preserving JSON tree.
pub mod split_lifted_crate_names_json_object_values;

/// The plan's lifted and folded library lists,
/// read as an answer or a refusal.
pub mod split_lifted_crate_names_lifted_libraries;

/// The folder,
/// manifest,
/// crate name and Rust path of one lifted library.
pub mod split_lifted_crate_names_library_names;

/// The sentences rounds 10 and 11 print about a library's lift.
pub mod split_lifted_crate_names_sentences;

/// Every standing lifted package with its two layout allow lists.
pub mod split_lifted_crate_names_standing_packages;

/// The line,
/// name,
/// path and folding readers the split's syntax scans share.
pub mod split_syntax_in_code_lines;

/// Literal and comment pieces of one text and the end of a block comment.
pub mod split_syntax_in_code_pieces;

/// Held comments,
/// line-comment runs and block-comment margins of one text.
pub mod split_syntax_in_code_comments;

/// Item declarations,
/// declaration positions and declared item names of one code text.
pub mod split_syntax_in_code_declarations;

/// Line declarations,
/// field and parameter scans,
/// re-export paths and code blanking.
pub mod split_syntax_in_code_scans;

/// Inline module bodies,
/// declared item names and published imports of one text.
pub mod split_module_exports_inline_modules_in_a_text;

/// Whether a re-export path stays inside the inline module bodies of one file.
pub mod split_module_exports_whether_a_path_stays_inside_a_body;

/// The characters a Rust path is written with,
/// name runs and the UTF-16 and byte position conversions.
pub mod split_rust_path_tokens_characters;

/// Which comment holds one place of a text,
/// where that comment ends and whether a star is a block comment margin.
pub mod split_rust_path_tokens_comment_places;

/// The entries of one `use` brace list,
/// with nested lists,
/// globs,
/// aliases and comment limits.
pub mod split_rust_path_tokens_entries;

/// The `crate::`,
/// `self::` and `super::` paths one text writes,
/// including each brace list entry as its own path.
pub mod split_rust_path_tokens_paths_in_text;

/// Split placement destination target folder keys and standing paths.
pub mod split_placement_destinations_target_folder_rules;

/// Split placement destination index,
/// split rule and one-target lookup.
pub mod split_placement_destinations_placement_index;

/// Split placement destination row lookup in the placement order.
pub mod split_placement_destinations_row_lookup;

/// Split placement destination reporting and crate folding.
pub mod split_placement_destinations_reporting;

/// Split placement destination row and doubled-place fault checks.
pub mod split_placement_destinations_faults;

/// Public facade of the split placement destination rules.
pub mod split_placement_destinations;

/// The line and path helpers the split printed manifest names readers share.
pub mod split_printed_manifest_names_text_and_paths;

/// The typed refusal of the split printed manifest names reading.
pub mod split_printed_manifest_names_reading_error;

/// The published-name list and module paths of the crate's source files.
pub mod split_printed_manifest_names_published_names;

/// The code-region boundary,
/// signature,
/// parameter and call readers of byte tests.
pub mod split_printed_manifest_names_byte_test_code_regions;

/// The byte-test declarations one source text holds.
pub mod split_printed_manifest_names_byte_test_declarations;

/// The narrow boundary to the existing crate-split placement modules.
pub mod split_printed_manifest_names_placement;

/// The lifted-library file filter of round eight.
pub mod split_printed_manifest_names_round_eight_libraries;

/// The byte-test reading of round eight and its printed clauses.
pub mod split_printed_manifest_names_round_eight_byte_test_reading;

/// The round eight line of the crate split.
pub mod split_printed_manifest_names_round_eight;

/// What:
///  The crate source walk record and shared names of the split's source readings.
/// Why:
///  Every source path,
///  standing,
///  subject and target folder reading shares them.
pub mod split_rust_source_paths_sources;

/// What:
///  Source path names,
///  module chains and the crate each file belongs to.
/// Why:
///  Split readings name files by their path under `src` and follow declarations.
pub mod split_rust_source_paths_paths;

/// What:
///  The modules standing in each source folder of the crate.
/// Why:
///  The split rule joins a module with placed modules in its own folder.
pub mod split_rust_source_paths_standing;

/// What:
///  The files each source declares through `#[path]` and an index's `mod` lines.
/// Why:
///  Sidecar subjects and placement readings read declarations from source text.
pub mod split_rust_source_paths_declarations;

/// What:
///  Sidecar subjects and the test target roots the manifest names.
/// Why:
///  A sidecar follows its declaring file while a test target takes its own row.
pub mod split_rust_source_paths_sidecar_subjects;

/// What:
///  Where each target folder of the plan's data stands after the move.
/// Why:
///  A row's folder name is compared at the shelf path or lifted spelled folder.
pub mod split_rust_source_paths_target_folders;

/// What:
///  The tree facts and mover reading one placement is handed.
/// Why:
///  A placing combines the plan's data with the tree's own standing and subjects.
pub mod split_rust_source_paths_placement_facts;

/// What:
///  The public facade of the split rust source path modules.
/// Why:
///  One import reaches every reusable record and function this group ported.
pub mod split_rust_source_paths;

/// What:
///  The refusal of reading the placement data and its tree facts.
/// Why:
///  Callers branch on the TypeScript error name,
///  sentence,
///  code and path.
pub mod split_placement_tree_error;

/// What:
///  The planning placement rows and folder target strings readers.
/// Why:
///  The placement data reading keeps JavaScript entry order while it walks.
pub mod split_placement_tree_placement_data_rows;

/// What:
///  The walked tree facts one placement reading is handed.
/// Why:
///  Standing modules,
///  sidecar subjects and `#[path]` declarers come from one walk.
pub mod split_placement_tree_tree_facts;

/// What:
///  Each source folder's own files and its files with every folder below it.
/// Why:
///  A sidecar subject reads a folder's own files and an index split reads its descendants.
pub mod split_placement_tree_files_of_each_folder;

/// What:
///  The plan's placement data joined with the tree facts and mover reading.
/// Why:
///  One call reads every map and fact a placement reading is handed.
pub mod split_placement_tree_placement_data;

/// What:
///  The public facade of the split placement tree modules.
/// Why:
///  Follow-up placement rules import one module for the tree and data readings.
pub mod split_placement_tree;

/// The level the plan's path keys carry and the key spelling checks.
pub mod split_file_placement_level;

/// The placement rule,
/// answer,
/// refusal and prepared folder file record.
pub mod split_file_placement_types;

/// The folders the plan names as target folders.
pub mod split_file_placement_target_folders;

/// The mover's one rule for an old index or a sidecar.
pub mod split_file_placement_mover_rule;

/// One file's placement over the plan's rows and the tree's facts.
pub mod split_file_placement_placements;

/// Public facade of the split file placement reading.
pub mod split_file_placement;

/// The target folder paths the sidecar and old-index checks compare.
pub mod split_sidecar_positions_target_folders;

/// The sidecar and old-index reading.
pub mod split_sidecar_positions_leftovers;

/// The input source walk conversion for the tree facts readers.
pub mod split_sidecar_positions_tree_sources;

/// The round-seven refusal type and its wrapped errors.
pub mod split_sidecar_positions_round_seven_error;

/// Round seven over the placement tree and placement reading.
pub mod split_sidecar_positions_round_seven;

/// Public facade of the split sidecar positions group.
pub mod split_sidecar_positions;

/// What:
///  The crate order,
///  crate spelling,
///  program and order predicates and module path resolution.
/// Why:
///  Library use readings share these answers for crate names and module chains.
pub mod split_library_code_uses_library_uses;

/// What:
///  The paths one text writes by a split crate's own name.
/// Why:
///  A lifted library's file reaches another crate through its written crate name.
pub mod split_library_code_uses_crate_names_in_a_text;

/// What:
///  The use categories,
///  path beginnings,
///  labels and count readouts of the library code use reading.
/// Why:
///  Counted path records and their printed lines share one shape.
pub mod split_library_code_uses_library_path_counts;

/// What:
///  The counted paths of one program-crate file and one lifted library file.
/// Why:
///  Round five assigns each path its use from the file's own place.
pub mod split_library_code_uses_library_file_uses;

/// What:
///  The public facade of the split library code use modules.
/// Why:
///  One import reaches every reusable record and function this group ported.
pub mod split_library_code_uses;

/// The library manifest path and tree-relative name helpers of the crate split.
/// Why:
///  Round thirteen and the manifest uses reading share these two path facts.
pub mod split_dependency_uses_library_and_folder_readings;

/// The forbidden dependency entries of each standing lifted library's manifest.
/// Why:
///  Round five counts manifest entries that name the program or a below library.
pub mod split_dependency_uses_library_manifest_uses;

/// The crate each lifted library's own package holds as its files declare it.
/// Why:
///  Round five resolves lifted crate paths against these module chains and items.
pub mod split_dependency_uses_lifted_crates;

/// The public facade of the split dependency uses modules.
/// Why:
///  One import reaches every reusable record and function this group ported.
pub mod split_dependency_uses;

/// The lifted libraries' own sources read with the shared crate-split readers.
pub mod split_library_source_rounds_lifted_sources;

/// Counting the re-export lines one file writes outside its inline bodies.
pub mod split_library_source_rounds_re_export_lines;

/// Round one:
/// the named step 2 changes read as item declarations.
pub mod split_library_source_rounds_round_one;

/// Round six:
/// re-export lines outside a mod.rs in crate and lifted packages.
pub mod split_library_source_rounds_round_six;

/// Round twelve:
/// the unbounded wait ledger in program and lifted packages.
pub mod split_library_source_rounds_round_twelve;

/// Public facade of the split library source rounds group.
pub mod split_library_source_rounds;

/// What:
///  The program package names a lifted package may not depend on.
/// Why:
///  Lifted package manifests and files are checked against names read from the
///  program's own manifest and the plan's folded list.
pub mod split_package_contents_program_packages;

/// What:
///  The page,
///  task file,
///  dependency checks and program path check of one lifted package.
/// Why:
///  Step ten of the crate split asks these package facts of every lift.
pub mod split_package_contents_package_facts;

/// What:
///  How many Rust sources one lifted library's package holds.
/// Why:
///  A lift that wrote no source of its own is not done.
pub mod split_package_contents_package_source_count;

/// What:
///  One sentence for each lifted package fact that does not hold.
/// Why:
///  Round lines print every package fault in one stable order.
pub mod split_package_contents_why_package_falls_short;

/// What:
///  The public facade of the split package contents readers.
/// Why:
///  One import reaches every record and function this group ported.
pub mod split_package_contents;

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

/// What:
///  The top-level live gate checks pair call and public input contract.
/// Why:
///  One call binds the check pair runner to the actual gate container runner.
pub mod gate_live_pair;

/// What:
///  Typed refusals of the gate live test image build path.
/// Why:
///  The recorded corpus compares captured error class names and sentences.
pub mod gate_live_build_error;

/// What:
///  Caller inputs and observed results of the gate live test image build path.
/// Why:
///  The assembled operation takes typed paths,
///  limits,
///  base identity and programs.
pub mod gate_live_build_types;

/// What:
///  Bounded listing and cleanup of the gate image a build replaced.
/// Why:
///  Only the untagged image this build replaced is removed,
///  with its printed line.
pub mod gate_live_build_image_cleanup;

/// What:
///  Disposable build context preparation for the gate live test image.
/// Why:
///  It copies the source snapshot,
///  writes stand-ins,
///  vendors and writes the Containerfile.
pub mod gate_live_build_context_preparation;

/// What:
///  Assembled gate live test image build,
///  inspection and cleanup operation.
/// Why:
///  This is the callable Rust path for test-native-container.ts's image build.
pub mod gate_live_build_test_image;

/// What:
///  The typed refusals of the concurrent end-to-end image runner.
/// Why:
///  Captured rejection cases compare the TypeScript error class name and sentence.
pub mod concurrent_image_error;

/// What:
///  The command line and environment options of the concurrent image runner.
/// Why:
///  Base,
///  image and run actions share the captured limit flags and usage refusal.
pub mod concurrent_image_arguments;

/// What:
///  The monotonic clock seam of the concurrent image runner.
/// Why:
///  The base action prints elapsed seconds and tests inject a fixed reading.
pub mod concurrent_image_clock;

/// What:
///  The typed request and rendered native Containerfile of the concurrent image runner.
/// Why:
///  All actions share one injected request record and image naming text.
pub mod concurrent_image_request;

/// What:
///  The typed host command and context layer of the concurrent image runner.
/// Why:
///  Production uses the shared supervisor while tests record inert commands.
pub mod concurrent_image_layers;

/// What:
///  The base,
///  image and run actions of the concurrent end-to-end suite runner.
/// Why:
///  The Rust equivalent of the host runner starts its suite consumer through a typed choice.
pub mod concurrent_image_actions;

/// Share the image build,
/// command environment and process exit path between consumers.
pub mod concurrent_image_host;

/// What:
///  The typed refusals of the program dependency lines and round thirteen
///  readers.
/// Why:
///  Manifest,
///  placement and source refusals share one error channel.
pub mod split_program_dependencies_error;

/// What:
///  The typed records the program dependency lines reading returns.
/// Why:
///  Follow-up bindings read lines,
///  files and counts through public records.
pub mod split_program_dependencies_types;

/// What:
///  The crate path writers and lifted crate map reader.
/// Why:
///  Round thirteen asks one word-boundary path predicate for every crate.
pub mod split_program_dependencies_crate_paths;

/// What:
///  The program files and the lifted libraries' files one placing gives.
/// Why:
///  Both sides of the split come from one placement and source walk.
pub mod split_program_dependencies_two_sides;

/// What:
///  The taken crate map and the manifest lines that must go.
/// Why:
///  Round thirteen reads which crates the libraries took from the files.
pub mod split_program_dependencies_line_lists;

/// What:
///  The dependency lines the program's manifest keeps or owes.
/// Why:
///  The manifest is read once for both questions round thirteen asks.
pub mod split_program_dependencies_program_keeps;

/// What:
///  Round thirteen of the crate split.
/// Why:
///  Step eleven keeps the program crate's own sections and dependencies.
pub mod split_program_dependencies_round_thirteen;

/// What:
///  The public facade of the program dependency lines and round thirteen
///  group.
/// Why:
///  One import reaches every record and function this group ported.
pub mod split_program_dependencies;

/// What:
///  The refusals of reading a library's lifted paths and lift state.
/// Why:
///  Callers branch on the TypeScript class name and print one sentence.
pub mod split_lifted_path_claims_error;

/// What:
///  The public records of a lifted library's path claims.
/// Why:
///  Follow-up rounds bind to these typed records.
pub mod split_lifted_path_claims_types;

/// What:
///  The conversions into the existing tree facts and declarations readers.
/// Why:
///  One conversion serves every lifted path reading.
pub mod split_lifted_path_claims_conversions;

/// What:
///  The target path,
///  sentence and missing-file shapes of a lifted file claim.
/// Why:
///  These pure shapes answer where a row puts a file and how a line speaks.
pub mod split_lifted_path_claims_shapes;

/// What:
///  The sidecar path a library's package keeps beside its subject.
/// Why:
///  A sidecar the lift lost still has an expected path.
pub mod split_lifted_path_claims_sidecars;

/// What:
///  Every path a lifted library's files must stand at.
/// Why:
///  A lift compares its files with every row and declaration.
pub mod split_lifted_path_claims_expected_files;

/// What:
///  The paths one lift owes and the paths no file stands at.
/// Why:
///  Round eleven reads the paths a lift wrote.
pub mod split_lifted_path_claims_owed;

/// What:
///  The program manifest dependency check and program files naming a crate.
/// Why:
///  Both read one library's crate name out of the program's text.
pub mod split_lifted_path_claims_manifest_names;

/// What:
///  Whether each lifted library has left the program crate.
/// Why:
///  Rounds 3,
///  9,
///  10 and 11 read one record per library.
pub mod split_lifted_path_claims_readings;

/// The public facade of the split lifted path claims group.
/// Why:
///  One import reaches every record and function this group ported.
pub mod split_lifted_path_claims;

/// What:
///  The typed refusal of round five's reading of the crate split.
/// Why:
///  Callers read the TypeScript error class name,
///  sentence,
///  code and path through one channel.
pub mod split_round_five_error;

/// What:
///  The placed files and module lookups round five collects.
/// Why:
///  Crate relative paths resolve against these module chains and placements.
pub mod split_round_five_known;

/// What:
///  The counted paths of crate and lifted package library files.
/// Why:
///  Round five counts every path a library file writes.
pub mod split_round_five_files;

/// What:
///  The uses and forbidden entries round five finds.
/// Why:
///  The printed reason and verdict read one typed record.
pub mod split_round_five_found;

/// What:
///  The reason sentence and done verdict of round five.
/// Why:
///  Every count and first forbidden entry prints in one stable sentence.
pub mod split_round_five_reason;

/// What:
///  Round five of the crate split.
/// Why:
///  Step five reads whether each library stands alone.
pub mod split_round_five_reading;

/// What:
///  The public facade of the split round five group.
/// Why:
///  One import reaches round five,
///  its records and its refusal for follow-up bindings.
pub mod split_round_five;

/// What:
///  The typed refusals of rounds three,
///  nine,
///  ten and eleven.
/// Why:
///  Callers branch on the class name and print one captured sentence.
pub mod split_file_and_library_readings_error;

/// What:
///  The lifted library reading fields the library sentences print.
/// Why:
///  Rounds ten and eleven share one conversion into the sentence record.
pub mod split_file_and_library_readings_sentence_readings;

/// What:
///  The package allow-list readings and shared clauses.
/// Why:
///  Rounds three and nine read the same standing packages and list paths.
pub mod split_file_and_library_readings_layout_lists;

/// What:
///  Round three of the crate split.
/// Why:
///  Step three empties the file-loop allow lists.
pub mod split_file_and_library_readings_round_three;

/// What:
///  Round nine of the crate split.
/// Why:
///  Step eight empties the folder-rule allow lists.
pub mod split_file_and_library_readings_round_nine;

/// What:
///  Round ten of the crate split.
/// Why:
///  Step nine lifts the test-folders library.
pub mod split_file_and_library_readings_round_ten;

/// What:
///  Round eleven of the crate split.
/// Why:
///  Step ten lifts every library the plan names.
pub mod split_file_and_library_readings_round_eleven;

/// The public facade of the split file and library readings group.
/// Why:
///  Follow-up bindings import every round and record from one path.
pub mod split_file_and_library_readings;

/// What:
///  The conversions between the shared reader records and the records
///  the crate-split round readers take.
/// Why:
///  The command reads the crate's sources once and hands the same walk to all
///  thirteen rounds.
pub mod split_remaining_command_reading_types;

/// What:
///  The whole reading of the crate split's thirteen rounds from one tree.
/// Why:
///  The command and its summaries count against the plan's own order.
pub mod split_remaining_command_reading;

/// What:
///  The printed line of one round reading and the summary of a run.
/// Why:
///  A reading of nothing is never printed as done.
pub mod split_remaining_command_line;

/// What:
///  The command line of the split remaining-rounds command.
/// Why:
///  Options parse with clap and keep the captured refusal sentences.
pub mod split_remaining_command_arguments;

/// What:
///  Running the split remaining-rounds command over one repository root.
/// Why:
///  The binary and fixture tests share one tested command core.
pub mod split_remaining_command_run;

/// The public facade of the split remaining-rounds command group.
/// Why:
///  Follow-up bindings import the command,
///  its reading and its records from one path.
pub mod split_remaining_command;

/// What:
///  The typed failures of the btrfs host command wrapper.
/// Why:
///  Usage,
///  failed child start and stream errors print the same sentences as
///  `native-test-host-btrfs.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('usage: native-test-host-btrfs.ts <program> [words...]');
/// ```
pub mod btrfs_host_command_error;

/// What:
///  The real-time `CONTROL NOT RUN` line filter for one child stream.
/// Why:
///  Split chunks and unfinished lines keep the same marker lines as the
///  TypeScript pending buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buffer = { pending: '' };
/// ```
pub mod btrfs_host_command_not_run_filter;

/// What:
///  The supervised child start,
///  live tee,
///  wait,
///  cleanup and not-run summary.
/// Why:
///  Program control comes from `starting-and-watching-programs` while output
///  is forwarded as each chunk arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(program, args, { stdio: ['ignore', 'pipe', 'pipe'] });
/// ```
pub mod btrfs_host_command_supervised_tee;

/// What:
///  The clap word grammar and main catch of the btrfs host test wrapper.
/// Why:
///  The runnable binary and fixture tests share one command-line entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [program, ...args] = process.argv.slice(2);
/// ```
pub mod btrfs_host_command_cli;

/// Scope caps and cap refusals for the bounded check command group.
/// Why:
///  Every check starts under one validated cap record.
pub mod bounded_check_command_scope_caps;

/// Scope names,
/// run tokens and `systemd-run` argument arrays.
/// Why:
///  Two runs in one second need distinct unit names and exact arguments.
pub mod bounded_check_command_scope_names;

/// Ending one check scope by its unit name through systemctl.
/// Why:
///  A scope holds its processes after the client is killed.
pub mod bounded_check_command_scope_end;

/// Running one command in its capped scope with accounting and leftovers.
/// Why:
///  This is the bounded execution core of the verification checks command.
pub mod bounded_check_command_scope_run;

/// Failure lines,
/// result lines and pass verdicts of one checked task.
/// Why:
///  Bounds and leftovers are printed beside a check's own status.
pub mod bounded_check_command_results;

/// The verification-checks command line,
/// caps,
/// tasks and answer writers.
/// Why:
///  Existing option readers and answer writers keep the CLI contract.
pub mod bounded_check_command_cli_arguments;

/// The bounded Git query behind the verification-checks commit line.
/// Why:
///  The deployed CLI prints Node's start-problem words for a missing Git.
pub mod bounded_check_command_commit_query;

/// The verification-checks command body and its concurrent checks.
/// Why:
///  This is the Rust equivalent of the native-ts-checks entry point.
pub mod bounded_check_command_cli_run;

/// What:
///  Maps every sibling source-move error family into the sweep boundary failure.
/// Why:
///  The composition layer joins readers,
///  planners and appliers whose errors differ.
pub mod source_move_composition_errors;

/// What:
///  Converts records between sibling move families.
/// Why:
///  Placement,
///  path,
///  visibility,
///  allow-list,
///  index and model records differ in shape.
pub mod source_move_composition_conversions;

/// What:
///  Concrete implementations of the sibling traits the move components call.
/// Why:
///  Path planning,
///  rewriting,
///  placement reading and application each declare a seam.
pub mod source_move_composition_boundaries;

/// What:
///  Concrete text collaborators,
///  link targets and spelling disagreements.
/// Why:
///  The new-text pass and plan application call these typed sibling seams.
pub mod source_move_composition_text;

/// What:
///  The concrete source layout reader and the sweep layout callback.
/// Why:
///  The move model takes a layout seam while the source layout reader owns the file rules.
pub mod source_move_composition_layout;

/// What:
///  The path,
///  text and link stage of one composition plan.
/// Why:
///  The list and index stage reads its owned records without rereading the tree.
pub mod source_move_composition_plan_paths;

/// What:
///  Report fields both folder and file moves derive from a plan.
/// Why:
///  Both moves convert item lists and widening answers into the same records.
pub mod source_move_composition_report_parts;

/// What:
///  Report-view implementations for the shared source-move report records.
/// Why:
///  The sweep and runner printers read reports through small view traits.
pub mod source_move_composition_report;

/// What:
///  The reusable planMove composition.
/// Why:
///  One call works out every path,
///  rewrite,
///  list and index before disk changes.
pub mod source_move_composition_plan;

/// What:
///  Convert a composition plan into the apply family's plan.
/// Why:
///  The apply family keeps its own narrow plan and ordered text records.
pub mod source_move_composition_apply_plan;

/// What:
///  The reusable makeTheMove composition.
/// Why:
///  One call applies,
///  formats,
///  checks,
///  commits and rolls back on a stop.
pub mod source_move_composition_apply;

/// What:
///  The reusable moveSourceFolder composition.
/// Why:
///  One folder's dry run or real move reports and commits through one path.
pub mod source_move_composition_folder;

/// What:
///  The reusable moveSourceFiles composition.
/// Why:
///  A file-keyed move leaves its folder standing and follows each file's sidecars.
pub mod source_move_composition_files;

/// What:
///  Concrete functions for every unconnected callback of the three sweep binaries.
/// Why:
///  The binaries parse options and connect typed callbacks.
pub mod source_move_composition_callbacks;

/// The typed refusals of the gate test-container workflow.
/// Why:
///  Callers report each stage's own TypeScript class name and sentence.
pub mod test_container_workflow_error;

/// The argument and test-filter decisions of the gate test-container workflow.
/// Why:
///  Options are parsed and refused before any sidecar or image work begins.
pub mod test_container_workflow_arguments;

/// The explicit-environment base image layer of the gate test-container workflow.
/// Why:
///  Every base image command receives the workflow's local child environment.
pub mod test_container_workflow_base_layers;

/// Building context fill,
/// image build,
/// manifest and check stages of the workflow.
/// Why:
///  Each stage stays a flat module while the main workflow keeps one step order.
pub mod test_container_workflow_context;

/// Test image build,
/// inspect and replaced-image cleanup.
/// Why:
///  The built image ID and cleanup lines feed the manifest and stdout order.
pub mod test_container_workflow_image;

/// Evidence directory,
/// manifest and passed record writes.
/// Why:
///  Manifest writes carry container IDs as they arrive and passed.json only on success.
pub mod test_container_workflow_evidence;

/// The gate checks pair bound to the workflow's bounds,
/// run and manifest.
/// Why:
///  One bounds computation serves both the manifest and the two containers.
pub mod test_container_workflow_checks;

/// The complete gate test-container workflow and its public input and outcome.
/// Why:
///  This is the callable Rust equivalent of test-native-container.ts.
pub mod test_container_workflow;

/// The production binding of the workflow to a checkout and process environment.
/// Why:
///  The runnable binary and callers share one tested entry body.
pub mod test_container_workflow_driver;

/// Shared logging,
/// state and answer helpers of the inert workflow stand-in.
/// Why:
///  The stand-in roles share one call log,
/// scenario reader and wait bound.
pub mod test_container_workflow_standin_common;

/// The inert Podman stand-in role of the workflow controls.
/// Why:
///  Image,
/// container and manifest sequencing replay without a container engine.
pub mod test_container_workflow_standin_podman;

/// The Cargo,
/// rustup,
/// Node resolver and dispatch roles of the workflow stand-in.
/// Why:
///  Sidecar locks,
/// vendoring,
/// resolver and toolchain answers stay offline.
pub mod test_container_workflow_standin_other_roles;

/// What:
///  The command adapters for the four Git source-move CLI entry points.
/// Why:
///  Each binary connects the existing composition,
///  layout and sweep modules to one walkable command boundary.
pub mod apply_source_move_commands;

/// What:
///  The native stand-in Git program the apply-source-move command tests put on `PATH`.
/// Why:
///  Fixture command runs exercise the Git boundary without running real Git.
pub mod apply_source_move_git_stand_in_program;

/// What:
///  Reads Git's mount-point and root-folder not-a-repository sentences as one statement.
/// Why:
///  Recorded fixture errors keep the form captured on one file system layout
///  while another machine prints the other form.
pub mod git_not_a_repository_sentence;

/// A program that does nothing and ends with one exit status,
/// for a test that must not start the real one.
pub mod stand_in_program_that_only_exits;
