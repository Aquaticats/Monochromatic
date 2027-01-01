/**
 Built testing seam for the checks that look at packages one by one, and for the package tests check among them.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs the programs from source, and nothing imports this seam but the tests beside
 it.

 @module
 */

export {
  packagePushResultsOf,
  pushRunFor,
  type PushRun,
} from './ci-push-checks-passed-packages-read.ts';
export { type PackagePushResult, } from './ci-push-checks-passed-packages-verdicts.ts';
export {
  summaryLinesOf,
  testPackages,
  type PackageTestOutcome,
} from './ci-push-checks-package-tests-run.ts';
export { PACKAGE_TESTS_RUNS_ALONE_MILLISECONDS, } from './ci-push-checks-package-tests-run-packages.ts';
export {
  TIME_JUDGING_READ_FAILED,
  TIME_JUDGING_TEST_HELPERS,
} from './ci-push-checks-package-tests-time-judging-packages.ts';
export {
  WINDOW_BOUNDARY_PASSED_MARK,
  windowTestRedReasonOf,
} from './ci-push-checks-package-tests-window.ts';
export {
  buildLayoutOf,
  unitTestBuildFoldersOf,
  type PackageNeeds,
  type PackageNeedsReader,
} from './ci-push-checks-package-tests-builds.ts';
export { boundedLinesWriter, } from './pass-on-output-with-long-lines-cut.ts';
export {
  failingLinesOf,
  PART_LIMIT_MILLISECONDS,
  partRedReasonOf,
  redReasonOf,
  runStreamed,
  TASK_ENDS_ITSELF,
  typeCheckRedReasonOf,
  type PackageTestRun,
  type PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
export {
  filePartCommandOf,
  runPackageTestFiles,
  type PackageTestFilesRunner,
} from './ci-push-checks-package-test-files-run.ts';
export {
  changedRangeFromMainOf,
  packagesInputOf,
} from './ci-push-checks-changed-branch.ts';
export {
  decidePackageTestsCheck,
  graphWithTaskEdges,
  PACKAGE_TESTS_CHECK_ID,
  PACKAGE_TESTS_MARKER,
  selectTestedPackages,
  type CommitTextReader,
} from './ci-push-checks-package-tests-check.ts';
export {
  PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  testToolsOf,
} from './ci-push-checks-package-tests-shared-inputs.ts';
export {
  MEASURED_RANGES,
  type MeasuredRange,
} from './ci-push-checks-package-tests-measured-ranges.data.ts';
export type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
export {
  MACHINES_INPUT_GITHUB,
  MACHINES_INPUT_NAMESPACE,
  MOST_NAMESPACE_LEGS_OXLINT,
  MOST_NAMESPACE_LEGS_PACKAGE_TESTS,
  machinesInputOf,
  namespaceCanMeetNeedsOf,
  namespaceUnmetNeedsOf,
  takesNamespaceMachineForTheTypeScriptJobs,
  type UnmetNamespaceNeed,
} from './ci-push-checks-where-the-typescript-jobs-run.ts';
export {
  packageTestLegGroupOf,
  type PackageTestLegGroup,
} from './ci-push-checks-package-tests-machines.ts';
export {
  PACKAGE_TESTS_SETUP_MILLISECONDS,
  PACKAGE_TESTS_SHARD_TARGET_MILLISECONDS,
  PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE,
  PACKAGE_TESTS_SHORT_SHARD_TARGET_MILLISECONDS,
  packageTestsShardCountOf,
  packageTestsShardFoldersOf,
  packageTestsShardMatrixOf,
  packageTestsShardWorksOf,
} from './ci-push-checks-package-tests-shards.ts';
export {
  PACKAGE_PART_TARGET_MILLISECONDS,
  partitionOfPackageTestFiles,
  partitionProblemsOf,
  type PackageTestPart,
  type PackageTestPartition,
} from './ci-push-checks-package-test-parts.ts';
export {
  averageFileMillisecondsOf,
  fileMillisecondsOf,
  longestFirstFilesOf,
  packageMeasuredMillisecondsOf,
  testedPackageMillisecondsOf,
  TYPE_CHECK_MILLISECONDS,
  unknownFileMillisecondsOf,
} from './ci-push-checks-package-test-file-times.ts';
export {
  packageTestPartitionOf,
  packageTestWorkPartOf,
  packageTestWorksOf,
  packageTestWorksOfSelection,
  unitTestFilesOfPackage,
  workKeyOf,
  type PackageTestWork,
} from './ci-push-checks-package-test-parts-of-packages.ts';
export {
  PACKAGE_TESTS_RUNNER_PROCESSORS,
  unitTestFilesAtATime,
} from './root-unit-test-discovery-workers.ts';
export {
  TESTED_PACKAGE_FILE_MILLISECONDS,
} from './ci-push-checks-tested-package-file-times.data.ts';
export {
  longestFirstShardItemsOf,
  longestFirstShardFoldersOf,
  shardCountOfWork,
  shardMatrixOf,
} from './ci-push-checks-per-package-shards.ts';
export {
  tsconfigReadsOf,
  typeCheckTargetOf,
} from './ci-push-checks-package-type-checks.ts';
export {
  leftOutAddressesOf,
  packageTasksOf,
  PACKAGE_UNIT_TEST_TASK,
  packageTestTargetOf,
  packageUnitTestTaskOf,
  testedPackagesOf,
  type PackageTasks,
  type PackageTestExemption,
  type PackageTestTarget,
} from './ci-push-checks-package-tests-targets.ts';
export {
  allRunnerNeedWays,
  environmentNeededBy,
  legNeedsOf,
  runnerNeedWayOf,
  stepsNeededBy,
  toolsNeededBy,
  type LegNeeds,
  type NeededStep,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
export {
  changedJobFilesOf,
  CORE_EXEC_PACKAGE_FOLDER,
  SAMPLE_PACKAGE_LIMIT_MILLISECONDS,
  sampleTestRunWaysOf,
  UNMEASURED_SAMPLE_COST,
  selectionWithSampleOf,
  type SampleProfile,
  type TestRunSample,
} from './ci-push-checks-package-tests-sample.ts';
export {
  addressOf,
  closureInputsOf,
  targetsIn,
  targetsReachedFrom,
  type BuildTarget,
  type ReachedTarget,
  type TargetAddress,
} from './ci-push-checks-build-targets.ts';
export { scriptGroupsOf, } from './package-test-kinds-given.ts';
export { givenByBlock, } from './package-test-kinds-tasks.ts';
export { pantsTargetAddressOf, } from './pants-task-invocation.ts';
export {
  ownBuildsOf,
  type OwnBuildTarget,
} from './ci-push-checks-package-tests-builds.ts';
export {
  PACKAGE_TEST_OWN_BUILDS,
  PACKAGE_TEST_RUNNER_NEEDS,
} from './ci-push-checks-tested-package-runner-needs.data.ts';
export type { PackageOwnBuild, } from './ci-push-checks-package-tests-runner-needs.ts';
export {
  actionFilesUsedBy,
  importClosureOf,
  jobFilesOf,
  jobProgramFilesOf,
  jobTextOf,
  programsStartedBy,
} from './ci-push-checks-package-tests-job-files.ts';
export { packageInputsOf, } from './ci-push-checks-chooser-package-inputs.ts';
export {
  jobFilesOfRange,
  sharedPatternsWithJobFiles,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
export {
  countsOnlyFilesItsJobUses,
  fixedCheckJobFilesReadersOf,
  programsNamedIn,
} from './ci-push-checks-job-files-of-the-fixed-checks.ts';
export {
  judgingStepsOf,
  judgingStepTextsOf,
  stepCountsForPackages,
  stepJudgementOf,
  stepsOfJob,
  type JobStep,
} from './ci-push-checks-job-steps.ts';
export {
  changedFoldersOfListTexts,
  PACKAGE_LIST_DATA_PATHS,
  packageListChangesAmongShared,
  type PackageListChanges,
} from './ci-push-checks-package-list-changes.ts';
export {
  fixedCheckCoverageOf,
} from './ci-push-checks-fixed-check-coverage.ts';
export {
  catalogueChangeOfRange,
  CHECK_CATALOGUE_DATA_PATH,
  packageTasksWrittenIn,
  retaskedFoldersOf,
} from './ci-push-checks-what-a-catalogue-change-reaches.ts';
export {
  buildDeclarationsOf,
  folderAddressesIn,
} from './ci-push-checks-build-file-declarations.ts';
export {
  packageTestStartsOf,
  rootImpactReadersOf,
} from './ci-push-checks-root-build-reading-of-each-check.ts';
export {
  rootBuildImpactOf,
  rootBuildOfRange,
  type RootBuildImpact,
  type RootBuildJob,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';
export {
  jobOfCheck,
  pathsForWorkflowJobOf,
  PUSH_CHECKS_WORKFLOW_PATH,
  workflowJobChangeOfRange,
  workflowJobChangedOf,
  workflowRelevantPartOf,
} from './ci-push-checks-what-a-workflow-change-reaches.ts';
export { packageTestsOutputLinesOf, } from './ci-push-checks-package-tests-step-outputs.ts';
export { PACKAGE_TEST_EXEMPTIONS, } from './ci-push-checks-tested-package-exemptions.data.ts';
export {
  DEFAULT_TESTED_PACKAGE_MILLISECONDS,
  TESTED_PACKAGE_MILLISECONDS,
} from './ci-push-checks-tested-package-times.data.ts';
export { OTHER_CHECKS_TASKS, } from './ci-push-checks-chooser-package-inputs.ts';
export {
  lockImpactOf,
  type LockImpact,
} from './ci-push-checks-per-package-lock-impact.ts';
export { lockFileOf, } from './ci-push-checks-per-package-lock-layout.ts';
export {
  decidePackageCheck,
  type PackageDecision,
  type PerPackageCheck,
} from './ci-push-checks-per-package-decision.ts';
export {
  isAmongSharedPaths,
  withDependentsOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
export {
  decodePackageRecordState,
  encodePackageRecordState,
  mergePackageRecordStates,
} from './ci-push-checks-per-package-record-state.ts';
export { fileTextsOf, } from './ci-push-checks-git-file-texts.ts';
export type { DependencyGraph, } from './ci-push-checks-manifests.ts';
export {
  importersClosureOf,
  importGraphOf,
  importGraphOfCommit,
  type ImportGraph,
} from './ci-push-checks-package-tests-import-graph.ts';
export {
  manifestsDifferOnlyInVersion,
  versionOnlyPackageManifestPathsOfRange,
} from './ci-push-checks-package-manifests-version-only.ts';
export type { ChangedPaths, } from './ci-push-checks-types.ts';
export {
  declaredReadersOf,
  manifestFallbackFoldersOf,
  manifestFallbackOf,
  narrowedFoldersOf,
  programStartsOf,
} from './ci-push-checks-package-tests-import-selection.ts';
export { workspacePackagesOf, } from './ci-push-checks-package-tests-import-paths.ts';
export { exportTargetsForSubpath, } from './ci-push-checks-package-tests-export-map.ts';
export {
  builtEntrySourcesOfPackage,
  ROLLDOWN_NODE_CONFIG_NAME,
} from './ci-push-checks-package-tests-built-entries.ts';
export {
  basenameIndexOf,
  builtEntriesByFolderOf,
  mentionedFilesOf,
} from './ci-push-checks-package-tests-mentioned-files.ts';
export {
  decodeTestFileSelections,
  encodeTestFileSelections,
  testFileReachOf,
  testFilesReachingChanged,
  unitTestFilesAmongPaths,
  type PackageTestFileSelection,
  type PackageTestFileSelections,
  type SelectedUnitTestFile,
} from './ci-push-checks-package-tests-file-selection.ts';
export { outcomeOf, } from './ci-push-checks-package-tests-one-package.ts';
