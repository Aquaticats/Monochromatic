//! Git wrapper end-to-end tests.
//!
//! Replays a fixed concurrent schedule and verifies child effects against the wrapper's command definitions.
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

/// Declares the module list in `module_list_of_the_concurrent_scenarios_and_workloads.rs`.
mod module_list_of_the_concurrent_scenarios_and_workloads;
/// Re-exports every public module declared in `module_list_of_the_concurrent_scenarios_and_workloads.rs` under its crate root name.
pub use module_list_of_the_concurrent_scenarios_and_workloads::*;

/// Declares the module list in `module_list_of_the_guest_drivers_for_adoption_doctor_and_probes.rs`.
mod module_list_of_the_guest_drivers_for_adoption_doctor_and_probes;
/// Re-exports every public module declared in `module_list_of_the_guest_drivers_for_adoption_doctor_and_probes.rs` under its crate root name.
pub use module_list_of_the_guest_drivers_for_adoption_doctor_and_probes::*;

/// Declares the module list in `module_list_of_the_guest_drivers_for_locks_settling_removals_and_zfs.rs`.
mod module_list_of_the_guest_drivers_for_locks_settling_removals_and_zfs;
/// Re-exports every public module declared in `module_list_of_the_guest_drivers_for_locks_settling_removals_and_zfs.rs` under its crate root name.
pub use module_list_of_the_guest_drivers_for_locks_settling_removals_and_zfs::*;

/// What:
///  JavaScript number spelling and whitespace trimming for seed validation and parsing.
/// Why:
///  Captured error messages and seed text follow ECMAScript number and trim rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // String(value); text.trim();
/// ```
pub(crate) mod seeded_random_number_text;

/// What:
///  JavaScript array slice endpoint rules shared by the trace replay planners.
/// Why:
///  Content editing and window selection both follow `Array.prototype.slice` clamping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Array.prototype.slice(start, end)
/// ```
pub(crate) mod trace_replay_array_slice;

/// What:
///  Test-only reading of the committed trace-schedule reference corpus.
/// Why:
///  Fixture-driven tests share one parser for captures,
///  typed boundary records and expected windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test fixture JSON readers
/// ```
#[cfg(test)]
pub(crate) mod trace_replay_fixture_reading;

/// What:
///  Test-only parsing of fixture trace shapes and planned operations.
/// Why:
///  Captured trace rows become the typed boundary and plan records tests compare against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test fixture record JSON readers
/// ```
#[cfg(test)]
pub(crate) mod trace_replay_fixture_records;

/// What:
///  The command record and failure text shared by the concurrent process runner.
/// Why:
///  The public boundary re-exports these types and internal modules build commands from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandSpec = Readonly<{ command: string; args: readonly string[]; cwd: string; env: NodeJS.ProcessEnv; input?: string }>;
/// ```
pub(crate) mod concurrent_process_command;

/// What:
///  The process-wide registry of unsettled process groups and the group kill helper.
/// Why:
///  `killActiveGroups` stops every group the suite started when a scenario times out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const activeGroups = new Set<() => void>();
/// ```
pub(crate) mod concurrent_process_active_groups;

/// What:
///  The captured child result and the one-shot settlement state shared by waiters.
/// Why:
///  `outcome()` and marker waits read the same settlement result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = (async function settle() { ... })();
/// ```
pub(crate) mod concurrent_process_settlement;

/// What:
///  The starting function,
///  running handle and settlement capture of the concurrent process runner.
/// Why:
///  It starts one command through the shared supervisor in its own process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startProcess(spec);
/// ```
pub(crate) mod concurrent_process_start;

/// What:
///  The run helpers over the concurrent process runner.
/// Why:
///  `runProcess`,
///  `runChecked` and `runBytes` share one captured result and error message shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runChecked(spec); runBytes(spec); runProcess(spec);
/// ```
pub(crate) mod concurrent_process_commands;

/// What:
///  The marker file and optional text helpers for scenario waits.
/// Why:
///  Hook barriers wait for markers and logs that may not exist yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForMarker({ path, timeoutMs, isSettled });
/// ```
pub(crate) mod concurrent_process_markers;

/// What:
///  Shared fixture reading and recording stand-ins for the concurrent worker tests.
/// Why:
///  The launch,
///  foreign commit and worktree sidecar tests read the same captured references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only fixture helpers
/// ```
#[cfg(test)]
pub(crate) mod concurrent_worker_test_support;

