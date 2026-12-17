/**
 Built testing seam for task utility implementation helpers.
 
 This sub-entry exists only so package tests exercise bundled code. Every
 re-exported declaration is internal and carries no compatibility promise.
 
 @module
 */

export { executeWithCollapsedOutput, } from './depends-exec.ts';
export {
  firstGlobMetaIndex,
} from './depends-resolve-glob.ts';
export {
  augmentOxlintOutput,
  extractRuleName,
  formatGuidanceLine,
  isHelpLine,
  NO_RULE,
  stripAnsi,
} from './oxlint-augment.ts';
export {
  detectNativeAnalysisCrash,
  NO_NATIVE_ANALYSIS_CRASH,
  type NativeAnalysisCrash,
} from './oxlint-analysis-crash.ts';
export { filesWithoutSemanticEvidence, } from './oxlint-semantic-evidence-loss.ts';
export {
  fixUntilStable,
  MAX_AUTOFIX_PASSES,
  normalizeForConvergence,
  type OxlintRunResult,
} from './oxlint-fix-loop.ts';
export { RULE_GUIDANCE, } from './oxlint-guidance.ts';
export {
  ensurePlaywrightImage,
  PLAYWRIGHT_IMAGE_PLATFORM,
  PLAYWRIGHT_LOCAL_IMAGE,
  PLAYWRIGHT_REGISTRY_IMAGE,
  PLAYWRIGHT_TAG_LENGTH,
  PlaywrightImageError,
  type PlaywrightImageSource,
  type Podman,
  type PodmanResult,
  playwrightImageTag,
} from './playwright-image-logic.ts';
export {
  type CycleManifestLookup,
  type CyclePackageManifest,
  filterPnpmOutput,
  isAllowedCycleWarning,
} from './pnpm-output-filter.ts';
export {
  atTypesNameOfPackage,
  importedSpecifiers,
  packageNameOfSpecifier,
  type SourceImport,
} from './import-specifiers-in-source.ts';
export {
  type DependencySpecifiers,
  type PackageFileSet,
  type PackageManifest,
  trackedPackageFileSets,
  trackedRepositoryFiles,
} from './repository-package-files.ts';
export {
  processIdsWithCmdline,
  type ProcessTableReads,
} from './process-ids-by-cmdline.ts';
export { buildTscArgs, } from './tsc-args.ts';
export {
  type CapturedSubprocessFailure,
  UnjudgedAnalysisError,
  isCapturedSubprocessFailure,
  ToolKilledBySignalError,
  ToolNotStartedError,
} from './tool-failure.ts';
export {
  filterTscOutput,
  isContinuationLine,
  isDiagnosticLine,
  isNodeModulesDiagnostic,
} from './tsc-output-filter.ts';
export {
  PLAYWRIGHT_BASE_IMAGE_PREFIX,
  PLAYWRIGHT_IMAGE_TAG_SUFFIX,
  type PlaywrightImagePin,
  playwrightDockerfileWithImagePin,
  playwrightImagePinFromDockerfile,
  playwrightBaseImageTag,
  playwrightVersionFromPnpmLock,
  PNPM_LOCK_PATH,
} from './playwright-dockerfile-image-pin.ts';
export {
  type PlaywrightImagePinWrite,
  writePlaywrightImagePinFromLock,
} from './playwright-dockerfile-image-pin-write.ts';
export {
  type FetchLike,
  type PlaywrightImageLookup,
  PLAYWRIGHT_REGISTRY_URL,
  REGISTRY_REQUEST_TIMEOUT_MS,
  resolvePlaywrightImageDigest,
} from './playwright-image-registry-digest.ts';
export {
  dailyUpdateGroups,
  INSTALL_TIMEOUT_MS,
  miseExec,
  miseTask,
  type PathSelector,
  type PeerHold,
  RESOLVE_TIMEOUT_MS,
  selects,
  type UpdateCommand,
  type UpdateGroup,
  type UpdateStep,
} from './daily-update-plan.ts';
export {
  absoluteOf,
  type CommandOutcome,
  type DailyUpdateEffects,
  type GroupReport,
  relativeOf,
  restoreFiles,
  runDailyUpdate,
  runGroup,
  runStep,
  runSteps,
} from './daily-update-run.ts';
export {
  type CatalogEntry,
  catalogEntryOf,
  catalogValueOf,
  type HeldPackage,
  type HoldPlan,
  lockCatalogVersionOf,
  NO_CATALOG_ENTRY,
  NO_LOCKED_VERSION,
  NOT_REWRITTEN,
  planHold,
  splitLine,
  withCatalogValue,
  wishesOfHeld,
} from './daily-update-catalog-hold.ts';
export {
  holdSentence,
  keptClause,
  listOf,
  needsOf,
  type Side,
  sidesOf,
  waitsFor,
  wanterWords,
} from './daily-update-hold-words.ts';
export {
  firstHeldAtOf,
  type HoldRecord,
  holdRecordOf,
  NO_FIRST_HELD_AT,
  NO_HOLD_RECORD,
  NO_HOLDS,
  type RecordedHold,
  recordText,
  withHolds,
} from './daily-update-hold-record.ts';
export {
  installedPackages,
  NO_PEER_CONFLICT,
  NO_SECTION,
  peerConflictOf,
  sectionOf,
  wantersOf,
  wishes,
} from './daily-update-peer-conflict.ts';
export {
  findOnPath,
  type InstallCommandRunner,
  installFailureReport,
  type InstallReport,
  main,
  renderUnit,
  SERVICE_LIMITS,
  SERVICE_UNIT_NAME,
  TIMER_ENABLE_COMMAND,
  TIMER_UNIT_NAME,
  UNIT_SOURCE_DIRECTORY,
} from './daily-update-timer-install-logic.ts';
export {
  isAlive,
  takeRunLock,
} from './daily-update-lock.ts';
export { runCommandBounded, } from './daily-update-command.ts';
export {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
export {
  keepFirstError,
  MAXIMUM_LINE_CHARACTERS,
  runCheckBounded,
} from './daily-update-check-command.ts';
export {
  CHECK_PASS_DEADLINE_MS,
  LINTER_MOVE_PASS_DEADLINE_MS,
  MOVED_ORIGINAL_TEST_PARALLEL,
  MOVED_ORIGINAL_TEST_PASS_DEADLINE_MS,
  MOVED_ORIGINAL_TEST_TIMEOUT_MS,
  RUST_CHECK_PARALLEL,
  RUST_CHECK_TIMEOUT_MS,
  TYPESCRIPT_CHECK_PARALLEL,
  TYPESCRIPT_CHECK_TIMEOUT_MS,
} from './daily-update-check-bounds.ts';
export {
  compareChecks,
  resultIsRed,
} from './daily-update-check-comparison.ts';
export { runChecks, } from './daily-update-check-run.ts';
export {
  runUpdateWithChecks,
  type UpdateWithChecksResult,
} from './daily-update-check-phase.ts';
export {
  issueMarker,
  MAXIMUM_MOVE_LINES,
  renderIssue,
} from './daily-update-issue-text.ts';
export { publishIssues, } from './daily-update-issue-publish.ts';
export { heldToolMarker, } from './daily-update-held-tool-issue.ts';
export {
  firstWord,
  heldToolOf,
  NO_HELD_TOOL,
  readUpdateReport,
  THE_UPDATE_HELD_TOOLS_EXIT_CODE,
} from './daily-update-update-report.ts';
export {
  causeOf,
  firstErrorOf,
  firstErrorScan,
  type FirstErrorScan,
  NO_ERROR_IN_OUTPUT,
} from './daily-update-first-error.ts';
export {
  cargoLockMoves,
  PNPM_LOCK_FILE,
  pnpmImporterMoves,
  toolchainLockMoves,
} from './daily-update-lock-moves.ts';
export {
  checksFromTasks,
  OXLINT_TASK,
  packageDirectoriesWithTask,
  UNIT_TEST_TASK,
} from './daily-update-package-check-discovery.ts';
export {
  linterMoveChecks,
  linterMoveComparison,
  linterMoveComparisons,
  linterMovesOf,
} from './daily-update-linter-move.ts';
export {
  KNOWN_RED_OXLINT_PACKAGES,
  knownRedOxlintPackageOf,
  KNOWN_RED_OXLINT_PACKAGES_LOCATION,
} from './known-red-oxlint-packages.ts';
export {
  forkOriginalsOf,
  forkTestPackages,
  movedForkTests,
  runMovedForkTests,
} from './daily-update-fork-test-packages.ts';
export {
  hasTaskName,
  taskCommandOf,
} from './daily-update-check-effects.ts';
export type {
  CheckComparison,
  CheckEffects,
  CheckOutcome,
  CheckReport,
  CheckResult,
  FirstError,
  GhRequest,
  GhResult,
  LockMove,
  MoveSource,
  ListedTask,
  PackageCheck,
  PublishOutcome,
  RenderedIssue,
} from './daily-update-package-check-types.ts';
export { LISTED_ISSUE_LINES, } from './daily-update-check-after-update.ts';
export {
  forkTestComparison,
  forkTestComparisons,
} from './daily-update-fork-test-issues.ts';
export { notifierEnvironment, } from './daily-update-effects.ts';
export {
  calendarSpecsOf,
  firstLine,
  isAllDigits,
  lastUpdateFrom,
  microsecondsOfTimespan,
  periodMicrosecondsFrom,
  periodOfCalendarSpec,
  serviceRunFrom,
  timerAnswerFrom,
} from './daily-update-state-answers.ts';
export { mainCheckoutOf, } from './daily-update-state-checkout.ts';
export {
  dailyUpdateNotice,
  humanDuration,
} from './daily-update-state-notice.ts';
export { readDailyUpdateState, } from './daily-update-state-reads.ts';
export {
  type DailyUpdateState,
  type DelayRead,
  HOURS_PER_DAY,
  INSTALL_COMMAND,
  type LastUpdate,
  MICROSECONDS_PER_MINUTE,
  MINUTES_PER_HOUR,
  type ProgramAnswer,
  type ProgramRunner,
  READ_TIMEOUT_MS,
  SERVICE_PROPERTIES,
  SERVICE_UNIT,
  type ServiceLastRun,
  type TimerAnswer,
  type TimerRead,
  type TimerSchedule,
  type TimerState,
  TIMER_PROPERTIES,
  TIMER_UNIT,
  TOOLCHAIN_LOCK_FILE,
  TOOLCHAIN_UPDATE_SUBJECT,
} from './daily-update-state.ts';
