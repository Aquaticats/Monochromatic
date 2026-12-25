//! What:
//!  Declares the guest drivers for adoption and the ZFS doctor and lost events and probes.
//! Why:
//!  Keeping these guest driver declarations in one list leaves the crate root inside the code-line budget.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_the_guest_drivers_for_adoption_doctor_and_probes";
//! ```

/// What:
///  The adoption guest fixture constants,
///  paths,
///  bounds and marker lines.
/// Why:
///  Every adoption arm,
///  its driver and its detached callers read one copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedMarkers } from './adoption-guests/adoption-fixture.ts';
/// ```
#[path = "check_guest_adoption_fixture.rs"]
pub mod check_guest_adoption_fixture;

/// What:
///  The adoption guest driver's command line options and recipe image words.
/// Why:
///  The driver keeps its own template and kernel flags with the shared scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// ```
#[path = "check_guest_adoption_options.rs"]
pub mod check_guest_adoption_options;

/// What:
///  The resolved backend record and backend words one adoption run uses.
/// Why:
///  The arms need the provider-resolved hostname beside the backend's commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// ```
#[path = "check_guest_adoption_backend.rs"]
pub mod check_guest_adoption_backend;

/// What:
///  The holder-scan and snapdir guest scripts as pure builders.
/// Why:
///  Their unit controls and the arm drivers read the same script text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = holderScanScript({ chosen, log, backend });
/// ```
#[path = "check_guest_adoption_scripts.rs"]
pub mod check_guest_adoption_scripts;

/// What:
///  Concrete bindings for one guest script,
///  a detached step and a pulled log.
/// Why:
///  The adoption arms and other guest drivers reuse the shared operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await detachedStep({ chosen, script, log, timeoutMilliseconds, finishTimeoutMilliseconds });
/// ```
#[path = "check_guest_adoption_detached.rs"]
pub mod check_guest_adoption_detached;

/// What:
///  The adoption,
///  store and killed-writer arm.
/// Why:
///  The guest runs its nextest filterset and the host judges its markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await runTheAdoption({ chosen });
/// ```
#[path = "check_guest_adoption_adoption_arm.rs"]
pub mod check_guest_adoption_adoption_arm;

/// What:
///  The snapshot push and guest crate build for the three suites.
/// Why:
///  The adoption,
///  add and batch suites read fixed guest folders and logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildInGuest({ chosen });
/// ```
#[path = "check_guest_adoption_crate_build.rs"]
pub mod check_guest_adoption_crate_build;

/// What:
///  The store dataset setup and publication-fsync probe.
/// Why:
///  The store arms need the ZFS dataset and the probe's two markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await storeDataset({ chosen });
/// ```
#[path = "check_guest_adoption_store_dataset.rs"]
pub mod check_guest_adoption_store_dataset;

/// What:
///  The delegation attempt arm.
/// Why:
///  Its fixed attempt order and markers answer the delegated-grant question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await delegation({ chosen });
/// ```
#[path = "check_guest_adoption_delegation_arm.rs"]
pub mod check_guest_adoption_delegation_arm;

/// What:
///  The holder-scan arm driver.
/// Why:
///  It runs the shared holder-scan script and judges the pulled log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await holderScanArms({ chosen });
/// ```
#[path = "check_guest_adoption_holder_scan_arm.rs"]
pub mod check_guest_adoption_holder_scan_arm;

/// What:
///  The snapdir property matrix arm.
/// Why:
///  It runs the snapdir script and refuses a log that lacks its markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await snapdirMatrix({ chosen });
/// ```
#[path = "check_guest_adoption_snapdir_arm.rs"]
pub mod check_guest_adoption_snapdir_arm;

/// What:
///  The plan step 8 sweep arm.
/// Why:
///  Its markers and measurements prove every sweep sub-case ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await sweepArms({ chosen });
/// ```
#[path = "check_guest_adoption_sweep_arm.rs"]
pub mod check_guest_adoption_sweep_arm;

