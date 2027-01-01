/**
 Built testing seam for the check chooser.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs `choose-which-checks-a-push-needs.ts` from source, and nothing imports this
 seam but the tests beside it.

 @module
 */

export {
  CHECK_CATALOGUE,
  recordStepNameOf,
  SHARED_INPUT_PATTERNS,
} from './ci-push-checks-catalogue.ts';
export {
  CARGO_SHADOW_SUITE_JOB,
  HEAVY_LINUX_JOB,
  HEAVY_LINUX_JOBS,
} from './ci-push-checks-catalogue.data.ts';
export {
  appendCargoSettings,
  cargoHomeOf,
  parallelFrontendBuildLinesOf,
} from './ci-push-checks-cargo-runner-settings.ts';
export {
  HEAVY_LINUX_CHECK_MILLISECONDS,
  HEAVY_LINUX_JOB_TARGET_MILLISECONDS,
  HEAVY_LINUX_SETUP_MILLISECONDS,
} from './ci-push-checks-heavy-linux-times.data.ts';
export { CLOSURE_SHARD_TARGET_MILLISECONDS, } from './ci-push-checks-closure-shards.ts';
export { RUST_LINT_SHARD_TARGET_MILLISECONDS, } from './ci-push-checks-rust-lint-shards.ts';
export { SelectionError, } from './ci-push-checks-error.ts';
export { carryTokenOf, } from './ci-push-checks-carry.ts';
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
export * from './ci-push-checks-oxlint-root-files.ts';
export {
  changedTypeScriptFiles,
  isCleanOxlintRun,
  OxlintSelectionError,
  oxlintChangedPackages,
  packagesOfTypeScriptFiles,
  parseOxlintFindings,
  pathsOfListing,
  TYPESCRIPT_PATHSPECS,
  type OxlintFindings,
} from './ci-push-checks-oxlint-packages.ts';
export { buildInOneCall, } from './ci-push-checks-oxlint-builds.ts';
export {
  buildDependencyFolders,
  buildTaskNameOf,
  hasBuildTask,
  runBuildTask,
  runOxlintTask,
  type OxlintProgramAnswer,
  type OxlintProgramRunner,
  type OxlintTaskLookup,
  type OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
export {
  dependencyBuildFolders,
  importSpecifiersOf,
  oxlintBuildNeeds,
  packageNeedsOwnBuild,
  type OxlintBuildNeeds,
} from './ci-push-checks-oxlint-build-needs.ts';
export {
  KNOWN_RED_OXLINT_PACKAGES,
  knownRedOxlintPackageOf,
  KNOWN_RED_OXLINT_PACKAGES_LOCATION,
  type KnownRedOxlintPackage,
} from './known-red-oxlint-packages.ts';
export {
  planOf,
  type PlanInput,
} from './ci-push-checks-chooser.ts';
export { runKindOf, } from './ci-push-checks-run-kind.ts';
export { outputLinesOf, } from './ci-push-checks-chooser-lines.ts';
export * from './ci-push-checks-nightly-machines.ts';
export { answerOf, } from './ci-push-checks-api-answer.ts';
export { RUN_LIST_PAGE_SIZE, } from './ci-push-checks-records-runs.ts';
export { RECORDING_CONCLUSIONS, } from './ci-push-checks-records-run-list.ts';
export {
  readRecordsOf,
  READ_ATTEMPTS,
  recordedOf,
  recordEntriesInJobsOf,
  recordsInJobsOf,
  RUNS_READ_LIMIT,
  runsOf,
  stepsOf,
  type RecordMark,
  type RecordTable,
} from './ci-push-checks-records.ts';
export { decideOxlintCheck, } from './ci-push-checks-oxlint-check-decision.ts';
export {
  dependentFoldersOf,
  selectOxlintPackages,
  type LintableFolders,
  type OxlintSelection,
} from './ci-push-checks-oxlint-package-selection.ts';
export {
  decodeOxlintRecordState,
  encodeOxlintRecordState,
  isOxlintSharedReadPath,
  isPackageFolder,
  OXLINT_ALL_PACKAGES,
  OXLINT_PACKAGES_CHECK_ID,
  OXLINT_PACKAGES_MARKER,
  OXLINT_RECORD_STATE_PREFIX,
  OXLINT_SHARED_INPUT_PATTERNS,
  OXLINT_SHARED_READ_PATTERNS,
  type OxlintRecordStateRead,
} from './ci-push-checks-oxlint-record-state.ts';
export {
  OXLINT_TOOL_LOCK_ROWS,
  oxlintLockImpactOfRange,
  oxlintToolLockChanged,
} from './ci-push-checks-oxlint-shared-inputs.ts';
export {
  manifestsDifferOnlyInVersion,
  versionOnlyPackageManifestPathsOfRange,
} from './ci-push-checks-package-manifests-version-only.ts';
export { OXLINT_MEASURED_RANGES, } from './ci-push-checks-oxlint-measured-ranges.data.ts';
export {
  mergeOxlintRecordStates,
  OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS,
  OXLINT_MEASURED_PACKAGE_MILLISECONDS,
  OXLINT_MEASURED_SETUP_MILLISECONDS,
  OXLINT_SHARD_TARGET_MILLISECONDS,
  oxlintShardMatrixOf,
  OxlintShardError,
  parseOxlintShard,
  shardCountOf,
  shardFoldersOf,
  shardOfText,
  shardTokenOf,
  type OxlintShard,
} from './ci-push-checks-oxlint-shards.ts';
export {
  RECORDED_BASELINE_VARIABLE,
  recordedBaselineCandidateSource,
  WORKFLOW_FILE_PATH,
} from './forbidden-strings-scan-baseline.ts';
export { manifestsOf, } from './ci-push-checks-manifest-reads.ts';
export {
  FAST_SUBSET_MARKER,
  fastSubsetTasksOf,
  loopTasksOfJob,
  outcomeLinesOf,
  runTasksInOrder,
  selectedTasksOf,
  type SubsetTask,
  type TaskOutcome,
  type TaskRunner,
} from './ci-push-checks-heavy-linux-logic.ts';
export {
  CLOSURE_DRIVER_GAP_STATUS,
  findingsOf,
  judgementOf,
  LintOutputError,
} from './ci-push-checks-lint-judgement.ts';
export {
  ARGUMENT_LIST_REFUSED,
  listedPathsOf,
  lintChangedFiles,
  LintSelectionError,
  refusedArgumentListLineOf,
  STATIC_PATHSPECS,
  staticCoverageOf,
  staticFilesOf,
  WHOLE_TREE_LINE,
  wholeTreeLinesOf,
  type GitAnswer,
  type GitRunner,
  type LintAnswer,
  type LintRunner,
  type StaticCoverage,
} from './ci-push-checks-lint-files.ts';
export {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
  pantsExportCodegenArgsOfTasks,
  pantsForwardedEnvironmentOf,
  pantsTargetAddressOf,
  pantsTargetKindOf,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';
export {
  forwardedUsageEnvironment,
  type ForwardedUsageSpec,
} from './run-task-with-forwarded-arguments.ts';
export {
  commandLineOfTask,
  runTasks as runCheckTasks,
  taskLinesOf,
  wordsOf,
} from './ci-push-checks-task-list-logic.ts';
export {
  annotationLineOf,
  failedChecksOf,
  stepResultsOf,
  type FailedCheck,
  type StepResult,
} from './ci-push-checks-job-gate-logic.ts';
export {
  repeatCommandsOf,
  WRITTEN_REPEAT_COMMANDS,
} from './ci-push-checks-repeat-commands.ts';
export {
  checkNamed,
  DRIFT_CHECKS,
  runDriftCheck,
  type DriftCheck,
  type DriftCommand,
} from './ci-push-checks-drift-check-logic.ts';
export { MOST_NAMESPACE_LEGS, } from './ci-push-checks-where-the-rust-jobs-run.ts';
export {
  CHECK_CHOOSER_JOB,
  QUICK_JOB,
  reportOf,
  verdictOf,
  type CheckReport,
  type CheckVerdict,
  type JobAnswer,
  type RunReport,
  type StatusInput,
} from './ci-push-checks-status-logic.ts';
export {
  allJobs,
  inputOf,
  jobVariableOf,
  linterKotlinOutcomeIn,
  recordOf,
} from './ci-push-checks-status-input.ts';
export {
  archiveOf,
  archiveUrlOf,
  installScanner,
  versionOfCargoToml,
  type Download,
  type Downloader,
  type ProgramAnswer,
  type ProgramRequest,
  type ReleaseArchive,
} from './forbidden-strings-cli-install-logic.ts';
export {
  changedPathsReader,
  decideRun,
  eventOf,
  recordStepLines,
  runProgram,
  runsLimitOf,
  workflowFileOf,
} from './ci-push-checks-run.ts';
export {
  ancestryOf,
  deepenHistoryTo,
  HISTORY_MARGIN_MILLISECONDS,
  type HistoryDeepening,
} from './ci-push-checks-history.ts';
export * from './ci-push-checks-workflow-rules-testing.ts';
export * from './ci-push-checks-container-tests-testing.ts';
export * from './ci-push-checks-fuzz-testing.ts';
export * from './ci-push-checks-guard-inspections-testing.ts';
export * from './ci-push-checks-plugin-bundles-testing.ts';
export {
  LINT_CHANGED_FILES_ONLY,
  type Absence,
  type Ancestry,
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
