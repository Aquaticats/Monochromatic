//! What:
//!  Declares the release and fuzz and install and support check modules.
//! Why:
//!  Every release and fuzz and support check module is declared here with its path beside this file.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_release_fuzz_install_and_support_checks";
//! ```

/// Clap parsing for the release host command's test filters and dropped separators.
#[path = "release_host_command_arguments.rs"]
pub mod release_host_command_arguments;

/// The source files root's modes reach and the other crates they name.
#[path = "root_part_changed_source_tree.rs"]
pub mod root_part_changed_source_tree;

/// The Git and archive reads the root-part release question makes.
#[path = "root_part_changed_git.rs"]
pub mod root_part_changed_git;

/// The manifest comparison that leaves out outside library version requirements.
#[path = "root_part_changed_manifest.rs"]
pub mod root_part_changed_manifest;

/// The answer to the root-part release question and its printed lines.
#[path = "root_part_changed_report.rs"]
pub mod root_part_changed_report;

/// The two refusal classes and the stable TypeScript error names.
#[path = "release_smoke_error.rs"]
pub mod release_smoke_error;

/// Lexical absolute-path resolution shared by the release smoke modules.
#[path = "release_smoke_paths.rs"]
pub mod release_smoke_paths;

/// Route outcomes,
/// their answer summary and bounded one-shot command starts.
#[path = "release_smoke_running_a_command.rs"]
pub mod release_smoke_running_a_command;

/// Option parsing for the release smoke command line.
#[path = "release_smoke_arguments.rs"]
pub mod release_smoke_arguments;

/// The three wrapper routes,
/// their checks and their verdicts.
#[path = "release_smoke_checks.rs"]
pub mod release_smoke_checks;

/// Real tar archive extraction and executable discovery for release archives.
#[path = "release_smoke_archive.rs"]
pub mod release_smoke_archive;

/// What the shared one-shot supervisor keeps and does not keep for release smoke runs.
#[path = "smoke_execution_runner_support.rs"]
pub mod smoke_execution_runner_support;

/// The typed response and invocation records of the native fixture program.
#[path = "smoke_execution_fixture_response.rs"]
pub mod smoke_execution_fixture_response;

/// The typed names and run records shared by host control execution modules.
#[path = "smoke_execution_host_control_records.rs"]
pub mod smoke_execution_host_control_records;

/// The host control requirements,
/// nextest line readers and required controls.
#[path = "smoke_execution_host_control_requirements.rs"]
pub mod smoke_execution_host_control_requirements;

/// The host control run judgement,
/// notices,
/// refusals and gate.
#[path = "smoke_execution_host_controls.rs"]
pub mod smoke_execution_host_controls;

/// The host control task runner over `pants` and a typed stand-in program.
#[path = "smoke_execution_host_control_run.rs"]
pub mod smoke_execution_host_control_run;

/// The release smoke command runner with environment override and capture limit.
#[path = "smoke_execution_command_runner.rs"]
pub mod smoke_execution_command_runner;

/// The release fixture archive builder with executable entries and tar refusal.
#[path = "smoke_execution_release_archive_builder.rs"]
pub mod smoke_execution_release_archive_builder;

/// The release smoke command:
/// parsing,
/// archive way in,
/// route checks and statuses.
#[path = "smoke_execution_release_smoke_program.rs"]
pub mod smoke_execution_release_smoke_program;

/// What:
///  The registered fuzz target names and dictionaries in campaign order.
/// Why:
///  Option parsing filters this table without duplicating target names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const targets: readonly FuzzTarget[] = [ ... ];
/// ```
#[path = "fuzz_options_targets.rs"]
pub mod fuzz_options_targets;

/// What:
///  PATH executable discovery and package input copying for the fuzz build context.
/// Why:
///  The frontend copies only package inputs and the PATH-selected tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { copyInputs, executable } from './fuzz-inputs.ts';
/// ```
#[path = "fuzz_options_inputs.rs"]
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
#[path = "fuzz_options_snapshot.rs"]
pub mod fuzz_options_snapshot;

/// What:
///  The wrapper's crate and every crate it reaches,
///  read from the manifests.
/// Why:
///  Snapshots and the gate's Containerfile copy what Cargo will load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { wrapperCratesOf } from './crates-read-from-the-manifests.ts';
/// ```
#[path = "crates_read_from_the_manifests.rs"]
pub mod crates_read_from_the_manifests;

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
#[path = "fuzz_verification_inputs.rs"]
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
#[path = "fuzz_options.rs"]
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
#[path = "fuzz_options_images.rs"]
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
#[path = "fuzz_options_source_file.rs"]
pub mod fuzz_options_source_file;