/// What:
///  The plan step 9 unmount arm.
/// Why:
///  Its staging and kill markers prove every unmount case ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await unmountArms({ chosen });
/// ```
#[path = "check_guest_adoption_unmount_arm.rs"]
pub mod check_guest_adoption_unmount_arm;

/// What:
///  The adoption guest driver's step dispatch and whole-run lifecycle.
/// Why:
///  The entry keeps the command line's order,
///  log creation and destroy rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStep(chosen);
/// ```
#[path = "check_guest_adoption_driver.rs"]
pub mod check_guest_adoption_driver;

/// What:
///  Fixed constants,
///  guest scripts and required log lines of the ZFS doctor driver.
/// Why:
///  The driver,
///  its binary and the reference tests share one copy of every word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GREEN_MARKERS } from './doctor-zfs-route-guest-required-log-lines.ts';
/// ```
#[path = "check_guest_doctor_constants.rs"]
pub mod check_guest_doctor_constants;

/// What:
///  Command line options,
///  step words and backend resolution of the ZFS doctor driver.
/// Why:
///  The driver keeps the shared first-occurrence flag scan and backend rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
#[path = "check_guest_doctor_options.rs"]
pub mod check_guest_doctor_options;

/// What:
///  Host environment and provider-aware guest script words for the ZFS doctor driver.
/// Why:
///  A virtual-provider guest answers on the hostname its current record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(chosen.name);
/// ```
#[path = "check_guest_doctor_environment.rs"]
pub mod check_guest_doctor_environment;

/// What:
///  Borrowed values every ZFS doctor step reads.
/// Why:
///  One context record keeps every step signature short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // module-level backend, packageRoot and process.env
/// ```
#[path = "check_guest_doctor_context.rs"]
pub mod check_guest_doctor_context;

/// What:
///  One shared standard-output writer for ZFS doctor claims and lifecycle lines.
/// Why:
///  The arm step and whole-run reporter write one ordered stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
#[path = "check_guest_doctor_stdout.rs"]
pub mod check_guest_doctor_stdout;

/// What:
///  Concrete bindings of the ZFS doctor driver over the shared guest operations.
/// Why:
///  Snapshot push,
///  recipe steps and detached scripts use shared infrastructure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck });
/// ```
#[path = "check_guest_doctor_commands.rs"]
pub mod check_guest_doctor_commands;

/// What:
///  The create,
///  prepare,
///  build,
///  arm and destroy steps of the ZFS doctor driver.
/// Why:
///  Each step preserves the TypeScript command order,
///  logs and refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await create(chosen); await prepare(chosen); await build(chosen); await arm(chosen);
/// ```
#[path = "check_guest_doctor_steps.rs"]
pub mod check_guest_doctor_steps;

/// What:
///  Whole-run lifecycle,
///  reporter and all step of the ZFS doctor driver.
/// Why:
///  The shared lifecycle destroys the guest after refusals and keeps it on request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label: 'ZFS doctor guest', chosen, keepGuest, steps });
/// ```
#[path = "check_guest_doctor_lifecycle.rs"]
pub mod check_guest_doctor_lifecycle;

/// What:
///  Reusable entry point,
///  failure type and validation of the ZFS doctor driver.
/// Why:
///  The binary and reference tests share one argv-to-output path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await steps[chosen.step](chosen);
/// ```
#[path = "check_guest_doctor_run.rs"]
pub mod check_guest_doctor_run;

/// What:
///  The lost-event guest fixture constants,
///  paths and marker lines.
/// Why:
///  Every lost-event arm and the driver read one copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedArmMarkers, judgeArguments } from './lost-event-arms/zed-arms.ts';
/// ```
#[path = "check_guest_lost_events_fixture.rs"]
pub mod check_guest_lost_events_fixture;

/// What:
///  The lost-event guest driver's command line options.
/// Why:
///  The driver keeps its own archive flag with the shared scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// ```
#[path = "check_guest_lost_events_options.rs"]
pub mod check_guest_lost_events_options;

/// What:
///  The lost-event case script,
///  judge command and pulled arm log.
/// Why:
///  The driver and tests judge the same markers and script text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await pullArmLog({ chosen });
/// ```
#[path = "check_guest_lost_events_zed_arms.rs"]
pub mod check_guest_lost_events_zed_arms;

