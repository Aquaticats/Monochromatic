/**
 Built testing seam for the nightly guard inspections check.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs the check's entry from source, and nothing imports this seam but the tests
 beside it.

 @module
 */

export {
  GUARD_INSPECTION_SHARED_RUNNER,
  GUARD_INSPECTION_TASK_ADDRESSES,
  GUARD_INSPECTIONS,
  GUARD_INSPECTIONS_CASES_PER_LEG,
  GUARD_INSPECTIONS_CHECK_ID,
  GUARD_INSPECTIONS_SHARED_INPUT_PATTERNS,
  type GuardInspection,
  type GuardInspectionCase,
} from './ci-push-checks-guard-inspections-cases.ts';
export {
  guardInspectionCaseToken,
  isGuardInspectionCaseToken,
  loadGuardInspectionCases,
  parseGuardInspectionCaseToken,
} from './ci-push-checks-guard-inspections-load.ts';
export {
  decideGuardInspectionsCheck,
  selectGuardInspectionCases,
} from './ci-push-checks-guard-inspections.ts';
export {
  resolveGuardInspectionCases,
} from './ci-push-checks-guard-inspections-manual.ts';
export {
  guardInspectionsShardMatrixOf,
  guardInspectionsShardTasksOf,
} from './ci-push-checks-guard-inspections-shards.ts';
export {
  completedGuardCasesIn,
  guardFailingLinesOf,
  guardInspectionsSummaryLinesOf,
  type GuardCaseOutcome,
} from './ci-push-checks-guard-inspections-summary.ts';
export {
  GUARD_INSPECTION_SETUP_TASKS,
  runGuardInspectionsLeg,
} from './ci-push-checks-guard-inspections-run.ts';