/// Shared records and refusal errors of the sidecar lock check.
#[path = "sidecar_locks_types.rs"]
pub mod sidecar_locks_types;

/// Locale and code-unit string comparisons used by package and version sorting.
#[path = "sidecar_locks_collation.rs"]
pub mod sidecar_locks_collation;

/// Cargo metadata package reading,
/// tree label reading and stale comparison.
#[path = "sidecar_locks_packages.rs"]
pub mod sidecar_locks_packages;

/// Cargo query arguments,
/// refusal line selection and resolution reading.
#[path = "sidecar_locks_cargo.rs"]
pub mod sidecar_locks_cargo;

/// Lexical path resolution,
/// sibling sidecar discovery and manifest checks.
#[path = "sidecar_locks_traversal.rs"]
pub mod sidecar_locks_traversal;

/// Sidecar problem discovery,
/// repair task naming and diagnostic report lines.
#[path = "sidecar_locks_problems.rs"]
pub mod sidecar_locks_problems;

/// Recorded manifest directories,
/// cargo metadata arguments and the first cargo error line of the tool lock check.
#[path = "tool_lock_check_options.rs"]
pub mod tool_lock_check_options;

/// Command-line parsing,
/// cargo metadata checks and report lines of the tool lock check.
#[path = "tool_lock_check_command.rs"]
pub mod tool_lock_check_command;

/// Shared package-directory option and working-directory default of the sidecar check commands.
#[path = "sidecar_command_arguments.rs"]
pub mod sidecar_command_arguments;

/// Typed refusals of the sidecar compile check.
#[path = "sidecar_command_compile_error.rs"]
pub mod sidecar_command_compile_error;

/// Sidecar compile problem records,
/// cargo refusal line selection and diagnostic lines.
#[path = "sidecar_command_compile_problem.rs"]
pub mod sidecar_command_compile_problem;

/// Cargo compile arguments,
/// sidecar compile refusal reading and sidecar problem discovery.
#[path = "sidecar_command_compile_reader.rs"]
pub mod sidecar_command_compile_reader;

/// Sidecar compile report lines,
/// exit code and problem list.
#[path = "sidecar_command_compile_report.rs"]
pub mod sidecar_command_compile_report;

/// Operating-system error codes for absent,
/// removed and wrong-shaped control-group paths.
#[path = "scope_accounting_file_error_codes.rs"]
pub mod scope_accounting_file_error_codes;

/// Which figures and counters one control-group reading answered and whether a new reading answers them all.
#[path = "scope_accounting_whole_readings.rs"]
pub mod scope_accounting_whole_readings;

/// Where one check scope's control group lives in the hierarchy.
#[path = "scope_accounting_cgroup_path.rs"]
pub mod scope_accounting_cgroup_path;

/// One check scope's figures,
/// bounds and counters read from its control group.
#[path = "scope_accounting_cgroup_reader.rs"]
pub mod scope_accounting_cgroup_reader;

/// Sentences naming a scope's task,
/// memory or CPU bound when it failed a check.
#[path = "scope_accounting_bound_lines.rs"]
pub mod scope_accounting_bound_lines;

/// Labels one process by its argument array,
/// naming nextest's exact test name.
#[path = "scope_accounting_process_labels.rs"]
pub mod scope_accounting_process_labels;

/// Leftover processes in a check scope,
/// their names and the wait for them to end.
#[path = "scope_accounting_leftover_processes.rs"]
pub mod scope_accounting_leftover_processes;

/// Background accounting watch that keeps the last whole reading of a scope.
#[path = "scope_accounting_watch.rs"]
pub mod scope_accounting_watch;

/// What one scoped command answered and what its client printed.
#[path = "scope_accounting_command_outcome.rs"]
pub mod scope_accounting_command_outcome;

/// Bounded start and wait of one scoped command's client.
#[path = "scope_accounting_program_exit.rs"]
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
#[path = "installation_gate_error.rs"]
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
#[path = "installation_javascript_text.rs"]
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
#[path = "installation_release_version.rs"]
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
#[path = "installation_steps.rs"]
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
#[path = "installation_journal_since.rs"]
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
#[path = "installation_global_lock.rs"]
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
#[path = "installation_git_common_directory.rs"]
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
#[path = "install_execution_text.rs"]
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
#[path = "install_execution_command.rs"]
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
#[path = "install_execution_step_runner.rs"]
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
#[path = "install_execution_options.rs"]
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
#[path = "install_execution_paths.rs"]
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
#[path = "install_execution_dry_run.rs"]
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
#[path = "install_execution_git_query.rs"]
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
#[path = "install_execution_sample_evidence.rs"]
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
#[path = "install_execution_release_checks.rs"]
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
#[path = "install_execution_install.rs"]
pub mod install_execution_install;

