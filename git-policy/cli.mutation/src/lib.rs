//! Git wrapper mutation controls.
//!
//! Checks the shape and ownership of the mutation inputs.
//! Campaigns remain on hold under issue 6359.
//! See the accepted comparison and removal protocol in `doc/planning/git-policy-cli-typescript-to-rust.md`.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `planted_evidence_outcome.rs`:
//!   Verdicts of one planted guard removal read from nextest output.
//! - `planted_evidence_error.rs`:
//!   Refusal names,
//!   messages and Node codes for planted evidence operations.
//! - `planted_evidence_record.rs`:
//!   Control definitions,
//!   the controls digest and key and the passed record shape.
//! - `planted_evidence_record_write.rs`:
//!   Atomic record writing and the bounded GNU coreutils sync step.
//! - `planted_evidence_manifest_obligations.rs`:
//!   Obligation field reading and canonical identity.
//! - `planted_evidence_manifest.rs`:
//!   Manifest presentation and start evidence states.
//! - `planted_evidence_unit_state.rs`:
//!   Whether a unit state is the exact running invocation a campaign deferred to.
//! - `planted_evidence_key_parts.rs`:
//!   Campaign directory key parts from controls,
//!   runner identity and normalized limits.
//! - `planted_evidence_proof.rs`:
//!   Finding a record that proves the planted controls passed on an image.
//! - `planted_evidence_obligation.rs`:
//!   The validation record and campaign finalization refusal.
//! - `planted_evidence_obligation_validation.rs`:
//!   Validating deferred obligations against records and unit inspection.
//! - `planted_evidence_ensure.rs`:
//!   Deciding whether a campaign skips,
//!   defers or runs and records its planted controls.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Verdict of one planted guard removal read from nextest output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judgePlantedRun } from './native-planted-controls-outcome.ts';
/// ```
pub mod planted_evidence_outcome;

/// Refusal names,
/// messages and Node codes for planted evidence operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
pub mod planted_evidence_error;

/// Planted controls,
/// their digest and key,
/// and the passed record shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as record from './native-planted-controls-record.ts';
/// ```
pub mod planted_evidence_record;

/// Atomic record writing and the bounded GNU coreutils sync step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileAtomically, writePlantedControlsRecord } from './native-planted-controls-record.ts';
/// ```
pub mod planted_evidence_record_write;

/// Obligation field reading and canonical identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { obligationOf, obligationIdentity } from './native-planted-controls-manifest.ts';
/// ```
pub mod planted_evidence_manifest_obligations;

/// Manifest presentation and start evidence states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { manifested, startEvidenceOf, exists } from './native-planted-controls-manifest.ts';
/// ```
pub mod planted_evidence_manifest;

/// Whether a unit state is the exact running invocation a campaign deferred to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isInvocationRunning } from './native-planted-controls-unit.ts';
/// ```
pub mod planted_evidence_unit_state;

/// Campaign directory key parts from controls,
/// runner identity and normalized limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { campaignKeyParts } from './native-planted-controls-key-parts.ts';
/// ```
pub mod planted_evidence_key_parts;

/// Finding a record that proves the planted controls passed on an image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passingPlantedControls } from './native-planted-controls-proof.ts';
/// ```
pub mod planted_evidence_proof;

/// The validation record and campaign finalization refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeValidation, assertNotUnmet } from './native-planted-controls-obligation.ts';
/// ```
pub mod planted_evidence_obligation;

/// Validating deferred obligations against records and unit inspection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validatePlanted, earlierPassOwes } from './native-planted-controls-obligation.ts';
/// ```
pub mod planted_evidence_obligation_validation;

/// Deciding whether a campaign skips,
/// defers or runs and records its planted controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensurePlantedControls } from './native-planted-controls-ensure.ts';
/// ```
pub mod planted_evidence_ensure;

/// Bytewise identity of the host-side code that runs and judges planted controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plantedHarnessDigest } from './native-planted-controls-harness.ts';
/// ```
pub mod planted_proof_identity;

/// What:
///  The native wrapper's mutation option defaults over the shared parsers.
/// Why:
///  The Git wrapper owns its source prefix,
///  Rust suffix,
///  timeout bounds and baseline-skip variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseTimeout, parseScopes, baselineSkipArguments } from './native-mutation-options.ts';
/// ```
pub mod git_mutation_options;

/// What:
///  Pass-one test selection for a two-pass native mutation campaign.
/// Why:
///  It finds the modules and test targets that reach the mutated files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { passOneFor, slowTestTargets } from './native-pass-one.ts';
/// ```
pub mod git_mutation_pass_one;