/// What:
///  The recording process stand-in for the concurrent worker launch tests.
/// Why:
///  Captured launch cases need deterministic exits,
///  held starts and refusal without a wrapper service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recording process stand-in
/// ```
#[cfg(test)]
pub(crate) mod concurrent_worker_recording_process;

/// What:
///  Construction of the recording process stand-in from one captured case.
/// Why:
///  Launch and foreign tests parse fixture head answers and responses in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recording stand-in configured from a captured case
/// ```
#[cfg(test)]
pub(crate) mod concurrent_worker_recording_input;

/// What:
///  Replay of captured foreign commit cases against the recording stand-in.
/// Why:
///  The foreign commit test checks arguments,
///  environments and ledger records from one shared assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // foreign commit fixture assertions
/// ```
#[cfg(test)]
pub(crate) mod concurrent_worker_foreign_replay;

/// What:
///  Test-only typed loading of the concurrent observation fixture corpus.
/// Why:
///  Observation controls share one parser for captured reads,
///  inputs and expected values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/concurrent-observations/observation_cases.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod concurrent_observations_fixture_cases;

/// What:
///  Test-only replay of sibling leftover classification and push-rejection checks.
/// Why:
///  The read trait supplies those sibling checks to the observation fixture controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifyLeftovers } from './leftover-fixture.ts';
/// ```
#[cfg(test)]
pub(crate) mod concurrent_observations_fixture_pure_reads;

/// What:
///  Test-only replay of the observation read trait over captured fixture reads.
/// Why:
///  Observation logic runs against the durable TypeScript corpus without starting Git or services.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new FixtureReads(case.reads)
/// ```
#[cfg(test)]
pub(crate) mod concurrent_observations_fixture_reads;

/// What:
///  Test-only materialization of the captured Git read repository recipe.
/// Why:
///  Real Git read cases run against one deterministic disposable repository with symbolic commit names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture recipe builder for fixtures/concurrent-git-read/git-read-cases.json
/// ```
#[cfg(test)]
pub(crate) mod concurrent_git_read_test_repository;

/// What:
///  Test-only repository recipe materialization for the captured Git read fixtures.
/// Why:
///  The materializer builds the captured history and environment through the shared watched runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture recipe builder for fixtures/concurrent-git-read/git-read-cases.json
/// ```
#[cfg(test)]
pub(crate) mod concurrent_git_read_test_repository_recipe;

/// What:
///  Test-only recipe execution for the kept-evidence Git fixture.
/// Why:
///  The committed recipe data rebuilds the disposable history and refs shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture recipe builder for fixtures/scenario-kept-evidence/git_cases.json
/// ```
#[cfg(test)]
pub(crate) mod scenario_kept_evidence_git_recipe;

/// What:
///  Test-only materialization of the kept-evidence Git fixture recipe.
/// Why:
///  Git read cases run against one disposable repository with symbolic commit names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture recipe builder for fixtures/scenario-kept-evidence/git_cases.json
/// ```
#[cfg(test)]
pub(crate) mod scenario_kept_evidence_git_fixture;

/// What:
///  Test-only command and normalization methods for the kept-evidence fixture.
/// Why:
///  Tests resolve commit tokens and normalize commit IDs and fixture paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture handle methods for fixtures/scenario-kept-evidence/git_cases.json
/// ```
#[cfg(test)]
pub(crate) mod scenario_kept_evidence_git_normalize;

/// What:
///  Captured pure-case controls for the kept-evidence modules.
/// Why:
///  The TypeScript oracle pins names,
///  tokens,
///  parsers and judgement outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pure cases from fixtures/scenario-kept-evidence/pure_cases.json
/// ```
#[cfg(test)]
mod scenario_kept_evidence_pure_tests;

/// What:
///  Captured real-Git controls for the kept-evidence reads and settle wait.
/// Why:
///  The TypeScript oracle pins reference reads,
///  parsing and state transitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // git cases from fixtures/scenario-kept-evidence/git_cases.json
/// ```
#[cfg(test)]
mod scenario_kept_evidence_git_tests;

/// What:
///  Rust source declaration guards for the kept-evidence constants.
/// Why:
///  The wrapper's Rust names and keep-line markers must match the fixture constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // source readers from './scenario-phase-kill-fixture.unit.test.ts'
/// ```
#[cfg(test)]
mod scenario_kept_evidence_source_guard_tests;

/// What:
///  Test-only fixture readers and recording barrier stand-in for the shared-file hunk tests.
/// Why:
///  Both hunk and expectation tests read the captured TypeScript corpus through the same typed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only fixture helpers for fixtures/scenario-file-hunks
/// ```
#[cfg(test)]
pub(crate) mod scenario_file_hunks_test_support;