/// Path kinds and checkout marker name shared by the check result searches.
#[path = "check_results_paths.rs"]
pub mod check_results_paths;

/// Task labels,
/// answer records and atomic record writers for one gate's checks.
#[path = "check_results_answers.rs"]
pub mod check_results_answers;

/// Reading one gate's answer records back from the folder its log path names.
#[path = "check_results_answers_reading.rs"]
pub mod check_results_answers_reading;

/// The checkout and commit line one check prints,
/// and why it could not read one.
#[path = "check_results_commit_line.rs"]
pub mod check_results_commit_line;

/// Task expectations,
/// unit test file discovery and suite pass line counting.
#[path = "check_results_ran_expectations.rs"]
pub mod check_results_ran_expectations;

/// Complete passing suite line parsing and named suite and test expectations.
#[path = "check_results_named_expectations.rs"]
pub mod check_results_named_expectations;

/// What a passing check says it ran,
/// its refusals and named expectation verification.
#[path = "check_results_ran_what_it_says.rs"]
pub mod check_results_ran_what_it_says;

/// Typed refusal branches of the image retention,
/// scratch and ID file helpers.
#[path = "image_retention_refusal.rs"]
pub mod image_retention_refusal;

/// Disposable native check contexts that own and remove their own directories.
#[path = "image_retention_scratch.rs"]
pub mod image_retention_scratch;

/// Gate container run identities,
/// labels and printed lines.
#[path = "image_retention_gate_identity.rs"]
pub mod image_retention_gate_identity;

/// Image store listing parsing and replaced-image retention decisions.
#[path = "image_retention_image_names.rs"]
pub mod image_retention_image_names;

/// Bounded container ID file wait,
/// cancellation and ID announcement.
#[path = "image_retention_container_id_file.rs"]
pub mod image_retention_container_id_file;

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
#[path = "fuzz_controls_plant.rs"]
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
#[path = "fuzz_controls_plants_wrapper.rs"]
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
#[path = "fuzz_controls_plants_dependent_version.rs"]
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
#[path = "fuzz_controls_plants_markdown.rs"]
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
#[path = "fuzz_controls_plant_table.rs"]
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
#[path = "fuzz_controls_outcome.rs"]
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
#[path = "fuzz_controls_runner.rs"]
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
#[path = "fuzz_controls_planted_inputs.rs"]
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
#[path = "fuzz_controls_planted_run.rs"]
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
#[path = "fuzz_controls_planted_workflow.rs"]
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
#[path = "fuzz_controls_executable_location.rs"]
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
#[path = "fuzz_controls_executable_error.rs"]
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
#[path = "fuzz_controls_executable_arguments.rs"]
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
#[path = "fuzz_controls_executable_run.rs"]
pub mod fuzz_controls_executable_run;

/// The typed refusal of the fuzz container command and its captured class names.
#[path = "fuzz_command_error.rs"]
pub mod fuzz_command_error;

/// Output sinks the fuzz container command writes progress and warnings to.
#[path = "fuzz_command_output.rs"]
pub mod fuzz_command_output;

/// Ordered child environments and Node-compatible host facts for the fuzz container command.
#[path = "fuzz_command_environment.rs"]
pub mod fuzz_command_environment;

/// The shared env,
/// working folder and output sink of one fuzz container run.
#[path = "fuzz_command_runtime.rs"]
pub mod fuzz_command_runtime;

/// Shell-free commands,
/// bounded capture,
/// container creation and forced removal for the fuzz container command.
#[path = "fuzz_command_process.rs"]
pub mod fuzz_command_process;

/// Host and fixed glibc loader report providers for base image resolution.
#[path = "fuzz_command_base_image_loader.rs"]
pub mod fuzz_command_base_image_loader;

/// CachyOS base image resolution,
/// pull and inspect for the fuzz container campaign.
#[path = "fuzz_command_base_image.rs"]
pub mod fuzz_command_base_image;

/// Pinned cargo-nextest cache verification and context extraction.
#[path = "fuzz_command_nextest.rs"]
pub mod fuzz_command_nextest;

/// Shared container bounds for fuzz build and run containers.
#[path = "fuzz_command_bounds.rs"]
pub mod fuzz_command_bounds;

/// Generated fuzz Containerfiles and vendored Cargo configuration.
#[path = "fuzz_command_containerfile.rs"]
pub mod fuzz_command_containerfile;

/// Control proof,
/// instrumented compilation and target binary copies.
#[path = "fuzz_command_compile.rs"]
pub mod fuzz_command_compile;

/// Fuzz build context preparation and build image creation.
#[path = "fuzz_command_build.rs"]
pub mod fuzz_command_build;

