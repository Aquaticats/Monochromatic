//! Shared Rust support for mutation testing.
//!
//! Keeps the shared mutation operations separate from the Git-specific controls.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `container_options_constants.rs`:
//!   defaults,
//!   option flags and protocol names.
//! - `container_options_errors.rs`:
//!   typed tooling failure and exact diagnostics.
//! - `container_options_disk_weight_types.rs`:
//!   disk-weight records and injected options.
//! - `container_options_cgroup_files.rs`:
//!   read-only cgroup file probes.
//! - `container_options_cgroup_support.rs`:
//!   rootful and rootless io.weight support checks.
//! - `container_options_disk_weight.rs`:
//!   disk-weight builder and support dispatch.
//! - `container_options_limits.rs`:
//!   container limits,
//!   arithmetic and argument builders.
//! - `container_options_limit_options.rs`:
//!   container limit option parser.
//! - `container_options_clap.rs`:
//!   reusable clap command-line limit options.
//! - `container_options_user.rs`:
//!   Podman keep-id user namespace argument.
//! - `container_options_systemd_run.rs`:
//!   capped transient systemd user unit arguments.
//! - `container_options_task_arguments.rs`:
//!   campaign task argument builder.

/// What:
///  Fixed defaults,
///  option flags and protocol names of the mutation container helpers.
/// Why:
///  Callers share one spelling of every flag and numeric bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as constants from './constants.ts';
/// ```
pub mod container_options_constants;

/// What:
///  The typed tooling error with the exact TypeScript diagnostic sentences.
/// Why:
///  Rejected options branch by variant and compare one rendered message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod container_options_errors;

/// What:
///  Records and injected inputs for the disk-weight and cgroup checks.
/// Why:
///  File probes,
///  support checks and the public builder share one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DiskWeightOptions, DiskWeightSupport } from './disk-weight-options.ts';
/// ```
pub mod container_options_disk_weight_types;

/// What:
///  Read-only cgroup filesystem probes and kernel io.weight detection.
/// Why:
///  Disk-weight support is observed without starting a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as files from './disk-weight-files.ts';
/// ```
pub mod container_options_cgroup_files;

/// What:
///  Rootful and rootless cgroup hierarchy support checks.
/// Why:
///  Only a proved absence drops the disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hierarchyVersionOf, rootfulSupportOf, rootlessSupportOf } from './disk-weight-support.ts';
/// ```
pub mod container_options_cgroup_support;

/// What:
///  Public disk-weight support dispatch and Podman weight arguments.
/// Why:
///  Started containers take the least weight unless the switch or cgroup tree proves otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diskWeightArguments, diskWeightSupportOf } from '@monochromatic-dev/container-limit-core/ts';
/// ```
pub mod container_options_disk_weight;

/// What:
///  Container limits,
///  validation,
///  arithmetic and Podman argument builders.
/// Why:
///  Defaults and overrides stay pure and testable before any container starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as limits from './container-limits.ts';
/// ```
pub mod container_options_limits;

/// What:
///  Parser for the memory,
///  CPU and process limit options.
/// Why:
///  Tasks strip these options before their own grammar sees the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseContainerLimitOptions } from './container-limits.ts';
/// ```
pub mod container_options_limit_options;

/// What:
///  Reusable clap command-line options for container limits.
/// Why:
///  Rust commands get generated usage while validation keeps the shared exact diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Args } from 'clap';
/// ```
pub mod container_options_clap;

/// What:
///  Podman keep-id user namespace argument builder.
/// Why:
///  Bind-mounted output belongs to the host user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepIdArguments } from './container-user.ts';
/// ```
pub mod container_options_user;

/// What:
///  Capped transient systemd user unit argument builder.
/// Why:
///  Unit bounds,
///  expansion and the shell body stay in one argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildSystemdRunArguments } from './systemd-run-arguments.ts';
/// ```
pub mod container_options_systemd_run;

/// What:
///  Campaign task argument builder for timeouts,
///  scopes and container limits.
/// Why:
///  Forwarding order matches what the task parser reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildTaskArguments } from './task-arguments.ts';
/// ```
pub mod container_options_task_arguments;

