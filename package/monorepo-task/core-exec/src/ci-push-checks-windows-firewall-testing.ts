/**
 Built testing seam for the Windows firewall tests check.

 This sub-entry exists only so package tests exercise bundled code, beside `ci-push-checks-testing.ts`, which is at the
 file's line limit. Every re-exported declaration is internal and carries no compatibility promise: the workflow runs the
 programs from source, and nothing imports this seam but the tests beside it.

 @module
 */

export type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
export type { PackageDecision, } from './ci-push-checks-per-package-decision.ts';
export type {
  ChangedPaths,
  RecordState,
} from './ci-push-checks-types.ts';
export {
  fetchLockedPackage,
  type CargoProgramAnswer,
  type CargoProgramRunner,
} from './cargo-fetch-locked-package.ts';
export {
  jobBlockOf,
  PUSH_CHECKS_WORKFLOW_PATH,
} from './ci-push-checks-what-a-workflow-change-reaches.ts';
export {
  jobChangeOf,
  jobToolsOf,
  WINDOWS_FIREWALL_JOB_ID,
  WINDOWS_FIREWALL_JOB_INPUT_PATTERNS,
} from './ci-push-checks-windows-firewall-job-inputs.ts';
export {
  cargoClosureOf,
  decideWindowsFirewallCheck,
  isCrateTestInputPath,
  selectWindowsFirewallCrates,
  WINDOWS_FIREWALL_CHECK_ID,
  WINDOWS_FIREWALL_FOLDER,
  windowsFirewallCratesOf,
} from './ci-push-checks-windows-firewall-selection.ts';
export {
  crateOutcomeOf,
  MEASURED_TIMES_NEXTEST_CONFIG,
  NEXTEST_ARGUMENTS,
  nextestSummaryOf,
  notPassedTestsOf,
  outcomeSummaryLinesOf,
  testWindowsFirewallCrates,
  type CrateOutcome,
  type NextestSummary,
} from './ci-push-checks-windows-firewall-tests.ts';