/// What:
///  Test-only typed readers for the scenario arrival barrier reference fixtures.
/// Why:
///  Prepared barrier and landing kill tests compare typed records against the captured TypeScript corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/scenario-arrival-barrier/prepared_commit_barrier_cases.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod scenario_arrival_barrier_reference_fixtures;

/// What:
///  Conversions and filesystem helpers around the existing observation read ports.
/// Why:
///  The live reader keeps its trait methods short while reusing existing Git,
///  process and notice components.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // helper functions shared by the live observation reader
/// ```
pub(crate) mod scenario_live_observations_conversions;

/// What:
///  Test-only typed records for the committed live observation reader fixture.
/// Why:
///  Tests load every captured case through named records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('live_reader_cases.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_fixture_cases;

/// What:
///  Test-only fixture loading and disposable repository setup for the live reader controls.
/// Why:
///  The reader tests share one deterministic repository and normalization helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // materialize the captured repository recipe
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_fixture;

/// What:
///  Test-only replay of every captured read case against the live reader.
/// Why:
///  The fixture suite compares real Git,
///  process and filesystem evidence with the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases.treeBytes) { ... }
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_reader_read_steps;

/// What:
///  Test-only replay of the command,
///  worktree,
///  common-entry and pure decision cases.
/// Why:
///  The fixture suite compares process outcomes and filesystem reads with the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runProcess({ command, args, cwd, env });
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_reader_command_steps;

/// What:
///  Test-only replay of the notice,
///  leftover rejection and complete run observation cases.
/// Why:
///  These cases prove useful evidence and rejection through the live reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await observeRun({ repository, ledger, checks, expectations: [] });
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_reader_observation_steps;

/// What:
///  Test-only typed readers for the committed shared-file workload corpus and current-service reports.
/// Why:
///  The workload controls compare repository options,
///  seeded decisions,
///  expectations,
///  observations and rejections against the durable TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/workload-shared-edits/workload_shared_edits_cases.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod workload_shared_edits_reference_fixtures;

/// What:
///  Test-only recording process and service stand-ins for the shared-file workload flow controls.
/// Why:
///  The flow tests need marker writing,
///  configured exits and restart ordering without a live wrapper service or host Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recording worker process and server stand-ins
/// ```
#[cfg(test)]
pub(crate) mod workload_shared_edits_recording_standins;

/// What:
///  Test-only repository construction and option conversion for the shared-file workload controls.
/// Why:
///  Fixture-driven flow tests share one disposable repository builder and synthetic attempt builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only workflow helpers
/// ```
#[cfg(test)]
pub(crate) mod workload_shared_edits_test_support;

/// What:
///  Test-only typed readers for the workload index and replay degradation fixture.
/// Why:
///  The controls compare repository options,
///  ledger snapshots,
///  invocations and rejections through named records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/workload-index-and-degradation/workload-index-and-degradation.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod workload_index_and_degradation_reference_fixtures;

/// What:
///  Test-only recording process stand-in for the workload index and replay degradation cases.
/// Why:
///  The captured cases run without Git or a wrapper service through one typed process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert stand-in programs that answer from a mode file and log each invocation
/// ```
#[cfg(test)]
pub(crate) mod workload_index_and_degradation_recording_process;

/// What:
///  The typed service boundary and workload dispatch for service-death scenarios.
/// Why:
///  Production delegates to the live service while controls use an isolated stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // service methods called from the scenario workloads
/// ```
pub(crate) mod workload_service_death_operations;

/// What:
///  The phase-kill workload and its recovery commit helper.
/// Why:
///  Arms a service fault,
///  commits with two agents,
///  restarts and judges the kept references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recoverAndCommit } from './scenario-phase-kill-fixture.ts';
/// ```
pub(crate) mod workload_service_death_phase_kill;

/// What:
///  The external service-kill workloads.
/// Why:
///  Runs the seeded offset kill and the claimed after-commit work kills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // killServiceAtOffset and killServiceDuringWork
/// ```
pub(crate) mod workload_service_death_service_kill;

/// What:
///  Test-only readers and normalizers for the service-death workload fixtures.
/// Why:
///  Captured options,
///  workloads and rejections are compared through typed fixture records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/workload-service-death/repository_options.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod workload_service_death_fixture;

