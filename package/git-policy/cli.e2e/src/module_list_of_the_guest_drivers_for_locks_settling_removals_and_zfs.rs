//! What:
//!  Declares the guest drivers for managed locks and settling and removals and ZFS measurements.
//! Why:
//!  Keeping these guest driver declarations in one list leaves the crate root inside the code-line budget.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_the_guest_drivers_for_locks_settling_removals_and_zfs";
//! ```

/// What:
///  The fixed names,
///  paths,
///  bounds and marker lines of the managed-Git-lock guest driver.
/// Why:
///  Its steps and scripts share one set of words and paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_DIR, EXPECTED_MARKERS } from './managed-git-lock-guest.ts';
/// ```
#[path = "check_guest_git_lock_constants.rs"]
pub mod check_guest_git_lock_constants;

/// What:
///  The three guest shell scripts the managed-Git-lock driver sends.
/// Why:
///  The captured reference corpus compares each script byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = ['set -eu', ...].join('\n');
/// ```
#[path = "check_guest_git_lock_scripts.rs"]
pub mod check_guest_git_lock_scripts;

/// What:
///  The line sink the managed-Git-lock driver writes progress and refusals to.
/// Why:
///  The binary prints as lines happen while tests collect the same lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
#[path = "check_guest_git_lock_output.rs"]
pub mod check_guest_git_lock_output;

/// What:
///  The pool,
///  arm,
///  recipe and whole-run steps of the managed-Git-lock guest driver.
/// Why:
///  Each step uses the shared guest execution and backend operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
#[path = "check_guest_git_lock_steps.rs"]
pub mod check_guest_git_lock_steps;

/// What:
///  The managed-Git-lock driver's command line,
///  defaults,
///  log folder and step dispatch.
/// Why:
///  The runnable binary and its caller tests share this tested entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
#[path = "check_guest_git_lock_cli.rs"]
pub mod check_guest_git_lock_cli;

/// What:
///  The settling-command guest driver's scripts,
///  bounds,
///  log names and evidence markers.
/// Why:
///  The TypeScript driver builds and judges its guest scripts from fixed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_scripts.ts'
/// ```
#[path = "check_guest_settling_scripts.rs"]
pub mod check_guest_settling_scripts;

/// What:
///  The environment values the settling-command guest driver reads.
/// Why:
///  Tests pass a disposable case environment without changing process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_environment.ts'
/// ```
#[path = "check_guest_settling_environment.rs"]
pub mod check_guest_settling_environment;

/// What:
///  The backend words and guest hostname of one settling-command run.
/// Why:
///  The virtual provider's record decides its guest hostname.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_backend.ts'
/// ```
#[path = "check_guest_settling_backend.rs"]
pub mod check_guest_settling_backend;

/// What:
///  The command line,
///  defaults and step words of the settling-command driver.
/// Why:
///  The Rust CLI parses flags with clap and reuses the shared guest options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_command.ts'
/// ```
#[path = "check_guest_settling_command.rs"]
pub mod check_guest_settling_command;

/// What:
///  The settling-command driver's run step.
/// Why:
///  The push,
///  build,
///  arm,
///  pull and marker checks compose the shared guest helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_run.ts'
/// ```
#[path = "check_guest_settling_run.rs"]
pub mod check_guest_settling_run;

/// What:
///  The settling-command driver's whole-run step set.
/// Why:
///  The shared lifecycle owns create,
///  prepare,
///  work and destroy order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_lifecycle.ts'
/// ```
#[path = "check_guest_settling_lifecycle.rs"]
pub mod check_guest_settling_lifecycle;

/// What:
///  The reusable entry point of the settling-command guest driver.
/// Why:
///  The binary and fixture tests share one backend resolution and dispatch path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_entry.ts'
/// ```
#[path = "check_guest_settling_entry.rs"]
pub mod check_guest_settling_entry;

/// What:
///  The reusable guest cancel-and-settle driver module.
/// Why:
///  The CLI entry point and the captured reference tests share one implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from './cancel-and-settle-commands-guest.ts';
/// ```
#[path = "check_guest_cancel_and_settle.rs"]
pub mod check_guest_cancel_and_settle;

/// What:
///  The deferred-origin guest driver's fixed guest scripts and required arm markers.
/// Why:
///  The build and arm scripts are one shared text the driver and its controls compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const build = [...].join('\n');
/// const arm = [...EXPECTED_MARKERS.map(marker => `grep ... ${shellQuote(marker)}`)].join('\n');
/// ```
#[path = "check_guest_deferred_origin_script_text.rs"]
pub mod check_guest_deferred_origin_script_text;