/// What:
///  Linear character-set checks and replacements for option validation.
/// Why:
///  The validators need one-pass membership tests and hyphenation before any command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { usesOnly, startsThenUses, hyphenateOutside, isPositiveWholeNumber }
///   from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';
/// ```
pub mod mutation_arguments_character_sets;

/// What:
///  Defaults,
///  option flags,
///  limits and accepted character sets of the shared mutation arguments.
/// Why:
///  Parsers and messages read one named source for every fixed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as constants from './constants.ts';
/// ```
pub mod mutation_arguments_constants;

/// What:
///  The operational error carrying the exact message of a rejected option.
/// Why:
///  Callers print the message without a stack trace and fixtures compare its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod mutation_arguments_error;

/// What:
///  JavaScript-compatible quoting and optional text rendering for error messages.
/// Why:
///  Captured messages interpolate `JSON.stringify` and `undefined` exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value); String(optionalValue);
/// ```
pub mod mutation_arguments_json_text;

/// What:
///  Pure POSIX lexical path join and resolve matching Node's `path.posix`.
/// Why:
///  Defaults and relative flag paths resolve against an injected working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
pub mod mutation_arguments_paths;

/// What:
///  The typed one-or-two pass campaign value and its exact rejection.
/// Why:
///  Launcher options and campaign parsers share one accepted grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Passes = 1 | 2; // passesOf(value)
/// ```
pub mod mutation_arguments_passes;

/// What:
///  Fallible validators for labels,
///  image names,
///  numbers and environment entries.
/// Why:
///  Every option is checked before a unit starts and names its rejected value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plainName, systemdValue, positiveWholeNumber, nonEmptyText, environmentEntry, imageRepositoryName, imageTagName } from './validate.ts';
/// ```
pub mod mutation_arguments_validate;

/// What:
///  Builders for unit names,
///  log paths and image tags of one campaign file.
/// Why:
///  Hostile file names are sanitized and checked against systemd and Podman limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stemOf, buildUnitName, buildLogBase, buildImageTag } from './names.ts';
/// ```
pub mod mutation_arguments_names;

/// What:
///  Command-line arguments forwarded to a scoped campaign task.
/// Why:
///  The forwarded flags and their order are pinned by the captured fixture corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildTaskArguments } from './task-arguments.ts';
/// ```
pub mod mutation_arguments_task_arguments;

/// What:
///  The exact launcher usage text appended to every option error.
/// Why:
///  The rejection messages include this text byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { launcherUsage } from './launcher-usage.ts';
/// ```
pub mod mutation_arguments_launcher_usage;

/// What:
///  Campaign option parsers for timeouts,
///  examine patterns,
///  file scopes,
///  passes and baseline skips.
/// Why:
///  Product scoped tasks and the launcher share these validation rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as campaignOptions from './campaign-options.ts';
/// ```
pub mod mutation_arguments_campaign_options;

/// What:
///  The validated launcher options record and its parser error classification.
/// Why:
///  Callers consume typed option fields without rereading command-line text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Environment, LauncherOptions } from './options.ts';
/// ```
pub mod mutation_arguments_launcher_options;

/// What:
///  The typed raw launcher command-line fields clap reads.
/// Why:
///  Option flags and positionals become typed fields before any value is validated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ args: argv, allowPositionals: true, strict: true, options })
/// ```
pub mod mutation_arguments_launcher_flags;

/// What:
///  Flag-or-environment fallbacks and usage-suffixed option error text.
/// Why:
///  Launcher options keep Node's nullish coalescing and shared usage suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// flag ?? environment[variable]; `${message}\n\n${launcherUsage}`
/// ```
pub mod mutation_arguments_option_fallbacks;

/// What:
///  The fallible launcher command-line parser built on clap.
/// Why:
///  It applies defaults,
///  environment fallbacks and every validator without executing commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseLauncherOptions } from './options.ts';
/// ```
pub mod mutation_arguments_options;

/// Refusal messages and the error type shared by the Rust module scanners.
pub mod rust_module_error;

/// Insertion-ordered sets of names used by the scanners.
pub mod rust_module_string_set;

/// Lexical path resolution and source reading for the scanners.
pub mod rust_module_paths;

/// Rust lexical token scanner used by the module and import scanners.
pub mod rust_module_tokens;

