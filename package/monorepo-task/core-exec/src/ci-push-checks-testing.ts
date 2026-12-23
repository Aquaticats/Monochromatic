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
export {
  CLOSURE_RUST_CHECK_ID,
  CLOSURE_RUST_MARKER,
  CLOSURE_RECORD_STATE_PREFIX,
  decodeClosureRecordState,
  encodeClosureRecordState,
  isClosurePackageFolder,
  mergeClosureRecordStates,
  type ClosureRecordStateRead,
} from './ci-push-checks-closure-record-state.ts';
export {
  allClosurePackages,
  CLOSURE_SHARED_READ_PATTERNS,
  decideClosureRustCheck,
  isClosureSharedReadPath,
  selectClosurePackages,
  type ClosureSelection,
} from './ci-push-checks-closure-package-selection.ts';
export {
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
  CLOSURE_MEASURED_SETUP_MILLISECONDS,
  CLOSURE_SHARD_TARGET_MILLISECONDS,
  closureShardCountOf,
  closureShardMatrixOf,
} from './ci-push-checks-closure-shards.ts';
export {
  CLOSURE_CONFIG_PATH,
  CLOSURE_RULE_CODE,
  closureChangedPackages,
  closureRunProblemOf,
  type ClosureCheckPrinter,
  type ClosureProgramAnswer,
  type ClosureProgramRunner,
} from './ci-push-checks-closure-packages.ts';
export {
  PACKAGE_SYSTEM_LIBRARIES,
  systemLibrariesFor,
} from './ci-push-checks-closure-system-libraries.ts';
export {
  buildDependencyFolders,
  buildTaskNameOf,
  hasBuildTask,
  runBuildTask,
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
  outputLinesOf,
  planOf,
  runKindOf,
  type PlanInput,
} from './ci-push-checks-plan.ts';
export { answerOf, } from './ci-push-checks-api-answer.ts';
export {
  readRecordsOf,
  recordedOf,
  recordEntriesInJobsOf,
  recordsInJobsOf,
  RUNS_READ_LIMIT,
  runsOf,
  stepsOf,
  type RecordMark,
  type RecordTable,
} from './ci-push-checks-records.ts';
export {
  decideOxlintCheck,
  dependentFoldersOf,
  selectOxlintPackages,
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
  OXLINT_SHARED_READ_PATTERNS,
  type OxlintRecordStateRead,
} from './ci-push-checks-oxlint-record-state.ts';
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
  LINT_EXEMPTIONS,
  LintOutputError,
} from './ci-push-checks-lint-exemptions.ts';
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
  runTasks as runCheckTasks,
  taskLinesOf,
  wordsOf,
} from './ci-push-checks-task-list-logic.ts';
export {
  checkNamed,
  DRIFT_CHECKS,
  runDriftCheck,
  type DriftCheck,
  type DriftCommand,
} from './ci-push-checks-drift-check-logic.ts';
export {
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
  momentOf,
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
export {
  checkCommittedPluginBundles,
  type PluginBundleCheckOptions,
  type PluginBundleCheckOptionsWithRange,
  type PluginBundleProgramAnswer,
  type PluginBundleProgramRequest,
  type PluginBundleProgramRunner,
} from './ci-push-checks-plugin-bundles.ts';
export {
  committedPluginBundlesOf,
  pluginBuildCommandOf,
  pluginBuildTaskOf,
  pluginNameOf,
  type CommittedPluginBundle,
} from './ci-push-checks-plugin-bundles-discovery.ts';
export {
  pathsOfNullSeparatedListing,
  statusEntriesOf,
  type GitStatusEntry,
} from './ci-push-checks-plugin-bundles-git.ts';
export {
  BUILD_ROOT_INPUTS,
  buildsAffectedByChangedPaths,
  trackedManifestsOf,
} from './ci-push-checks-plugin-bundles-range.ts';
export {
  ALLOWED_PULL_REQUEST_WRITE_WORKFLOW,
  checkWorkflowPermissions,
  isWorkflowPermissionsPath,
  readWorkflowTextOf,
  type WorkflowTextReader,
  type PermissionsSpec,
  type WorkflowFileLister,
  type WorkflowFileReader,
  type WorkflowPermissionViolation,
  WORKFLOW_PERMISSIONS_DECISION,
  workflowPermissionViolationLineOf,
  workflowPermissionLinesOf,
  workflowPermissionViolationLinesOf,
  workflowPermissionViolationsOf,
} from './ci-push-checks-workflow-permissions.ts';
export {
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