/// What:
///  The process environment facts and provider-aware guest script execution.
/// Why:
///  A virtual-provider guest's hostname comes from its concrete provider record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = executionBackendWordsWithProvider(backend, recordedProviderOf({ name }));
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
#[path = "check_guest_deferred_origin_environment.rs"]
pub mod check_guest_deferred_origin_environment;

/// What:
///  The snapshot,
///  push,
///  build,
///  arm,
///  pull and marker-check steps of the driver.
/// Why:
///  The guest evidence must be produced and judged in the TypeScript driver's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run(chosen) { /* snapshot, push, guest build, guest arm, pull, verify */ }
/// ```
#[path = "check_guest_deferred_origin_run.rs"]
pub mod check_guest_deferred_origin_run;

/// What:
///  The clap command line of the deferred-origin guest driver.
/// Why:
///  Flags parse with clap while `--backend` keeps the shared resolver's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
#[path = "check_guest_deferred_origin_command.rs"]
pub mod check_guest_deferred_origin_command;

/// What:
///  The reusable deferred-origin guest driver and its default paths.
/// Why:
///  The executable and the fixture controls exercise one validation and step order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName: 'deferred-origin-check', defaultLogDir });
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await steps[chosen.step](chosen);
/// ```
#[path = "check_guest_deferred_origin.rs"]
pub mod check_guest_deferred_origin;

/// Fixed words,
/// time bounds,
/// claim markers and guest scripts of the Sanoid schedule guest driver.
/// Why:
/// The port keeps every TypeScript printed text and script in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from e2e/sanoid-coverage-guest.ts
/// ```
#[path = "check_guest_snapshot_schedule_constants.rs"]
pub mod check_guest_snapshot_schedule_constants;

/// Command line options,
/// backend resolution,
/// default log folder and step word table of the Sanoid schedule guest driver.
/// Why:
/// The port keeps the shared legacy word scan and backend resolution order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // guestDriverOptions and guestBackend of the TypeScript driver
/// ```
#[path = "check_guest_snapshot_schedule_options.rs"]
pub mod check_guest_snapshot_schedule_options;

/// Host environment,
/// provider-aware guest script words,
/// one guest script run and the listing runner adapter.
/// Why:
/// A virtual-provider guest needs its recorded concrete provider for hostname.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // executionBackendWordsWithProvider and machineListing
/// ```
#[path = "check_guest_snapshot_schedule_environment.rs"]
pub mod check_guest_snapshot_schedule_environment;

/// Borrowed backend,
/// package root and environment values one run's steps read.
/// Why:
/// One typed context record keeps every step signature short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // module-level backend, packageRoot and process.env
/// ```
#[path = "check_guest_snapshot_schedule_context.rs"]
pub mod check_guest_snapshot_schedule_context;

/// One shared standard-output writer for steps and the lifecycle reporter.
/// Why:
/// Both write one ordered stream through shared references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
#[path = "check_guest_snapshot_schedule_stdout.rs"]
pub mod check_guest_snapshot_schedule_stdout;

/// The create step that reads the guest listing before asking the recipe.
/// Why:
/// An unreadable listing or a listed guest must create nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async function create({ chosen })
/// ```
#[path = "check_guest_snapshot_schedule_create_step.rs"]
pub mod check_guest_snapshot_schedule_create_step;

/// The prepare,
/// build and arm steps of the Sanoid schedule guest driver.
/// Why:
/// Each runs one recipe or guest script and the arm judges its claim markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async functions prepare, build and arm
/// ```
#[path = "check_guest_snapshot_schedule_guest_steps.rs"]
pub mod check_guest_snapshot_schedule_guest_steps;

/// The destroy step,
/// shared all-run lifecycle and injected reporter of the driver.
/// Why:
/// The lifecycle keeps the TypeScript order and multiple-failure reporting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async functions destroy and all, using runWholeGuestRun
/// ```
#[path = "check_guest_snapshot_schedule_lifecycle.rs"]
pub mod check_guest_snapshot_schedule_lifecycle;

/// The reusable top-level Sanoid schedule guest driver entry and failure type.
/// Why:
/// The executable and reference tests share one path from argv to output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level module code of e2e/sanoid-coverage-guest.ts
/// ```
#[path = "check_guest_snapshot_schedule_run.rs"]
pub mod check_guest_snapshot_schedule_run;