/// `mod name;` declarations,
/// path attributes and inline module nesting.
pub mod rust_module_declarations;

/// Names a file references through crate roots and root re-exports.
pub mod rust_module_scan;

/// Cargo target discovery from `Cargo.toml`.
pub mod rust_module_cargo_targets;

/// Target module trees,
/// file references and root re-exports.
pub mod rust_module_target_scan;

/// Test scopes that can reach mutated files,
/// as nextest filtersets.
pub mod rust_module_test_scope;

/// Repository-wide mutant kinds excluded from campaigns.
pub mod rust_module_excluded_mutants;

/// Shared fixture readers and disposable crate copies for the scanner tests.
#[cfg(test)]
mod rust_module_test_support;

/// Assertion helpers for the captured scanner fixture suites.
#[cfg(test)]
mod rust_module_test_cases;

/// What:
///  Fixed record names,
///  exit statuses and protocol values of mutation campaigns.
/// Why:
///  Ledger,
///  protocol and report modules share one spelling for every persistent record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as constants from './constants.ts';
/// ```
pub mod campaign_record_constants;

/// What:
///  The shared failure type with JavaScript error names and Node error codes.
/// Why:
///  Record readers and writers must keep the exact refusal behavior TypeScript provided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class CargoMutantsToolingError extends Error {}
/// ```
pub mod campaign_record_error;

/// What:
///  The insertion-ordered JSON value tree and its JavaScript-compatible writers.
/// Why:
///  Campaign identity and composed outcomes compare byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(value, null, 2) + '\n'
/// ```
pub mod campaign_record_json;

/// What:
///  The JSON parser that fills the insertion-ordered value tree.
/// Why:
///  Record files need JavaScript `JSON.parse` semantics and key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text)
/// ```
pub mod campaign_record_json_parse;

/// What:
///  JavaScript-compatible compact and pretty writers for the ordered JSON tree.
/// Why:
///  Campaign keys and evidence files need exact JSON.stringify bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(value, null, 2) + '\n'
/// ```
pub mod campaign_record_json_write;

/// What:
///  A SHA-256 digest for campaign keys.
/// Why:
///  Use the catalog's sha2 implementation for the bytes of each key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // createHash('sha256').update(text).digest('hex')
/// ```
pub mod campaign_record_sha256;

/// What:
///  The path join helper used by every record module.
/// Why:
///  Evidence and attempt paths join the way Node's `path.join` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
pub mod campaign_record_path;

/// What:
///  The one-pass and two-pass campaign modes.
/// Why:
///  Identity records and resume checks name the mode without magic numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passes?: 2
/// ```
pub mod campaign_record_passes;

/// What:
///  The scored mutant names grouped by outcome,
///  with count and union helpers.
/// Why:
///  Readers,
///  seeds and reports share one typed record for the four outcome lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ScoredNames = { caught: string[]; missed: string[]; timeout: string[]; unviable: string[] };
/// ```
pub mod campaign_record_scored_names;

/// What:
///  Shared text and JSON file reads for campaign records.
/// Why:
///  Record readers decode and parse files with one failure classification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await readFile(path, 'utf8'); JSON.parse(text);
/// ```
pub mod campaign_record_files;

/// What:
///  The campaign key,
///  identity record,
///  attempt directories and scored list readers.
/// Why:
///  A campaign finds and resumes its evidence directory through these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as ledger from './campaign-ledger.ts';
/// ```
pub mod campaign_record_ledger;

/// What:
///  The started-marker protocol record of an attempt directory.
/// Why:
///  A later reader distinguishes attempts made by a marker-aware runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recordStartedMarkerProtocol(attemptDirectory)
/// ```
pub mod campaign_record_protocol;

/// What:
///  Readers and copiers of per-attempt report files.
/// Why:
///  Report composition reads outcomes and copies logs,
///  diffs and the mutant list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as attempts from './campaign-report-attempts.ts';
/// ```
pub mod campaign_record_report_attempts;

/// What:
///  The composed campaign report and cumulative status.
/// Why:
///  Callers read one report and status after every attempt or two passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as report from './campaign-report.ts';
/// ```
pub mod campaign_record_report;

