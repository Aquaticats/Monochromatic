/**
 Built testing seam for the daily update and its package checks: the plan, the run, the record and hold readers, and
 the check comparisons.

 This sub-entry exists only so this package's tests exercise bundled code. Every re-exported declaration is internal and
 carries no compatibility promise. It sits beside `testing.ts` because that seam reached the file's line limit.

 @module
 */

export {
  dailyUpdateGroups,
  ENVIRONMENT_LAUNCHER_SCRIPT,
  INSTALL_TIMEOUT_MS,
  launcherExec,
  pantsTask,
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
  runGroup,
  runStep,
  runSteps,
} from './daily-update-run.ts';
export { runDailyUpdate, } from './daily-update-run-daily.ts';
export { runWithHold, } from './daily-update-run-with-hold.ts';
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
  type PatchedPackage,
  patchEntriesOf,
} from './daily-update-patch-entries.ts';
export {
  type PatchHoldPlan,
  type PatchOverridePin,
  pinPatchOverrides,
  unpinPatchOverrides,
} from './daily-update-patch-overrides.ts';
export { patchHoldSentence, } from './daily-update-patch-hold-words.ts';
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
  CPU_QUOTA_PERCENT_PER_THREAD,
  CPU_QUOTA_SPARE_THREADS,
  cpuQuota,
  MINIMUM_CPU_QUOTA_THREADS,
} from './daily-update-cpu-quota.ts';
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
export {
  OUTPUT_TAIL_CHARACTERS,
  pantsLoggedStandardOutputOf,
  runCommandBounded,
} from './daily-update-command.ts';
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
  resultOutcomeOf,
} from './daily-update-check-comparison.ts';
export { compareAfterUpdate, } from './daily-update-check-failed-packages.ts';
export {
  type CheckState,
  decodeCheckState,
  encodeCheckState,
  readCheckState,
  RUST_FULL_PASS_INTERVAL_DAYS,
  RUST_FULL_PASS_INTERVAL_MS,
  type WrittenCheckState,
  writeCheckState,
} from './daily-update-check-state.ts';
export {
  isTypeScriptCompilerName,
  type CheckSelection,
  type SelectionFacts,
  selectChecksFromFacts,
  selectChecksForUpdate,
} from './daily-update-check-selection.ts';
export {
  changedPathsBetweenCommits,
  readManifestsAtCommit,
} from './daily-update-workspace-manifests.ts';
export { runChecks, } from './daily-update-check-run.ts';
export {
  FAILED_PACKAGES_PATH,
  readPending,
  realCheckEffects,
} from './daily-update-check-effects.ts';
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
  failedStepEnding,
  failedStepMarker,
  renderFailedStepIssue,
  reportFailedSteps,
} from './daily-update-failed-step-issue.ts';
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
  storeFailureLineOf,
  storeFailureTextOf,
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
export { taskCommandOf, } from './daily-update-pants-tasks.ts';
export { FETCH_RUST_DEPENDENCIES_PROGRAM, } from './daily-update-fetch-changed-cargo-locks.ts';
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
  LISTED_SELECTED_CHECKS,
  LISTED_SKIPPED_CHECKS,
  selectionNotice,
} from './daily-update-check-selection-notice.ts';
export {
  forkTestComparison,
  forkTestComparisons,
} from './daily-update-fork-test-issues.ts';
export {
  NOTIFIER_VARIABLE,
  notifierEnvironment,
  notifierProgram,
} from './daily-update-effects.ts';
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