// The slot-state guest driver modules, in dependency order:
// error,
// backend,
// snapshot,
// guest,
// output,
// build,
// markers,
// run,
// driver and cli.
// Each uses only modules above it or shared git-policy-cli-container-tests APIs.
/// What:
///  The typed errors one slot-state guest driver run returns.
/// Why:
///  Captured refusals compare the TypeScript class name beside the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('...');
/// ```
#[path = "check_guest_slot_move_error.rs"]
pub mod check_guest_slot_move_error;

/// What:
///  Backend resolution,
///  virtual-provider words and host environment facts.
/// Why:
///  The driver resolves its backend before any step and reads provider records by guest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestBackend(); providerRecordsFolder(); recordedProviderOf({ name });
/// ```
#[path = "check_guest_slot_move_backend.rs"]
pub mod check_guest_slot_move_backend;

/// What:
///  Wrapper snapshot preparation into the run's log folder.
/// Why:
///  The guest build packs the same crate entries the container gate copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copyWrapperSnapshot({ context });
/// ```
#[path = "check_guest_slot_move_snapshot.rs"]
pub mod check_guest_slot_move_snapshot;

/// What:
///  One guest script through `mvm exec` with provider-aware backend words.
/// Why:
///  The shared guest hook cannot apply a virtual provider record's hostname rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
#[path = "check_guest_slot_move_guest.rs"]
pub mod check_guest_slot_move_guest;

/// What:
///  The driver's standard output and standard error lines.
/// Why:
///  Tests capture the exact lines without replacing process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(...); console.error(...);
/// ```
#[path = "check_guest_slot_move_output.rs"]
pub mod check_guest_slot_move_output;

/// What:
///  The detached arm-target build script,
///  bounds and log name.
/// Why:
///  The guest's build runs detached and reports its status line through its own log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildDetached({ chosen });
/// ```
#[path = "check_guest_slot_move_build.rs"]
pub mod check_guest_slot_move_build;

/// What:
///  The arm script and the marker lines a pulled arm log must hold.
/// Why:
///  A green arm that skipped itself or missed a line fails the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = [...].join('\n');
/// ```
#[path = "check_guest_slot_move_markers.rs"]
pub mod check_guest_slot_move_markers;

/// What:
///  The create,
///  prepare,
///  run,
///  destroy and all steps of the driver.
/// Why:
///  Each step keeps the TypeScript command order,
///  logs and failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await run({ chosen });
/// ```
#[path = "check_guest_slot_move_run.rs"]
pub mod check_guest_slot_move_run;

/// What:
///  Backend resolution,
///  log folder,
///  step dispatch and final line of one request.
/// Why:
///  The binary and tests run the same typed driver body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(chosen);
/// ```
#[path = "check_guest_slot_move_driver.rs"]
pub mod check_guest_slot_move_driver;

/// What:
///  Clap command line,
///  default name and log folder of the driver binary.
/// Why:
///  The runnable binary keeps the TypeScript flags and defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
#[path = "check_guest_slot_move_cli.rs"]
pub mod check_guest_slot_move_cli;

/// What:
///  The shutdown-unmount guest arm's two script texts,
///  markers and shared names.
/// Why:
///  The driver's guest build and arm checks use the captured script module byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildScript, armScript, EXPECTED_MARKERS } from './shutdown-unmount-guest-scripts.ts';
/// ```
#[path = "check_guest_shutdown_unmount_scripts.rs"]
pub mod check_guest_shutdown_unmount_scripts;

/// What:
///  The bridge from the shared guest program runner to the shared machine listing runner.
/// Why:
///  The create step asks the listing question through the one runner every other step uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await machineListing({ chosen, backend });
/// ```
#[path = "check_guest_shutdown_unmount_listing_bridge.rs"]
pub mod check_guest_shutdown_unmount_listing_bridge;

/// What:
///  The shutdown-unmount guest driver's run step:
///  pool script,
///  snapshot push,
///  detached build and arm scripts and the pulled arm-log checks.
/// Why:
///  The standalone run step and the whole-run work step share these commands
///  and marker checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from './shutdown-unmount-run.ts';
/// ```
#[path = "check_guest_shutdown_unmount_run.rs"]
pub mod check_guest_shutdown_unmount_run;

/// What:
///  The reusable shutdown-unmount guest driver and its command-line entry.
/// Why:
///  The binary and the captured-case tests run the same create,
///  prepare,
///  run,
///  destroy and all step sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDriver } from './driver.ts';
/// ```
#[path = "check_guest_shutdown_unmount_driver.rs"]
pub mod check_guest_shutdown_unmount_driver;