/// What:
///  The gate image values the Git mutation runners name.
/// Why:
///  The environment reader belongs to another port group,
///  so callers hand the repository and tag in as one typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { launcherImageArguments, nativeTestImageRepository } from './native-gate-image-tag.ts';
/// ```
pub mod git_mutation_gate_image_arguments;

/// What:
///  The gate image repository and tag reader over an injected environment map.
/// Why:
///  The launcher and campaign name one tested image from the gate tag variable,
///  and existing callers keep the gate image record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateImageTagOf, launcherImageArguments, gateImageTagVariable } from './native-gate-image-tag.ts';
/// ```
pub mod git_campaign_inputs_gate_image_tag;

/// What:
///  The campaign command request and the Git wrapper's command tail.
/// Why:
///  The shared command builder is a typed integration point while its Rust port is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // campaignCommand({ outputDirectory: containerReport, timeoutSeconds, buildTimeoutSeconds, additionalExclusions: [], tail });
/// ```
pub mod git_mutation_campaign_command;

/// What:
///  The campaign manifest record the native wrapper builds.
/// Why:
///  The manifest names the images,
///  command,
///  pass-one summary,
///  scopes and limits under the captured keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // manifest({ baseImage, toolSha256, container, command, baselineProof, pass });
/// ```
pub mod git_mutation_campaign_manifest;

/// What:
///  Launch preparation of the native wrapper's parallel mutation launcher.
/// Why:
///  It prepends the gate image options,
///  parses the shared launcher options and orders the launch steps through typed effects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const options = parseLauncherOptions({ argv: [...launcherImageArguments(process.env), ...process.argv.slice(2)], ... });
/// ```
pub mod git_mutation_parallel_launch;

/// What:
///  Typed conversions between launcher,
///  shared unit and planted evidence failures.
/// Why:
///  The executable keeps tooling refusals separate from named unexpected failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // error instanceof CargoMutantsToolingError ? error.message : `${error.name}: ${error.message}`
/// ```
pub mod run_parallel_git_commands_launch_errors;

/// What:
///  The concrete parallel launcher binding the shared mutation adapters.
/// Why:
///  It runs the real planner,
///  image preparation,
///  directory creation,
///  planted-controls decision and concurrent unit launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/git-policy/cli/bin/native-mutation-parallel.ts
/// ```
pub mod run_parallel_git_commands_shared_launcher;

/// What:
///  Launch preparation of the native wrapper's container mutation campaign.
/// Why:
///  It parses the wrapper's options,
///  builds the command request and tail,
///  resolves the evidence root and prepares pass one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const command = campaignCommand({ outputDirectory: containerReport, timeoutSeconds, buildTimeoutSeconds, additionalExclusions: [], tail });
/// ```
pub mod git_mutation_container_campaign;

/// What:
///  Planted guard removals in the entry point,
///  configuration,
///  index locks,
///  hooks-off starts and configured-hook reports.
/// Why:
///  The combined planted guard table places these rows first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { plantedEntryControls } from './native-planted-controls-entry.ts';
/// ```
pub mod planted_guards_entry_controls;

/// What:
///  Planted guard removals in replay,
///  capture,
///  commit preparation,
///  the shadow repository,
///  maintenance and pushes.
/// Why:
///  The combined planted guard table places these rows after the entry rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { plantedCommitControls } from './native-planted-controls-commit.ts';
/// ```
pub mod planted_guards_commit_controls;

/// What:
///  Planted guard removals in worktree copy and the post-commit gate.
/// Why:
///  The combined planted guard table places these rows last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { plantedLandingControls } from './native-planted-controls-landing.ts';
/// ```
pub mod planted_guards_landing_controls;

/// What:
///  The complete planted guard-removal table in captured entry,
///  commit and landing order.
/// Why:
///  Campaign digests and runs index one combined list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const plantedControls = [...plantedEntryControls, ...plantedCommitControls, ...plantedLandingControls];
/// ```
pub mod planted_guards_controls;

/// What:
///  One planted guard result and its ordered JSON object.
/// Why:
///  The results file records every control with optional status and build failure in spread order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type PlantedControlResult = PlantedControl & { status?: number; noticed: boolean; buildFailure?: string };
/// ```
pub mod planted_guards_result;

/// What:
///  The typed external effects of a planted run and the production host over the shared supervisor.
/// Why:
///  Fixture tests replay recorded stand-ins while production runs Podman and filesystem calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runCommand({ command: 'podman', ... }); readFile(...); writeFile(...);
/// ```
pub mod planted_guards_host;

/// What:
///  Fixed Podman argument arrays and indexed context and evidence paths.
/// Why:
///  Every planted run exchanges the same direct commands and file names as the captured runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // createContainer({ args: ['create', ...limits, base, 'cargo', 'nextest', 'run', ...] });
/// ```
pub mod planted_guards_commands;