/// What:
///  The resume record reader and writer for the next campaign attempt.
/// Why:
///  Opening an attempt reads earlier scored names and seeds the names to leave out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const attempt = await openAttempt({ evidence, inherited });
/// ```
pub mod campaign_record_resume;

/// What:
///  JavaScript number parsing and rendering shared by the claim identity modules.
/// Why:
///  Status ids,
///  cgroup limits and environment values follow JavaScript number rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(text); String(value);
/// ```
pub mod claim_identity_number_text;

/// What:
///  Typed tooling and system failures of the claim identity modules.
/// Why:
///  Application refusals keep exact sentences while system errors keep Node codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod claim_identity_errors;

/// What:
///  Read-only filesystem access for process and cgroup readers.
/// Why:
///  Production reads the host paths while tests hand in disposable fake trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, readlink, readdir } from 'node:fs/promises';
/// ```
pub mod claim_identity_proc_files;

/// What:
///  Claim record text,
///  claim paths and claim generation listings.
/// Why:
///  A claim file records a released owner or a process identity in one text grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encodeClaimRecord, decodeClaimRecord, claimPath, listGenerations } from './claim-record.ts';
/// ```
pub mod claim_identity_record;

/// What:
///  Process identity reads for start time,
///  birth text,
///  boot id and PID namespace.
/// Why:
///  A process id alone is reused and meaningful only inside its PID namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startTicksFromStat, parseBirth, readBootId, readProcessBirth, readPidNamespace, currentProcessIdentity } from './process-identity.ts';
/// ```
pub mod claim_identity_process_identity;

/// What:
///  Search visible process entries for an owner from another PID namespace.
/// Why:
///  Only a matching inner id and start time or a complete view can decide the owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { innerPidFromStatus, scanForOwner } from './foreign-process-scan.ts';
/// ```
pub mod claim_identity_foreign_process_scan;

/// What:
///  Liveness judgement for a recorded claim owner.
/// Why:
///  No file age ends a claim;
///  evidence about the recorded process does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { liveOwnerPid, noLiveOwner } from './claim-liveness.ts';
/// ```
pub mod claim_identity_claim_liveness;

/// What:
///  Process limits,
///  test case widths and process-limit diagnostics.
/// Why:
///  A control group counts threads as well as processes and bounds concurrent cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nearestPidsLimit, ownPidsLimit, casesWithin, casesWithinRun, processLimitMessage, mentionsProcessLimit } from './process-limits.ts';
/// ```
pub mod claim_identity_process_limits;

/// What:
///  Builds the quoted shell body of one campaign unit.
/// Why:
///  Every forwarded argument must stay one literal shell word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildShellBody } from './shell-body.ts';
/// ```
pub mod mutation_plan_shell_body;

/// What:
///  Builds the ordered environment entries every unit of one launch runs with.
/// Why:
///  The tag comes first and the launcher's TMPDIR,
///  PATH and HOME win at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildUnitEnvironment } from './unit-environment.ts';
/// ```
pub mod mutation_plan_unit_environment;

/// What:
///  Plans one capped systemd unit per file without starting anything.
/// Why:
///  Names,
///  logs,
///  tags and forwarded arguments are checked before a launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planUnits } from './plan.ts';
/// ```
pub mod mutation_plan_unit_plan;

/// What:
///  Typed campaign definitions,
///  manifest facts,
///  build context and hook traits.
/// Why:
///  Products supply names,
///  limits and hooks through one shared shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CampaignDefinition, ManifestFacts, BeforeBuildContext } from './campaign-definition.ts';
/// ```
pub mod mutation_plan_campaign_definition;

/// What:
///  Pure command rewrites that select tests and skip a baseline run.
/// Why:
///  Both passes and baseline proofs use the same captured command rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectTestsArguments, skipBaselineArguments } from './campaign-files.ts';
/// ```
pub mod mutation_plan_campaign_pass_commands;

/// What:
///  Finds and opens a campaign evidence directory with an injected lock.
/// Why:
///  Key parts and pass modes bind kept outcomes to the conditions that scored them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openCampaign, prepareAttempt } from './campaign-attempt.ts';
/// ```
pub mod mutation_plan_campaign_key_parts;