/// What:
///  The trusted test archive check and guest installation.
/// Why:
///  The lost-event guest needs one verified executable and its digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binary = await checkGuestTest({ chosen, archive, directory });
/// ```
#[path = "check_guest_lost_events_prebuilt_guest_test.rs"]
pub mod check_guest_lost_events_prebuilt_guest_test;

/// What:
///  The lost-event guest driver's step dispatch and whole-run lifecycle.
/// Why:
///  The entry keeps the archive check,
///  arm ordering and destroy rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStep(chosen);
/// ```
#[path = "check_guest_lost_events_driver.rs"]
pub mod check_guest_lost_events_driver;

/// What:
///  The propagation guest driver's constants,
///  marker list,
///  default paths and time bounds.
/// Why:
///  The driver's scripts and cases share these values with the reused adoption fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = ['PROPAGATION fixture guest=', ...];
/// ```
#[path = "check_guest_propagation_fixture.rs"]
pub mod check_guest_propagation_fixture;

/// What:
///  The propagation guest driver's two exact guest shell scripts.
/// Why:
///  The detached step quotes them into its captured `.step.sh` files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', ...].join('\n');
/// ```
#[path = "check_guest_propagation_scripts.rs"]
pub mod check_guest_propagation_scripts;

/// What:
///  The propagation driver's step words,
///  validation and shared options.
/// Why:
///  The TypeScript driver validates a step before making its log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[chosen.step];
/// ```
#[path = "check_guest_propagation_options.rs"]
pub mod check_guest_propagation_options;

/// What:
///  The propagation guest driver's build and arm work inside the guest.
/// Why:
///  Both scripts run detached and share the guest operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await build(chosen); await run(chosen);
/// ```
#[path = "check_guest_propagation_guest_work.rs"]
pub mod check_guest_propagation_guest_work;

/// What:
///  The propagation guest driver's four-step whole-run lifecycle.
/// Why:
///  Creation,
///  preparation,
///  build and run,
///  destruction and multiple-failure reporting follow the shared rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label, chosen, keepGuest, steps });
/// ```
#[path = "check_guest_propagation_whole_run.rs"]
pub mod check_guest_propagation_whole_run;

/// What:
///  The propagation guest driver's step dispatch and entry body.
/// Why:
///  The binary and tests call this reusable body over the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(chosen);
/// ```
#[path = "check_guest_propagation_driver.rs"]
pub mod check_guest_propagation_driver;

/// What:
///  Fixed names,
///  paths,
///  bounds,
///  markers and log readers of the start-probe guest driver.
/// Why:
///  Every arm and the driver read the same captured values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixture from './start-probe-arms/probe-fixture.ts';
/// ```
#[path = "check_guest_start_probe_fixture.rs"]
pub mod check_guest_start_probe_fixture;

/// What:
///  Command line options and known step words of the start-probe driver.
/// Why:
///  The shared four flags plus `--no-build` keep the captured defaults
///  and refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// ```
#[path = "check_guest_start_probe_options.rs"]
pub mod check_guest_start_probe_options;

/// What:
///  The shared probe script header and the fixture arms' scripts.
/// Why:
///  Every arm starts from the same exported shell state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines });
/// ```
#[path = "check_guest_start_probe_scripts_base.rs"]
pub mod check_guest_start_probe_scripts_base;

/// What:
///  The green arm script.
/// Why:
///  The script asserts every probe claim from its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = [...].join('\n');
/// ```
#[path = "check_guest_start_probe_scripts_green.rs"]
pub mod check_guest_start_probe_scripts_green;

/// What:
///  The no-configuration arm script.
/// Why:
///  The script proves a missing configuration passes and a renamed dataset blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
#[path = "check_guest_start_probe_scripts_no_configuration.rs"]
pub mod check_guest_start_probe_scripts_no_configuration;

/// What:
///  The M1 key control scripts.
/// Why:
///  The unloaded-key and read-write controls have fixed guest scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...recordLineAssertion, ...] });
/// ```
#[path = "check_guest_start_probe_scripts_keys.rs"]
pub mod check_guest_start_probe_scripts_keys;

