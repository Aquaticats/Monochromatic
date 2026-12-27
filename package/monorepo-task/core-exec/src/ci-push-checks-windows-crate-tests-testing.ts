/**
 Built testing seam for the Windows crate-test checks.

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
  windowsCrateTestGroupOf,
  WINDOWS_CRATE_TEST_CRATES,
  WINDOWS_CRATE_TEST_GROUPS,
  WINDOWS_CRATE_TESTS_CHECK_ID,
  WINDOWS_FIREWALL_CHECK_ID,
  WINDOWS_FIREWALL_CRATES,
  WINDOWS_FIREWALL_FOLDER,
  type WindowsCrateTestGroup,
} from './ci-push-checks-windows-crate-tests-groups.data.ts';
export {
  jobChangeOf,
  jobToolsOf,
  WINDOWS_CRATE_TESTS_JOB_INPUT_PATTERNS,
} from './ci-push-checks-windows-crate-tests-job-inputs.ts';
export { CRATE_TEST_EXTRA_READS, } from './ci-push-checks-rust-tests-extra-reads.data.ts';
export {
  cargoClosureOf,
  decideWindowsCrateTestsCheck,
  isCrateTestInputPath,
  selectWindowsCrateTests,
} from './ci-push-checks-windows-crate-tests-selection.ts';
export {
  crateOutcomeOf,
  MEASURED_TIMES_NEXTEST_CONFIG,
  NEXTEST_ARGUMENTS,
  nextestSummaryOf,
  notPassedTestsOf,
  outcomeSummaryLinesOf,
  testWindowsCrates,
  type CrateOutcome,
  type NextestSummary,
} from './ci-push-checks-windows-crate-tests.ts';