/// What:
///  Runs pass one of a two-pass campaign and records its exit status.
/// Why:
///  Pass two starts only when pass one scored every mutant it listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPassOne } from './campaign-pass-one.ts';
/// ```
pub mod mutation_plan_campaign_pass_one;

/// What:
///  Builds pass survivor lists,
///  two-pass exit records and failure text.
/// Why:
///  Two-pass orchestration and its captured results share these pure record helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // survivorsOf, unscoredSurvivors, writeTwoPassExitRecord, campaignFailureMessage
/// ```
pub mod mutation_plan_campaign_pass_records;

/// What:
///  Runs both passes of a two-pass campaign and keeps one report.
/// Why:
///  Pass two sees only pass one's missed and timed-out survivors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTwoPasses } from './campaign-passes.ts';
/// ```
pub mod mutation_plan_campaign_passes;

/// What:
///  Applies an async operation to each item in order,
///  one after another.
/// Why:
///  Host work that must not overlap keeps a deterministic start order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mapInSequence } from './in-sequence.ts';
/// ```
pub mod mutation_plan_in_sequence;

/// What:
///  Typed outcomes of supervised programs,
///  signal names and exit-status mapping.
/// Why:
///  Program runners share one result record and Node-compatible signal names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramResult = { status: number; stderr: string };
/// ```
pub mod bounded_tool_output;

/// What:
///  Typed failures of the supervised program runner.
/// Why:
///  Start,
///  wait,
///  deadline and tooling refusals keep Node error names and exact messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod bounded_tool_error;

/// What:
///  Process-group end and the fixture reaper.
/// Why:
///  A fixture program and its descendants end with their leader or their owner process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { killGroup, watchGroup, unwatchGroup } from './fixture-process-group.ts';
/// ```
pub mod bounded_tool_process_group;

/// What:
///  Typed options for one supervised tool call.
/// Why:
///  The program,
///  captured and fixture runners share one options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = { deadlineMs?: number; stdin: StandardInput; stdout: OutputTarget; stderr: OutputTarget };
/// ```
pub mod bounded_tool_command_options;

/// What:
///  Bridge from synchronous callers to the tokio supervisor.
/// Why:
///  Sync calls run in place on a multi-thread runtime and on a fresh runtime otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await future;
/// ```
pub mod bounded_tool_runtime_bridge;

/// What:
///  Reusable typed tool calls with working directory,
///  arguments,
///  standard-input bytes and bounded captured output under tokio.
/// Why:
///  Git and fixture callers share one supervised command API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await runCaptured({ program, args, capture: true });
/// ```
pub mod bounded_tool_command;

/// What:
///  The typed request that builds a command and chooses its deadline.
/// Why:
///  The Git crate names program,
///  arguments,
///  working directory and input bytes in one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { program: string; args: string[]; cwd?: string; input?: Buffer };
/// ```
pub mod bounded_tool_command_request;

/// What:
///  The `runProgram` behavior with status,
///  captured standard error and optional deadline.
/// Why:
///  Launch and claim-sync callers need the exact TypeScript result and diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runProgram } from './run-program.ts';
/// ```
pub mod bounded_tool_program;

/// What:
///  The `runCaptured` behavior with status,
///  signal name and both captured streams.
/// Why:
///  Podman and scope callers need exact captured outcomes and environment replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCaptured } from './run-captured.ts';
/// ```
pub mod bounded_tool_captured;

/// What:
///  Disposable fixture directory layout and environment.
/// Why:
///  Fixture programs run in a clean directory under the build directory with recorded artifacts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fake = await createFakePodman();
/// ```
pub mod bounded_tool_fixture_directory;

/// What:
///  Readers for fixture call logs and evidence trees.
/// Why:
///  Fixture outcomes compare recorded calls and target files consistently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTree, splitCalls } from './fixture-program-reading.ts';
/// ```
pub mod bounded_tool_fixture_reading;

/// What:
///  The `runInFixture` behavior with ceilings,
///  process groups and artifact reads.
/// Why:
///  Fixture controls run native programs without leaving descendants or losing recorded artifacts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runInFixture, runShellCommand } from './run-fixture-program.ts';
/// ```
pub mod bounded_tool_run_fixture;

/// What:
///  Executors for the inert modes of the native fixture helper binary.
/// Why:
///  The helper binary parses its modes with clap and delegates each inert behavior to one tested function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runMode(mode): number { ... }
/// ```
pub mod bounded_tool_fixture_actions;