/// What:
///  The seven removal-lineage arms,
///  their nextest command lines and marker list.
/// Why:
///  The arm table is the one source for the guest script and the log check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMOVAL_LINEAGE_ARMS, armCommandLine } from './removal-lineage-proof-guest-arms-fixture.ts';
/// ```
#[path = "check_guest_removal_lineage_arm_table.rs"]
pub mod check_guest_removal_lineage_arm_table;

/// What:
///  Nextest arm outcomes and the pulled-log refusal naming every red arm.
/// Why:
///  An arm log is judged by both its printed claims and nextest's own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armOutcomeIn, requireTheArmsLines } from './removal-lineage-proof-guest-arms-fixture.ts';
/// ```
#[path = "check_guest_removal_lineage_arm_log.rs"]
pub mod check_guest_removal_lineage_arm_log;

/// What:
///  The guest build and arm scripts as remote shell command data.
/// Why:
///  Every pool,
///  variable and marker the guest scripts name lives in one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildScript, armScript } from './removal-lineage-proof-guest-arm-scripts.ts';
/// ```
#[path = "check_guest_removal_lineage_arm_scripts.rs"]
pub mod check_guest_removal_lineage_arm_scripts;

/// What:
///  The removal-lineage driver defaults,
///  paths,
///  step words and recipe create,
///  prepare and destroy bindings.
/// Why:
///  The CLI and whole-run step set share one default folder and refusal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // removal-lineage-proof-guest.ts constants and recipe steps
/// ```
#[path = "check_guest_removal_lineage_driver.rs"]
pub mod check_guest_removal_lineage_driver;

/// What:
///  The removal-lineage run step over the shared guest host and script operations.
/// Why:
///  Snapshot push,
///  detached build,
///  arm script and pulled-log judging follow the captured order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run({ chosen }): Promise<void>;
/// ```
#[path = "check_guest_removal_lineage_run.rs"]
pub mod check_guest_removal_lineage_run;

/// What:
///  The removal-lineage CLI selection,
///  backend-first validation and step dispatch.
/// Why:
///  The binary stays thin while the reusable selection and whole-run lifecycle stay tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // removal-lineage-proof-guest.ts command line
/// ```
#[path = "check_guest_removal_lineage_cli.rs"]
pub mod check_guest_removal_lineage_cli;

/// What:
///  The removal-force guest arm catalog and its selection helpers.
/// Why:
///  The driver and tests name the same arms,
///  filtersets and marker lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMOVAL_FORCE_ARMS, filtersetOf, markersOf, selectedArms } from './removal-force-guest-arms.ts';
/// ```
#[path = "check_guest_removal_force_arms.rs"]
pub mod check_guest_removal_force_arms;

/// What:
///  The removal-force guest build and arm shell scripts and constants.
/// Why:
///  The guest files and captured script cases compare this exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_LOG, CRATE_DIR, THE_POOLS, armScript, buildScript } from './removal-force-guest-arm-scripts.ts';
/// ```
#[path = "check_guest_removal_force_arm_scripts.rs"]
pub mod check_guest_removal_force_arm_scripts;

/// What:
///  The clap grammar for the removal-force guest driver.
/// Why:
///  The binary parses its documented step and flags through one typed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // argv: [step, '--name', guest, '--log-dir', folder, '--fresh', '--keep-guest', '--arms', list, '--backend', kind]
/// ```
#[path = "check_guest_removal_force_command.rs"]
pub mod check_guest_removal_force_command;

/// What:
///  The removal-force driver constants,
///  defaults,
///  options and backend-followed-by-arm resolution.
/// Why:
///  The port keeps the captured timeouts,
///  guest name,
///  log paths and validation order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const options = options();
/// ```
#[path = "check_guest_removal_force_options.rs"]
pub mod check_guest_removal_force_options;

/// What:
///  The removal-force driver's build,
///  arm,
///  recipe and whole-run steps over one injected runner.
/// Why:
///  The steps call the shared guest operations and stay testable without a real guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await build({ chosen });
/// await arm({ chosen });
/// await runWholeGuestRun({ label, chosen, keepGuest, steps });
/// ```
#[path = "check_guest_removal_force_steps.rs"]
pub mod check_guest_removal_force_steps;

