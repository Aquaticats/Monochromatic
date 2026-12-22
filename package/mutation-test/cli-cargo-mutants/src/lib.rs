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
