/**
 Built testing seam for the nightly fuzz check.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs `ci-push-checks-fuzz-changed.ts` from source, and nothing imports this seam
 but the tests beside it.

 @module
 */

export {
  decideFuzzCheck,
  FUZZ_CHECK_ID,
  nameableFuzzTasksOf,
  namedFuzzTasksDecisionOf,
} from './ci-push-checks-fuzz-check.ts';
export {
  FUZZ_TASK_EXEMPTIONS,
  FUZZ_TASK_NEEDS,
  TOOLS_EVERY_FUZZ_TASK_RUNS_WITH,
} from './ci-push-checks-fuzz.data.ts';
export {
  FUZZ_TASKS_SETUP_MILLISECONDS,
  FUZZ_TASKS_SHARD_TARGET_MILLISECONDS,
  fuzzTasksShardMatrixOf,
  fuzzTasksShardTasksOf,
} from './ci-push-checks-fuzz-shards.ts';
export {
  keptRedFuzzTasksOf,
  selectFuzzTasks,
  FUZZ_TASKS_SHARED_INPUT_PATTERNS,
} from './ci-push-checks-fuzz-selection.ts';
export {
  FUZZ_TASK_MILLISECONDS,
  DEFAULT_FUZZ_TASK_MILLISECONDS,
} from './ci-push-checks-fuzz-task-times.data.ts';
export {
  folderOfFuzzTask,
  fuzzTaskNamesOf,
  isFuzzTaskAddress,
  isFuzzTaskCandidateName,
  testableFuzzTasksOf,
  type FuzzTask,
  type FuzzTaskExemption,
  type TestableFuzzTasks,
} from './ci-push-checks-fuzz-targets.ts';
export {
  fuzzFailingLinesOf,
  fuzzSummaryLinesOf,
  runFuzzTasks,
} from './ci-push-checks-fuzz-run.ts';
