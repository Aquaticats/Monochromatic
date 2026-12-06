/**
 Built testing seam for the push-checks plan.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs `ci-push-checks.ts` from source, and nothing imports this seam but the tests
 beside it.

 @module
 */

export {
  CHECK_CATALOGUE,
  recordStepNameOf,
  SHARED_INPUT_PATTERNS,
} from './ci-push-checks-catalogue.ts';
export { SelectionError, } from './ci-push-checks-error.ts';
export {
  coverageOf,
  patternsOfCheck,
  REASON_PATH_LIMIT,
} from './ci-push-checks-coverage.ts';
export {
  decideCheck,
  recordInstructionOf,
  type CheckEvidence,
  type RunKind,
} from './ci-push-checks-decision.ts';
export {
  cargoDependenciesOf,
  cargoFolderOf,
  coveredFoldersOf,
  manifestGraphOf,
  nameOfPackageManifest,
  type DependencyGraph,
  type ManifestFile,
} from './ci-push-checks-manifests.ts';
export {
  anyPathMatches,
  folderOfPath,
  folderOfPattern,
  isFolderPath,
  PATH_SEPARATOR,
  pathMatches,
} from './ci-push-checks-paths.ts';
export {
  outputLinesOf,
  planOf,
  runKindOf,
  type PlanInput,
} from './ci-push-checks-plan.ts';
export {
  answerOf,
  readRecordsOf,
  recordedOf,
  recordsInJobsOf,
  RUNS_READ_LIMIT,
  runsOf,
  stepsOf,
  type RecordTable,
} from './ci-push-checks-records.ts';
export { manifestsOf, } from './ci-push-checks-manifest-reads.ts';
export {
  changedPathsReader,
  decideRun,
  eventOf,
  momentOf,
  recordStepLines,
  runProgram,
  runsLimitOf,
  workflowFileOf,
} from './ci-push-checks-run.ts';
export {
  type Absence,
  type ChangedPaths,
  type CheckDecision,
  type CheckPlatform,
  type CheckTier,
  type ProgramRun,
  type ProgramRunner,
  type PushCheck,
  type RecordInstruction,
  type RecordState,
  type WorkflowEventName,
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';