/// What:
///  Shared state and disposable repository setup for service-death controls.
/// Why:
///  Workload controls replay captured decisions without a live wrapper or service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = { events: [], log: '', invocations: [], config };
/// ```
#[cfg(test)]
pub(crate) mod workload_service_death_fake_world;

/// What:
///  The recording process stand-in and queue launcher for service-death controls.
/// Why:
///  Captured launches and held queued commits run without real wrapper processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = recordingProcess();
/// ```
#[cfg(test)]
pub(crate) mod workload_service_death_fake_process;

/// What:
///  The recording service and real-Git stand-ins for service-death controls.
/// Why:
///  Captured service calls and kept-reference answers run without a live service or Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = recordingService(); const runner = recordingRealGit();
/// ```
#[cfg(test)]
pub(crate) mod workload_service_death_fake_adapters;

/// What:
///  Captured service-death repository options and metadata controls.
/// Why:
///  Pins the per-scenario generator forks,
///  seed bytes,
///  constants and unknown-name refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(repositoryOptions(random)).toEqual(captured.options)
/// ```
#[cfg(test)]
mod workload_service_death_options_tests;

/// What:
///  Captured accepted service-death workload controls.
/// Why:
///  Pins expectations,
///  ledgers,
///  digests and live report rows against the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await scenario.run(context)).toEqual(captured.ok)
/// ```
#[cfg(test)]
mod workload_service_death_cases_tests;

/// What:
///  Rejected service-death workload and queue controls.
/// Why:
///  Pins the captured negative paths and extra typed boundary refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(run()).rejects.toThrow(captured.error.message)
/// ```
#[cfg(test)]
mod workload_service_death_rejection_tests;

/// What:
///  Repository options for the amend and branch-switch scenarios.
/// Why:
///  Seed files and repository overrides are derived from each scenario's seeded fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions, seedTexts } from './scenario-helper-fixture.ts';
/// ```
pub(crate) mod workload_amend_and_switch_repository_options;

/// What:
///  Adapts the injected process boundary to the repository command runner trait.
/// Why:
///  Existing real-Git setup and observation helpers issue commands through that trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (command) => process.start(command).then((r) => r.outcome) };
/// ```
pub(crate) mod workload_amend_and_switch_runner;

/// What:
///  The baseline amend and partially staged index workloads.
/// Why:
///  These two definitions rewrite history or commit an index entry without a landing race.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { amend, lintStaged } from './scenario-baseline-amend-fixture.ts';
/// ```
pub(crate) mod workload_amend_and_switch_baseline;

/// What:
///  The amend-during-commits workload with explicit-path bystanders.
/// Why:
///  One amend races three concurrent bystander commits on disjoint files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const amendDuringCommits = AMEND_SWITCH_SCENARIOS[0];
/// ```
pub(crate) mod workload_amend_and_switch_amend_during_commits;

/// What:
///  The branch-switch-during-commit workload.
/// Why:
///  A held commit must not land on the branch switched to while its editor is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const branchSwitch = AMEND_SWITCH_SCENARIOS[1];
/// ```
pub(crate) mod workload_amend_and_switch_branch_switch;

/// Select repository setup and execution together for the live catalog.
mod concurrent_live_workloads;

/// What:
///  The guest cancel-and-settle driver's constants,
///  paths and script text.
/// Why:
///  Scripts and defaults stay pure so captured cases can compare them exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as scripts from './cancel-and-settle-commands-guest.ts';
/// ```
mod check_guest_cancel_and_settle_scripts;

/// What:
///  The guest cancel-and-settle driver's option,
///  environment and backend resolution.
/// Why:
///  The shared guest option modules own parsing while this binding injects defaults and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { options } from './mvm-guest-options.ts';
/// ```
mod check_guest_cancel_and_settle_options;

/// What:
///  The guest recipe binding for create,
///  prepare and destroy.
/// Why:
///  The shared recipe argument builder takes an injected path for disposable fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGuestRecipeStep } from './mvm-guest-recipe-step.ts';
/// ```
mod check_guest_cancel_and_settle_recipe;

/// What:
///  The detached build and arm run step of the guest cancel-and-settle driver.
/// Why:
///  Shared detached script,
///  pull,
///  completion and arm log helpers own every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await run({ chosen });
/// ```
mod check_guest_cancel_and_settle_run;

/// What:
///  Validation,
///  dispatch and whole-run lifecycle of the guest cancel-and-settle driver.
/// Why:
///  The TypeScript driver checks the step before creating its log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(options);
/// ```
mod check_guest_cancel_and_settle_steps;