/// What:
///  The removal-force driver CLI dispatch and its environment record.
/// Why:
///  Callers and tests exercise validation,
///  folder creation and step order without process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const runOptions = options();
/// await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(runOptions);
/// ```
#[path = "check_guest_removal_force_cli.rs"]
pub mod check_guest_removal_force_cli;

/// What:
///  The reusable removal-force guest driver facade.
/// Why:
///  Callers and the binary import one module that re-exports the driver's arm catalog,
///  scripts,
///  options,
///  steps and CLI entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMOVAL_FORCE_ARMS, armScript, buildScript, selectedArms } from './removal-force-guest.ts';
/// ```
#[path = "check_guest_removal_force.rs"]
pub mod check_guest_removal_force;

/// What:
///  Typed failures of the forced-act guest driver.
/// Why:
///  The captured cases compare the JavaScript class name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GuestDriverError extends Error {}
/// ```
#[path = "check_guest_forced_act_error.rs"]
pub mod check_guest_forced_act_error;

/// What:
///  Markers,
///  bounds,
///  guest paths and libtest build constants.
/// Why:
///  The driver,
///  arms and captured cases share one declaration per value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = [...] as const;
/// ```
#[path = "check_guest_forced_act_constants.rs"]
pub mod check_guest_forced_act_constants;

/// What:
///  The two guest arm scripts that start the pushed libtest binary.
/// Why:
///  No guest compiles the crate and every marker and refusal stays in the script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// armScript({ name, markers });
/// ```
#[path = "check_guest_forced_act_arm_scripts.rs"]
pub mod check_guest_forced_act_arm_scripts;

/// What:
///  The container build log's libtest executable reader.
/// Why:
///  `cargo zigbuild` reports its test target through JSON artifact lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executableOf({ buildLog, logName });
/// ```
#[path = "check_guest_forced_act_libtest_artifact.rs"]
pub mod check_guest_forced_act_libtest_artifact;

/// What:
///  Runner adapters for guest scripts,
///  pulls and markers.
/// Why:
///  The forced-act steps reuse the shared guest helpers with one runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
#[path = "check_guest_forced_act_execution.rs"]
pub mod check_guest_forced_act_execution;

/// What:
///  Building,
///  packing and pushing the libtest binary.
/// Why:
///  Both arms start the round's own binary instead of compiling in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildTheLibtestBinary({ chosen });
/// await pushTheLibtestBinary({ chosen });
/// ```
#[path = "check_guest_forced_act_libtest_binary.rs"]
pub mod check_guest_forced_act_libtest_binary;

/// What:
///  The `user-manager` measurement step.
/// Why:
///  It reads the kernel's answers around a locked holder's manager stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await measureTheStop(chosen);
/// ```
#[path = "check_guest_forced_act_measurement.rs"]
pub mod check_guest_forced_act_measurement;

/// What:
///  The `stops-report` step for a caller-named machine.
/// Why:
///  It runs the stop's arm phase and copies its log as evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStopsReportPhase(chosen);
/// ```
#[path = "check_guest_forced_act_stops_report.rs"]
pub mod check_guest_forced_act_stops_report;

/// What:
///  The step parser,
///  shared defaults and extra recipe flags.
/// Why:
///  The driver keeps its CLI flags while clap validates their grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
#[path = "check_guest_forced_act_cli_options.rs"]
pub mod check_guest_forced_act_cli_options;

/// What:
///  The driver's steps,
///  whole-run lifecycle and marker checks.
/// Why:
///  This is the reusable core behind the forced-act guest executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await steps[chosen.step](chosen);
/// ```
#[path = "check_guest_forced_act_driver.rs"]
pub mod check_guest_forced_act_driver;

/// What:
///  The whole-run lifecycle and ten-step dispatch of the forced-act driver.
/// Why:
///  The build runs beside create,
///  prepare,
///  work and destroy and every step name reaches its operation through one typed dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await steps[chosen.step](chosen);
/// ```
#[path = "check_guest_forced_act_step_dispatch.rs"]
pub mod check_guest_forced_act_step_dispatch;

/// What:
///  Source-reading guards for the driver's markers and the arm's phases.
/// Why:
///  A phase drift fails without a guest round,
///  in both directions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// driverMarkers(source);
/// phasesNoMarkerNames({ phases, markers });
/// ```
#[path = "check_guest_forced_act_marker_source.rs"]
pub mod check_guest_forced_act_marker_source;

/// What:
///  Source-reading guards for the arm scripts and libtest helper facts.
/// Why:
///  Both scripts keep the pushed binary launch,
///  SKIPPED refusal and marker greps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scriptOf({ scripts, opens, closes });
/// declaredPathOf({ helper, name });
/// ```
#[path = "check_guest_forced_act_script_source.rs"]
pub mod check_guest_forced_act_script_source;