/// What:
///  Typed refusals and errors of the local campaign file and lock lifecycle modules.
/// Why:
///  Ported operations keep exact TypeScript sentences and Node codes while reusing the existing
///  campaign record and claim identity failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod campaign_files_errors;

/// What:
///  Object-shape and missing-file guards matching `fs-guards.ts`.
/// Why:
///  Record readers and claim readers branch on record shape and `ENOENT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isRecord, isMissing } from './fs-guards.ts';
/// ```
pub mod campaign_files_guards;

/// What:
///  Campaign command,
///  Containerfile,
///  test selection,
///  exit record and failure message builders.
/// Why:
///  The campaign key and evidence bytes depend on their exact values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as campaignFiles from './campaign-files.ts';
/// ```
pub mod campaign_files_build;

/// What:
///  Closed-file and directory sync through GNU coreutils under the shared program supervisor.
/// Why:
///  Claim publication and release flush their written path and directory entry before returning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { syncWrittenPath } from './sync-written-path.ts';
/// ```
pub mod campaign_files_sync;

/// What:
///  Private claim files,
///  exclusive publication,
///  released tombstones and claim reads.
/// Why:
///  A claim series publishes whole records without waiting or replacing a generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as claimFiles from './claim-files.ts';
/// ```
pub mod campaign_files_claim_files;

/// What:
///  The earlier release's kernel advisory lock on a campaign evidence directory.
/// Why:
///  A campaign of the earlier release never looks at a claim file and still excludes this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdLegacyLock } from './legacy-flock.ts';
/// ```
pub mod campaign_files_legacy_lock;

/// What:
///  The process id and proc filesystem roots used to judge claim owners.
/// Why:
///  Production and controls share one runtime record for liveness reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { selfPid: number; procRoot: string; bootIdPath: string };
/// ```
pub mod campaign_files_owner_claim_runtime;

/// What:
///  Optional test pauses between claim listing,
///  publication and the newer-generation check.
/// Why:
///  Controls reproduce stale listings and lost publications at those exact points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { afterListing?: () => Promise<void>; afterPublishing?: () => Promise<void> };
/// ```
pub mod campaign_files_owner_claim_hooks;

/// What:
///  Numbered owner claim acquisition,
///  liveness lookup and idempotent release.
/// Why:
///  Another live owner refuses a claim while a killed owner's claim is replaced by the next number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeClaim, liveOwnerOf } from './owner-claim.ts';
/// ```
pub mod campaign_files_owner_claim;

/// What:
///  The campaign evidence lock combining a numbered claim and the legacy kernel lock.
/// Why:
///  One campaign directory has one live run across both releases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { acquireCampaignLock } from './campaign-lock.ts';
/// ```
pub mod campaign_files_lock;

/// What:
///  A wake-up on the first change in a watched directory.
/// Why:
///  A waiting gate learns of a released slot promptly while a missing or closed watch stays silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchDirectoryChanges } from './directory-watch.ts';
/// ```
pub mod campaign_files_watch;

/// What:
///  Opening a campaign directory and preparing its next local attempt.
/// Why:
///  The campaign key,
///  lock,
///  identity and seeded attempt stay in one inert flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openCampaign, prepareAttempt } from './campaign-attempt.ts';
/// ```
pub mod campaign_files_attempt;

/// What:
///  Fixed defaults,
///  protocol values and executable names of the gate slot limiter.
/// Why:
///  Options,
///  notices and lock probes share one spelling of every flag and bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as constants from './constants.ts';
/// ```
pub mod gate_slot_constants;

/// What:
///  Exact usage text of the gate slot limiter.
/// Why:
///  Captured rejection messages include this text byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateSlotUsage } from './gate-slot.ts';
/// ```
pub mod gate_slot_usage;

/// What:
///  Typed failures of the gate slot limiter.
/// Why:
///  Rejected states and system errors render the captured diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod gate_slot_errors;

/// What:
///  Clap option fields of the gate slot limiter.
/// Why:
///  The command-line contract is declared once as typed clap arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parseArgs options table
/// ```
pub mod gate_slot_cli_flags;