/// What:
///  The stale-target check of the planted controls over a crate source tree.
/// Why:
///  A control whose file,
///  text or named test no longer stands must be reported instead of skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const stale = controls.flatMap(staleReasons);
/// ```
pub mod planted_guards_stale_check;

/// What:
///  Plant one guard removal in its own container and judge its named test.
/// Why:
///  The runner copies,
///  edits,
///  runs and removes one container while recording evidence and the console line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runPlantedControl({ base, limits, context, evidence, control, index });
/// ```
pub mod planted_guards_run_control;

/// What:
///  Serial planted results and the campaign runner that writes the results file before failing.
/// Why:
///  One container runs at a time and a failing campaign keeps its evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runPlantedControls({ base, limits, context, evidence });
/// ```
pub mod planted_guards_run_controls;

/// What:
///  Systemd unit state and exact invocation check of the planted controls unit.
/// Why:
///  It binds the shared unit verdict reader and planted evidence invocation check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { inspectUnit, isInvocationRunning } from './native-planted-controls-unit.ts';
/// ```
pub mod planted_units_control_unit;

/// What:
///  The planted controls unit coordination variable and its JSON list entries.
/// Why:
///  Campaign units read which running controls unit holds the proof for their image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { plantedUnitFor, plantedUnitsEnvironmentVariable, plantedUnitsText } from './native-planted-controls-units.ts';
/// ```
pub mod planted_units_control_units;

/// What:
///  The planted task and controls unit plan of a parallel launch.
/// Why:
///  It names the planted task and builds the capped unit that runs it over one image ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { imageOptionOf, planControlsUnit } from './native-planted-parallel.ts';
/// ```
pub mod planted_units_parallel_plan;

/// What:
///  The planted controls decision and start of a parallel launch.
/// Why:
///  It uses a proving record or starts one controls unit per distinct unproved image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { startPlantedControls } from './native-planted-parallel.ts';
/// ```
pub mod planted_units_parallel_start;

/// Reconciles deferred planted controls into description lines and an exit verdict.
///
/// What:
///  Lists campaign evidence directories,
///  validates them through the planted-evidence layer,
///  and reports whether all are validated.
/// Why:
///  The reconcile command and tests share one operation over chosen streams and inspector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as reconcile from './native-planted-controls-reconcile.ts';
/// ```
pub mod planted_reports_command_reconcile;

/// What:
///  Production effects and the typed integration point of the Git container mutation campaign.
/// Why:
///  Fixture tests replay the workflow with local inert stand-ins while production uses existing modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runCampaign } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
pub mod run_git_container_campaign_effects;

/// What:
///  Line buffering between sink-writing helpers and campaign effects.
/// Why:
///  Existing evidence helpers take chosen writers while the workflow emits lines through effects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.log(message); console.error(message);
/// ```
pub mod run_git_container_campaign_lines;

/// What:
///  Ordered manifest record of the Git container mutation campaign.
/// Why:
///  The shared runner writes this value with `evidenceJson` and its keys must match the TypeScript manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // manifest({ baseImage, toolSha256, container, command, baselineProof, pass })
/// ```
pub mod run_git_container_campaign_manifest;

/// What:
///  Campaign hooks and deferral validation of the Git container mutation workflow.
/// Why:
///  The shared campaign runner calls the hooks while the wrapper owns its names and manifest fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // baselineProof, beforeBuild, afterReport, manifest of mutate-native-container.ts
/// ```
pub mod run_git_container_campaign_hooks;

/// What:
///  Composing and running the Git container mutation campaign workflow.
/// Why:
///  The executable and isolated workflow tests share one composition and refusal surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runCampaign({ testImage, mutationImage, keyParts, baselineProof, beforeBuild, afterReport, manifest });
/// ```
pub mod run_git_container_campaign_workflow;

/// The typed host seam and production host of the controls-only command.
///
/// What:
///  Defines the top-level refusal,
///  the disposable context trait,
///  the command host trait and its production implementation.
/// Why:
///  Tests inject inert stand-ins while production runs Podman and the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/git-policy/cli/bin/native-planted-controls-only.ts host calls
/// ```
pub mod planted_controls_command_host;

/// The production adapter for the controls-only planted controls command.
///
/// What:
///  Parses options,
///  resolves the tested image,
///  creates evidence and context directories,
///  and delegates the skip or run decision to the planted-evidence layer.
/// Why:
///  The Rust command keeps the captured TypeScript flags,
///  refusals,
///  statuses and artifacts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/git-policy/cli/bin/native-planted-controls-only.ts
/// ```
pub mod planted_controls_command;