/// What:
///  Step 21 guest driver names,
///  bounds,
///  marker list and default folders.
/// Why:
///  The scripts and tests share one typed set of constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixture from './step-21-arms/step-21-fixture.ts';
/// ```
#[path = "check_guest_zfs_step_21_constants.rs"]
pub mod check_guest_zfs_step_21_constants;

/// What:
///  The shell scripts of the step 21 guest arms.
/// Why:
///  The tool install,
///  build,
///  pool and arm scripts must match the captured TypeScript text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// installTheTools({ chosen });
/// ```
#[path = "check_guest_zfs_step_21_arms.rs"]
pub mod check_guest_zfs_step_21_arms;

/// What:
///  The concrete command binding over the shared guest helpers.
/// Why:
///  The driver starts detached scripts,
///  pulls logs,
///  writes stamps and hashes the archive through one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript(...); await pullGuestLog(...);
/// ```
#[path = "check_guest_zfs_step_21_commands.rs"]
pub mod check_guest_zfs_step_21_commands;

/// What:
///  The detached tool,
///  build,
///  pool and arms steps of the step 21 guest driver.
/// Why:
///  They start detached scripts and judge their status or pulled arm log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log });
/// ```
#[path = "check_guest_zfs_step_21_arm_steps.rs"]
pub mod check_guest_zfs_step_21_arm_steps;

/// What:
///  The step 21 driver's seven step implementations and lifecycle.
/// Why:
///  The binary and fixture tests share one dispatch over the shared runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = new Map([['create', create], ...]);
/// ```
#[path = "check_guest_zfs_step_21_steps.rs"]
pub mod check_guest_zfs_step_21_steps;

/// What:
///  The step 21 driver's clap command selection and backend resolution.
/// Why:
///  The flags,
///  defaults and backend Error sentences stay shared with the captured cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// guestBackend();
/// ```
#[path = "check_guest_zfs_step_21_cli.rs"]
pub mod check_guest_zfs_step_21_cli;

/// What:
///  The fixed guest paths,
///  pools,
///  log names,
///  markers and timeouts of the step 22 measurement driver.
/// Why:
///  The driver and its arms share the captured constants in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixture from './e2e/step-22-arms/measurement-fixture.ts';
/// ```
#[path = "measure_guest_zfs_step_22_constants.rs"]
pub mod measure_guest_zfs_step_22_constants;

/// What:
///  The host-side reader of a mounted guest share's logs.
/// Why:
///  A backend that mounts the shared folder lets this host read and discard logs directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sharedFile, lastLineWithText, pullSharedLog, discardSharedLog } from './e2e/step-22-arms/host-shared-log.ts';
/// ```
#[path = "measure_guest_zfs_step_22_host_shared_log.rs"]
pub mod measure_guest_zfs_step_22_host_shared_log;

/// What:
///  The step 22 driver's virtual provider record folder and backend hostname resolution.
/// Why:
///  Those facts decide what hostname the virtual-provider arms export.
///  The check-home child environment and share home live in `guest_check_home`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordedProviderOf } from './bin/mvm-guest-backend.ts';
/// ```
#[path = "measure_guest_zfs_step_22_environment.rs"]
pub mod measure_guest_zfs_step_22_environment;

/// What:
///  Backend-specific log readers and the detached script step of step 22.
/// Why:
///  Mounted and guest-asking backends need different readers and discards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep, readersOfOneRun } from './e2e/step-22-arms/detached-step.ts';
/// ```
#[path = "measure_guest_zfs_step_22_detached_step.rs"]
pub mod measure_guest_zfs_step_22_detached_step;

/// What:
///  The crate build,
///  pool,
///  measurement and holder-scan arms of step 22.
/// Why:
///  Each arm is one detached script with its own log,
///  markers and bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildInGuest } from './e2e/step-22-arms/crate-build.ts';
/// ```
#[path = "measure_guest_zfs_step_22_arms.rs"]
pub mod measure_guest_zfs_step_22_arms;

/// What:
///  The reusable step 22 guest measurement driver and its command line.
/// Why:
///  The binary and tests share one driver dispatch over the shared guest operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './e2e/zfs-step-22-measurements-guest.ts';
/// ```
#[path = "measure_guest_zfs_step_22.rs"]
pub mod measure_guest_zfs_step_22;