/// What:
///  The M2 table and transaction-group control script.
/// Why:
///  The controls check the mount table and committed txg rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
#[path = "check_guest_start_probe_scripts_table.rs"]
pub mod check_guest_start_probe_scripts_table;

/// What:
///  The M3 kill matrix script.
/// Why:
///  The matrix kills each hold point and requires the next run to pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
#[path = "check_guest_start_probe_scripts_kill.rs"]
pub mod check_guest_start_probe_scripts_kill;

/// What:
///  The M7 scan arm script.
/// Why:
///  The arms check held,
///  late and pinned-empty namespaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
#[path = "check_guest_start_probe_scripts_scan.rs"]
pub mod check_guest_start_probe_scripts_scan;

/// What:
///  The gate-skip and M9 busy-refusal scripts.
/// Why:
///  One checks a skipped record and the other an EBUSY refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
#[path = "check_guest_start_probe_scripts_refusals.rs"]
pub mod check_guest_start_probe_scripts_refusals;

/// What:
///  The timings and boot-first arm scripts.
/// Why:
///  Both alternate the probe with its disabled control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
#[path = "check_guest_start_probe_scripts_timings.rs"]
pub mod check_guest_start_probe_scripts_timings;

/// What:
///  The guest crate build script.
/// Why:
///  It builds the shipped and raised-deadline releases from the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = [...].join('\n');
/// ```
#[path = "check_guest_start_probe_scripts_build.rs"]
pub mod check_guest_start_probe_scripts_build;

/// What:
///  The start-probe arm functions.
/// Why:
///  Each builds its script and sends it through the reviewed guest binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
#[path = "check_guest_start_probe_arms.rs"]
pub mod check_guest_start_probe_arms;

/// What:
///  The boot-first timing arm,
///  reboot command and readiness polls.
/// Why:
///  The wait is injectable so tests observe the poll sequence without sleep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await timingsBootFirst({ chosen });
/// ```
#[path = "check_guest_start_probe_timings.rs"]
pub mod check_guest_start_probe_timings;

/// What:
///  The guest crate build and its detached wait refusal.
/// Why:
///  The build reports the pulled log tail or the wait refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildInGuest({ chosen });
/// ```
#[path = "check_guest_start_probe_build.rs"]
pub mod check_guest_start_probe_build;

/// What:
///  Every arm order and the whole-run create,
///  prepare,
///  work and destroy lifecycle.
/// Why:
///  The whole run builds the handler,
///  runs every arm and destroys the guest even after work refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label, chosen, keepGuest, steps });
/// ```
#[path = "check_guest_start_probe_whole_run.rs"]
pub mod check_guest_start_probe_whole_run;

/// What:
///  The start-probe driver's step dispatch and log proof.
/// Why:
///  It keeps the captured step order,
///  log creation and marker checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStep(chosen);
/// ```
#[path = "check_guest_start_probe_driver.rs"]
pub mod check_guest_start_probe_driver;

/// What:
///  The start-probe driver's command line selection.
/// Why:
///  Backend resolution,
///  clap parsing and defaults keep the captured order
///  and sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// guestBackend();
/// ```
#[path = "check_guest_start_probe_cli.rs"]
pub mod check_guest_start_probe_cli;

/// The checkout boot driver's fixed names,
/// paths,
/// bounds and markers.
#[path = "check_guest_checkout_boot_constants.rs"]
pub mod check_guest_checkout_boot_constants;

/// The checkout boot driver's command line,
/// defaults and backend resolution.
#[path = "check_guest_checkout_boot_options.rs"]
pub mod check_guest_checkout_boot_options;

/// The layout,
/// install and record guest scripts.
#[path = "check_guest_checkout_boot_layout_scripts.rs"]
pub mod check_guest_checkout_boot_layout_scripts;

/// The build,
/// harness and single test guest scripts.
#[path = "check_guest_checkout_boot_build_scripts.rs"]
pub mod check_guest_checkout_boot_build_scripts;