/// What:
///  Parsing,
///  defaults and slot naming helpers of the gate slot limiter.
/// Why:
///  Every option is validated before a slot is taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGateSlotArguments } from './gate-slot.ts';
/// ```
pub mod gate_slot_arguments;

/// What:
///  Numbered claim file operations for gate slots.
/// Why:
///  Exclusive publication and atomic release decide slot ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as claimFiles from './claim-files.ts';
/// ```
pub mod gate_slot_claim_files;

/// What:
///  Claim taking and live-owner lookup for gate slots.
/// Why:
///  A free slot is claimed and a dead holder is taken over without a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeClaim, liveOwnerOf } from './owner-claim.ts';
/// ```
pub mod gate_slot_claims;

/// What:
///  Shared legacy-lock probe calls.
/// Why:
///  Probing and holding the earlier release's lock share no-follow opening and flock status checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as legacyFlock from './legacy-flock.ts';
/// ```
pub mod gate_slot_legacy_common;

/// What:
///  One-time legacy-lock probe.
/// Why:
///  A gate asks whether an earlier-release gate holds a slot lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeLegacyLock } from './legacy-flock.ts';
/// ```
pub mod gate_slot_legacy_probe;

/// What:
///  Keeping the earlier release's kernel lock.
/// Why:
///  A waiting earlier-release gate sees a held lock while this gate's claim lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdLegacyLock } from './legacy-flock.ts';
/// ```
pub mod gate_slot_legacy_hold;

/// What:
///  Taking one host-wide slot or reporting every holder.
/// Why:
///  The limiter takes the lowest free slot without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeAnySlot } from './gate-slot-taking.ts';
/// ```
pub mod gate_slot_taking;

/// What:
///  Directory change watch for waiting gates.
/// Why:
///  A released slot wakes a waiting gate before the fallback poll interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchDirectoryChanges } from './directory-watch.ts';
/// ```
pub mod gate_slot_directory_watch;

/// What:
///  Running the gated command at the lowest priority.
/// Why:
///  Signals reach the command's whole process group and its status becomes the gate's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runNicedCommand } from './gate-slot-command.ts';
/// ```
pub mod gate_slot_command;

/// What:
///  Slot wait loop,
///  notices and command execution.
/// Why:
///  The gate waits only while every slot is held and gives its slot back after the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runInSlot } from './gate-slot-run.ts';
/// ```
pub mod gate_slot_run;

/// What:
///  The typed failure record shared by the mutation unit helper modules.
/// Why:
///  Tooling refusals print their exact sentence while host failures keep their own name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod mutation_units_failure;

/// What:
///  The captured-command integration shared by Podman,
///  image lookup,
///  cargo listing and unit starts.
/// Why:
///  Production starts programs through the shared program-watching library while tests inject inert results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCaptured } from './run-captured.ts';
/// ```
pub mod mutation_units_command;

/// What:
///  JavaScript-compatible trimming of program output.
/// Why:
///  Captured diagnostics trim the same whitespace set as String.prototype.trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim()
/// ```
pub mod mutation_units_text;

/// What:
///  Start-line and wait-hint formatters for launched units.
/// Why:
///  The launcher prints these exact lines for successful and refused units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatStartLine, formatWaitHint } from './report.ts';
/// ```
pub mod mutation_units_report;

/// What:
///  Unit environment entries,
///  Podman inspection environment and image references.
/// Why:
///  Units and image calls share one ordered environment and reference rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildUnitEnvironment } from './unit-environment.ts';
/// import { inspectionEnvironment, imageReferenceOf } from './unit-images.ts';
/// ```
pub mod mutation_units_environment;

/// What:
///  The typed plan record of one campaign unit.
/// Why:
///  Launching and image preparation read one shared plan shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { UnitPlan } from './plan.ts';
/// ```
pub mod mutation_units_unit_plan;

/// What:
///  Starting one transient systemd user unit through the captured command runner.
/// Why:
///  The launcher records whether systemd-run accepted each unit and prints its error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startUnit } from './start-units.ts';
/// ```
pub mod mutation_units_start;

/// What:
///  Launching every planned unit concurrently and summarizing started and refused units.
/// Why:
///  Independent units start together while a partial launch still exits nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { launchUnits } from './launch-units.ts';
/// ```
pub mod mutation_units_launch;