/// Fuzz run image construction from the compiled binaries and corpus.
#[path = "fuzz_command_run_image.rs"]
pub mod fuzz_command_run_image;

/// Fuzzer target execution,
/// log tails and executed-unit reading.
#[path = "fuzz_command_run.rs"]
pub mod fuzz_command_run;

/// Campaign manifest rendering.
#[path = "fuzz_command_manifest.rs"]
pub mod fuzz_command_manifest;

/// The complete fuzz container campaign entry used by the CLI and fixture tests.
#[path = "fuzz_command_campaign.rs"]
pub mod fuzz_command_campaign;

/// What:
///  The typed failures of the btrfs host command wrapper.
/// Why:
///  Usage,
///  failed child start and stream errors print the same sentences as `native-test-host-btrfs.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('usage: native-test-host-btrfs.ts <program> [words...]');
/// ```
#[path = "btrfs_host_command_error.rs"]
pub mod btrfs_host_command_error;

/// What:
///  The real-time `CONTROL NOT RUN` line filter for one child stream.
/// Why:
///  Split chunks and unfinished lines keep the same marker lines as the TypeScript pending buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buffer = { pending: '' };
/// ```
#[path = "btrfs_host_command_not_run_filter.rs"]
pub mod btrfs_host_command_not_run_filter;

/// What:
///  The supervised child start,
///  live tee,
///  wait,
///  cleanup and not-run summary.
/// Why:
///  Program control comes from `starting-and-watching-programs` while output is forwarded as each chunk arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(program, args, { stdio: ['ignore', 'pipe', 'pipe'] });
/// ```
#[path = "btrfs_host_command_supervised_tee.rs"]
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
#[path = "btrfs_host_command_cli.rs"]
pub mod btrfs_host_command_cli;

/// Scope caps and cap refusals for the bounded check command group.
/// Why:
///  Every check starts under one validated cap record.
#[path = "bounded_check_command_scope_caps.rs"]
pub mod bounded_check_command_scope_caps;

/// Scope names,
/// run tokens and `systemd-run` argument arrays.
/// Why:
///  Two runs in one second need distinct unit names and exact arguments.
#[path = "bounded_check_command_scope_names.rs"]
pub mod bounded_check_command_scope_names;

/// Ending one check scope by its unit name through systemctl.
/// Why:
///  A scope holds its processes after the client is killed.
#[path = "bounded_check_command_scope_end.rs"]
pub mod bounded_check_command_scope_end;

/// Running one command in its capped scope with accounting and leftovers.
/// Why:
///  This is the bounded execution core of the verification checks command.
#[path = "bounded_check_command_scope_run.rs"]
pub mod bounded_check_command_scope_run;

/// Failure lines,
/// result lines and pass verdicts of one checked task.
/// Why:
///  Bounds and leftovers are printed beside a check's own status.
#[path = "bounded_check_command_results.rs"]
pub mod bounded_check_command_results;

/// The verification-checks command line,
/// caps,
/// tasks and answer writers.
/// Why:
///  Existing option readers and answer writers keep the CLI contract.
#[path = "bounded_check_command_cli_arguments.rs"]
pub mod bounded_check_command_cli_arguments;

/// The bounded Git query behind the verification-checks commit line.
/// Why:
///  The deployed CLI prints Node's start-problem words for a missing Git.
#[path = "bounded_check_command_commit_query.rs"]
pub mod bounded_check_command_commit_query;

/// The verification-checks command body and its concurrent checks.
/// Why:
///  This is the Rust equivalent of the native-ts-checks entry point.
#[path = "bounded_check_command_cli_run.rs"]
pub mod bounded_check_command_cli_run;

/// What:
///  The command adapters for the four Git source-move CLI entry points.
/// Why:
///  Each binary connects the existing composition,
///  layout and sweep modules to one walkable command boundary.
#[path = "apply_source_move_commands.rs"]
pub mod apply_source_move_commands;

/// What:
///  The native stand-in Git program the apply-source-move command tests put on `PATH`.
/// Why:
///  Fixture command runs exercise the Git boundary without running real Git.
#[path = "apply_source_move_git_stand_in_program.rs"]
pub mod apply_source_move_git_stand_in_program;

/// What:
///  Reads Git's mount-point and root-folder not-a-repository sentences as one statement.
/// Why:
///  Recorded fixture errors keep the form captured on one file system layout
///  while another machine prints the other form.
#[path = "git_not_a_repository_sentence.rs"]
pub mod git_not_a_repository_sentence;

/// A program that does nothing and ends with one exit status,
/// for a test that must not start the real one.
#[path = "stand_in_program_that_only_exits.rs"]
pub mod stand_in_program_that_only_exits;