/// The boot arm's environment,
/// questions and failing-provider scripts.
#[path = "check_guest_checkout_boot_boot_scripts.rs"]
pub mod check_guest_checkout_boot_boot_scripts;

/// The unit,
/// underlay,
/// snapdir and refusal arm scripts.
#[path = "check_guest_checkout_boot_arm_scripts.rs"]
pub mod check_guest_checkout_boot_arm_scripts;

/// The native-binary,
/// built-removal and shutdown arm scripts.
#[path = "check_guest_checkout_boot_guest_test_arms.rs"]
pub mod check_guest_checkout_boot_guest_test_arms;

/// One migration step record.
#[path = "check_guest_checkout_boot_migration_step.rs"]
pub mod check_guest_checkout_boot_migration_step;

/// The migration boot plan save and restore commands.
#[path = "check_guest_checkout_boot_migration_boot_plan.rs"]
pub mod check_guest_checkout_boot_migration_boot_plan;

/// The migration checkout switch and rollback commands.
#[path = "check_guest_checkout_boot_migration_switch.rs"]
pub mod check_guest_checkout_boot_migration_switch;

/// The migration layout script and shell header.
#[path = "check_guest_checkout_boot_migration_layout.rs"]
pub mod check_guest_checkout_boot_migration_layout;

/// The driver's line and lifecycle reporter.
#[path = "check_guest_checkout_boot_reporter.rs"]
pub mod check_guest_checkout_boot_reporter;

/// The concrete bindings over the shared guest operations.
#[path = "check_guest_checkout_boot_guest_ops.rs"]
pub mod check_guest_checkout_boot_guest_ops;

/// The boot questions and reboot answer.
#[path = "check_guest_checkout_boot_boot_answer.rs"]
pub mod check_guest_checkout_boot_boot_answer;

/// The doctor report's claim commands and markers.
#[path = "check_guest_checkout_boot_migration_doctor_claims.rs"]
pub mod check_guest_checkout_boot_migration_doctor_claims;

/// The migration doctor report reading and planted faults.
#[path = "check_guest_checkout_boot_migration_doctor.rs"]
pub mod check_guest_checkout_boot_migration_doctor;

/// The migration unmounted covered-entry reading.
#[path = "check_guest_checkout_boot_migration_unmounted.rs"]
pub mod check_guest_checkout_boot_migration_unmounted;

/// The migration page's step table.
#[path = "check_guest_checkout_boot_migration_table.rs"]
pub mod check_guest_checkout_boot_migration_table;

/// The layout step's guest script call.
#[path = "check_guest_checkout_boot_layout.rs"]
pub mod check_guest_checkout_boot_layout;

/// The build,
/// install and record steps.
#[path = "check_guest_checkout_boot_build.rs"]
pub mod check_guest_checkout_boot_build;

/// The boot plan arms and failing-provider boots.
#[path = "check_guest_checkout_boot_boot.rs"]
pub mod check_guest_checkout_boot_boot;

/// The shutdown stop-line arm.
#[path = "check_guest_checkout_boot_shutdown.rs"]
pub mod check_guest_checkout_boot_shutdown;

/// The migration and rollback runner.
#[path = "check_guest_checkout_boot_migration.rs"]
pub mod check_guest_checkout_boot_migration;

/// The step 19 arms other than boot,
/// migration and shutdown.
#[path = "check_guest_checkout_boot_arms.rs"]
pub mod check_guest_checkout_boot_arms;

/// The ordered arm run and non-`all` step dispatch.
#[path = "check_guest_checkout_boot_steps.rs"]
pub mod check_guest_checkout_boot_steps;

/// The whole-run lifecycle and shared reporter.
#[path = "check_guest_checkout_boot_all_run.rs"]
pub mod check_guest_checkout_boot_all_run;

/// The checkout boot guest driver entry.
#[path = "check_guest_checkout_boot_driver.rs"]
pub mod check_guest_checkout_boot_driver;


/// The shell words every guest build prefixes to its compiler command.
#[path = "guest_build_shell_words.rs"]
pub mod guest_build_shell_words;
