/**
 What the tests of the container tests check import from the built package.

 @module
 */

export {
  CONTAINER_TESTS_CHECK_ID,
  decideContainerTestsCheck,
  nameableContainerTestsOf,
  namedContainerTestsDecisionOf,
} from './ci-push-checks-container-tests-check.ts';
export {
  stepsBeforeTask,
  setupNeedsOfTasks,
} from './ci-push-checks-container-tests-needs.ts';
export {
  containerRedReasonOf,
  runContainerTasks,
} from './ci-push-checks-container-tests-run.ts';
export {
  containerSummaryLinesOf,
  type ContainerTaskOutcome,
} from './ci-push-checks-container-tests-summary.ts';
export {
  CONTAINER_TESTS_SHARED_INPUT_PATTERNS,
  keptRedTasksOf,
  selectContainerTests,
} from './ci-push-checks-container-tests-selection.ts';
export {
  containerTestsShardMatrixOf,
  containerTestsShardTasksOf,
} from './ci-push-checks-container-tests-shards.ts';
export {
  containerTestTaskNamesOf,
  isContainerTaskAddress,
  isContainerTestCandidateName,
  testableContainerTasksOf,
  type ContainerTestExemption,
  type ContainerTestTask,
  type TestableContainerTasks,
} from './ci-push-checks-container-tests-targets.ts';
export {
  CONTAINER_TEST_EXEMPTIONS,
  CONTAINER_TEST_NEEDS,
  type ContainerTestNeed,
} from './ci-push-checks-container-tests.data.ts';
export {
  CONTAINER_TEST_EXTRA_TASKS,
  type ContainerTestExtraTask,
} from './ci-push-checks-container-tests-extra-tasks.data.ts';