/// What:
///  Making and checking every unit image tag with Podman before any unit starts.
/// Why:
///  Missing tags refuse the whole launch and moved tags are reported with both IDs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureUnitImages } from './unit-images.ts';
/// ```
pub mod mutation_units_images;

/// What:
///  Pure scope option parsers and coverage comparison.
/// Why:
///  Scoped tasks parse shard and regex options and prove their listings hold every mutant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { coverageSummary, takeMutantRegex, takeShard } from './scope-tools.ts';
/// ```
pub mod mutation_units_scope_options;

/// What:
///  Mutant listing and coverage evidence proof with cargo-mutants.
/// Why:
///  Every scope listing is kept as evidence and compared with the unscoped listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkScopeCoverage, listMutants } from './scope-tools.ts';
/// ```
pub mod mutation_units_scope_coverage;

/// What:
///  The one-line shell body that runs and retries one file's campaign.
/// Why:
///  Caller values are quoted at final interpolation and the loop stops after a clean log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildShellBody } from './shell-body.ts';
/// ```
pub mod mutation_units_shell_body;

/// What:
///  Running Podman without a shell and reporting its captured result or failure text.
/// Why:
///  Campaign steps inspect,
///  build and start containers through one exact error contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPodman } from './podman.ts';
/// ```
pub mod mutation_units_podman;

/// What:
///  Running a launcher main function and printing only tooling refusal messages.
/// Why:
///  Operator-fixable failures exit one while unexpected errors propagate unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runLauncherMain } from './launcher-main.ts';
/// ```
pub mod mutation_units_launcher_main;

/// What:
///  The typed failure record of the parallel launcher flow.
/// Why:
///  Option refusals,
///  unit failures and directory errors keep their distinct error class names and messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // CargoMutantsToolingError | TypeError | Error
/// ```
pub mod mutation_launcher_error;

/// What:
///  Creating the launcher's log and temporary directories with Node-compatible errors.
/// Why:
///  The launcher makes both directories recursively before starting any unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true });
/// ```
pub mod mutation_launcher_directory;

/// What:
///  The parallel mutation launcher flow from parsed options through unit starts.
/// Why:
///  The executable reads process state while this one async function orders every effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // bin/mutation-parallel.ts: main()
/// ```
pub mod mutation_launcher_run;

/// What:
///  The failure value shared by the campaign runtime modules.
/// Why:
///  Tooling,
///  program and filesystem failures keep their TypeScript names and codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod campaign_runtime_error;

/// What:
///  Typed adapters for program execution,
///  termination signals,
///  tool location and diagnostics.
/// Why:
///  Production and tests share one runtime shape through injected traits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPodman } from './podman.ts';
/// ```
pub mod campaign_runtime_environment;

/// What:
///  The installed cargo-mutants executable path.
/// Why:
///  Production reads the environment while fixtures pin the exact path rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installedToolPath } from './campaign-container.ts';
/// ```
pub mod campaign_runtime_tool_path;

/// What:
///  The production termination signal adapter with atomic flags.
/// Why:
///  A stopped campaign must stop its container instead of dying silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.once('SIGTERM', handler);
/// ```
pub mod campaign_runtime_process_signals;

/// What:
///  Starting a created campaign container attached and stopping it on signals.
/// Why:
///  The attached start stays active while a stop call runs concurrently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttached } from './campaign-signals.ts';
/// ```
pub mod campaign_runtime_signals;

/// What:
///  Building the campaign image and preparing its container.
/// Why:
///  Image ID,
///  command,
///  manifest and start marker checks share one container preparation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executePass } from './campaign-container.ts';
/// ```
pub mod campaign_runtime_container_image;

/// What:
///  Running one campaign pass container over a prepared attempt.
/// Why:
///  One executor serves one-pass and both two-pass campaign passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executePass } from './campaign-container.ts';
/// ```
pub mod campaign_runtime_container;

/// What:
///  Running one campaign over an immutable tested image.
/// Why:
///  The runner resolves the image,
///  chooses the baseline decision,
///  runs passes and records the exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCampaign } from './campaign-runner.ts';
/// ```
pub mod campaign_runtime_runner;
