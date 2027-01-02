/**
 Built testing seam for the daily update and its report of GitHub's checks: the plan, the run, the record and hold readers, and
 the report of GitHub's checks.

 This sub-entry exists only so this package's tests exercise bundled code. Every re-exported declaration is internal and
 carries no compatibility promise. It sits beside `testing.ts` because that seam reached the file's line limit.

 @module
 */

export {
  atStepStart,
  dailyUpdateGroups,
  GRADLE_CHECKSUMS_STEP_PROGRAM,
  INSTALL_TIMEOUT_MS,
  pantsTask,
  programCommand,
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
  outputOf,
  renderUnit,
  requireMainCheckout,
  SERVICE_LIMITS,
  SERVICE_UNIT_NAME,
  TIMER_ENABLE_COMMAND,
  TIMER_UNIT_NAME,
  UNIT_SOURCE_DIRECTORY,
} from './daily-update-timer-install-units.ts';
export {
  type InstallCommandRunner,
  type InstallReport,
  installFailureReport,
} from './daily-update-timer-install-commands.ts';
export { main, } from './daily-update-timer-install-logic.ts';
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
export { GH_CALL_TIMEOUT_MS, } from './daily-update-check-bounds.ts';
export {
  type CheckState,
  decodeCheckState,
  encodeCheckState,
  readCheckState,
  type Waiting,
  writeCheckState,
} from './daily-update-check-state.ts';
export {
  GITHUB_CHECKS_STATE_PATH,
  readPending,
  GH_ENVIRONMENT,
  isAncestorCommit,
  realCheckEffects,
  runGh,
} from './daily-update-check-effects.ts';
export {
  GITHUB_CHECK_IDS,
  KEPT_LINE_CHARACTERS,
  KEPT_LOG_LINES,
  packageLinesOf,
  PUSH_CHECKS_WORKFLOW,
} from './daily-update-github-checks.ts';
export {
  reportGithubChecks,
  WHERE_CHECKS_RUN,
} from './daily-update-github-report.ts';
export { RUNS_READ_LIMIT, } from './ci-push-checks-records.ts';
export {
  CHECKSUM_WRITER,
  type DueBuild,
  dueBuildsIn,
  guestLineOf,
  type ProgramRequest,
  PUSH_WAIT,
  RENTING_PLACES,
  writeDueGradleChecksums,
} from './daily-update-gradle-checksums.ts';
export { throwAwayLargePantsStore, } from './daily-update-large-pants-store.ts';
export {
  runUpdateWithChecks,
  type UpdateWithChecksResult,
} from './daily-update-check-phase.ts';
export {
  PANTS_LEFTOVER_MAXIMUM_AGE_MS,
  type PantsLeftoversReport,
  pantsLeftoversSummary,
  removeOldPantsLeftovers,
} from './daily-update-pants-leftovers.ts';
export {
  PLUGIN_BUNDLES_BRANCH_PREFIX,
  PLUGIN_BUNDLES_CHECK_STEP_NAME,
  PLUGIN_BUNDLES_RUN_WAIT,
  takePluginBundlesForUpdate,
} from './daily-update-plugin-bundles.ts';
export {
  fenceAround,
  issueMarker,
  landedCommitsText,
  LISTED_LANDED_COMMITS,
  MAXIMUM_MOVE_LINES,
  renderIssue,
  rerunCommand,
} from './daily-update-issue-text.ts';
export { publishIssues, } from './daily-update-issue-publish.ts';
export { heldToolMarker, } from './daily-update-held-tool-issue.ts';
export * from './ci-push-checks-renew-measured-times.ts';
export * from './ci-push-checks-measured-times-list-renewal.ts';
export * from './ci-push-checks-measured-times-log.ts';
export * from './ci-push-checks-measured-time.ts';
export * from './daily-update-renew-measured-times.ts';
export {
  firstWord,
  heldToolOf,
  NO_HELD_TOOL,
  readUpdateReport,
  THE_UPDATE_HELD_TOOLS_EXIT_CODE,
} from './daily-update-update-report.ts';
export {
  LOCK_ROWS_NOT_PUT_BACK,
  NO_INSTALL_FAILURES,
  putFailedRowsBackInLock,
  readInstallFailures,
} from './daily-update-install-failures.ts';
export {
  cargoLockMoves,
  PNPM_LOCK_FILE,
  pnpmImporterMoves,
  toolchainLockMoves,
} from './daily-update-lock-moves.ts';
export { FETCH_RUST_DEPENDENCIES_PROGRAM, } from './daily-update-fetch-changed-cargo-locks.ts';
export type {
  CheckEffects,
  CheckReport,
  GhRequest,
  GhResult,
  GithubCheckId,
  LockMove,
  MoveSource,
  PublishOutcome,
  RenderedIssue,
} from './daily-update-package-check-types.ts';
export { LISTED_ISSUE_LINES, } from './daily-update-check-outcome-words.ts';
export {
  DAILY_UPDATE_CHANNEL,
  errorWithWhatGitPrinted,
  NOTIFICATION_BODY_CHARACTERS,
  notifyOwner,
  realEffects,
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
