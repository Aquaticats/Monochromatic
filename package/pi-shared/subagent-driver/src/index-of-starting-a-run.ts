/**
 The library surface of the commands that start a run: the provider pools, the worktree, the unit, the batch and the retrying
 start. `index.ts` re-exports it.

 @module
 */

/**
 Starting a run: the provider pools it shares, the worktree it works in, the unit it runs as, the batch that starts several, and
 the retrying start that waits for a slot. The commands are `start-pi-run-when-a-pool-has-room.ts`,
 `start-pi-run-in-a-worktree.ts`, `retry-pi-run-start-until-a-pool-has-room.ts` and `start-pi-runs-from-a-batch-list.ts`.
 */
export * from './index-of-the-provider-pools.ts';

/**
 The work a run started, told from the work that merely stands where it worked, and the words a reader of a wake meets.
 */
export * from './own-work-of-a-run.ts';
export * from './processes-in-a-runs-folders.ts';
export * from './the-words-of-a-wake.ts';

export {
  COUNTS_ONLY_OPTION,
  MODEL_OPTION,
  NAME_OPTION,
  POOL_GATE_USAGE,
  PROVIDER_OPTION,
  type PoolGateOptions,
  PoolGateOptionsError,
  RUNS_FOLDER_OPTION,
  SESSION_OF_OPTION,
  WALL_OPTION,
  parsePoolGateOptions,
} from './parse-pool-gate-options.ts';
export {
  NO_WORKTREE_BRANCH,
  type WorktreeLauncherOptions,
  WORKTREE_LAUNCHER_USAGE,
  WorktreeLauncherOptionsError,
  parseWorktreeLauncherOptions,
  worktreeFolderOf,
  writtenWordsIn,
} from './parse-worktree-launcher-options.ts';
export {
  MINIMUM_CPU_PERCENT_BASIS,
  MINIMUM_CPU_PERCENT_MEASUREMENT,
  MINIMUM_CPU_PERCENT_OF_A_RUN,
  cpuPercentIsTooSmall,
  cpuPercentTooSmallOf,
} from './minimum-cpu-percent-of-a-run.ts';
export {
  SessionFileUnreadableError,
  sessionFileInSummary,
  sessionFileOfRun,
} from './session-file-of-a-run.ts';
export {
  type RunFolderOfAnOptionValue,
  runFolderOfAnOptionValue,
} from './run-folder-of-an-option-value.ts';
export { nextRunNumber, } from './next-run-number.ts';
export {
  launcherEndedLineOf,
  unitStateNow,
} from './the-line-a-launcher-ends-with.ts';
export {
  askAboutItsWork,
  askAboutItsWorkOrReportAFailure,
  type WorkAsked,
  type WorkWaitedFor,
} from './kept-while-work-runs.ts';
export {
  CHECKOUT_MARKER,
  CheckoutNotFoundError,
  GitFolderAboveTheCheckoutError,
  GitFoldersUnreadableError,
  checkoutFolderOf,
  gitFoldersOf,
  gitFoldersTheFilesName,
} from './checkout-of-a-command.ts';
export * from './index-of-a-runs-file-system.ts';
export * from './index-of-the-user-manager.ts';
export {
  PI_LOAD_FAILURE_TEXT,
  PI_START_CHECK_MEMORY_SECONDS,
  type PiStartAnswer,
  type PiStartCheckOutcome,
  type PiStartCheckRecord,
  type StartChecks,
  StartRefusedError,
  absoluteFolderProblemIn,
  answersIn,
  baseProblemIn,
  markerProblemIn,
  piProblemIn,
  piStartCheckFileIn,
  nameProblemIn,
  promptProblemIn,
  scratchFolderProblemIn,
  startRefusalsIn,
} from './checks-before-a-start.ts';
export {
  ENTRY_REASON_CHARACTERS,
  reasonInFailedStart,
} from './reason-in-a-failed-start.ts';
export {
  PI_STANDARD_ERROR_TAIL_BYTES,
  PI_STANDARD_ERROR_TAIL_LINES,
  type PiStandardErrorTail,
  lastOfPiStandardError,
} from './last-of-pi-standard-error.ts';
export {
  type FinishedRunTurns,
  NO_FINISHED_RUN,
  RUNS_OF_ONE_KIND_TO_TRUST,
  TURN_CAP_MARGIN,
  type TurnCapSizing,
  finishedTurnsIn,
  kindOfRun,
  turnCapSizing,
} from './turn-cap-of-finished-runs.ts';
export { AGENT_WORK_SLICE, } from './agent-work-slice.ts';
export {
  UNIT_GRACE_SECONDS,
  UNIT_IO_WEIGHT,
  type UnitCommandRequest,
  runUnitOf,
  runtimeMaxSecondsOf,
  swapCapOf,
  unitCommandOf,
} from './unit-command-of-a-run.ts';
export {
  BASE_OF_A_RUN_NAMING_NONE,
  type GitRunner,
  GitCommandFailedError,
  type WorktreeOutcome,
  WorktreeFolderOccupiedError,
  branchExists,
  WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
  makeWorktree,
  removeWorktree,
  worktreeOutcomeOf,
} from './worktree-of-a-run.ts';
export {
  PATH_BYTES_FIELD_SUFFIX,
  QUEUE_STATES,
  QUEUE_WORK_DIRECTORY,
  type QueueState,
  RELINK_KIND,
  type RelinkQueueReading,
  relinkQueueStateOf,
} from './the-queue-state-of-a-worktrees-relink.ts';
export {
  relinkQueueLineOf,
  wordsOf,
} from './the-line-a-launcher-prints-about-a-relinks-queue-state.ts';
export {
  BULK_STEP_QUIET_SECONDS,
  type GitStepClass,
  QUICK_STEP_QUIET_SECONDS,
  QUICK_STEP_SUBCOMMANDS,
  QUIET_WINDOW_VARIABLE,
  type QuietWindows,
  classOfAGitRun,
  classWordsOf,
  quietWindowMillisecondsOf,
  quietWindowsOf,
} from './quiet-windows-of-the-git-wrapper.ts';
export {
  type LineMeaning,
  type ReadingOfAnAdd,
  aFreshReading,
  meaningOfALine,
} from './signs-of-work-an-add-shows.ts';
export {
  type ProcessOfAnAddsTree,
  type TreeOfAnAdd,
  aTreeNoLookHasSeen,
  lookAtTheTreeOfAnAdd,
  movedSinceTheLookBefore,
} from './disk-bytes-an-add-moved.ts';
export {
  type WatchedCommandEnding,
  type WatchedCommandRequest,
  runWatchedCommand,
} from './an-add-watched-while-it-runs.ts';
export {
  type QuietEnding,
  theQuietEndingLine,
} from './the-line-a-launcher-writes-when-an-add-shows-no-work.ts';
export {
  GATE_OUTPUT_TAIL_CHARACTERS,
  type RetriedStart,
  retryStartUntilAPoolHasRoom,
  waitingLineOf,
} from './retry-start.ts';
export {
  RETRY_START_USAGE,
  type RetryStartOptions,
  RetryStartOptionsError,
  parseRetryStartOptions,
} from './parse-retry-start-options.ts';
export {
  BATCH_DEFAULT_CPU_PERCENT,
  BATCH_DEFAULT_DEADLINE_SECONDS,
  BATCH_DEFAULT_MEMORY,
  BATCH_DEFAULT_TASK_COUNT,
  BATCH_DEFAULT_WALL_SECONDS,
  BATCH_ENTRY_FIELDS,
  BATCH_RETRY_PERIOD_SECONDS,
  BATCH_STAGGER_MILLISECONDS,
  BatchListError,
  type BatchEntry,
  ENTRY_LINE_CHARACTERS,
  ENTRY_OUTPUT_KEPT_CHARACTERS,
  type StartedBatch,
  type StartedEntry,
  batchEntriesIn,
  entryLineOf,
  promptFileOf,
  retryWordsOf,
  startBatch,
} from './batch-list.ts';
export {
  BATCH_USAGE,
  type BatchOptions,
  BatchOptionsError,
  parseBatchOptions,
} from './parse-batch-options.ts';
export {
  type FinishedRun,
  type FinishRequest,
  finishTheRun,
} from './finish-a-run.ts';
export {
  type ShownCommandEnding,
  runCommandShowingItsOutput,
} from './run-command.ts';
export {
  CommandAnswerMissingError,
  requiredOutputOf,
} from './required-output-of-a-command.ts';
export {
  GIT_ENVIRONMENT,
  GIT_TIMEOUT_SECONDS,
  gitRunnerOf,
} from './git-command.ts';
export {
  GIT_WRAPPER_PREFLIGHT_ANSWER_MILLISECONDS,
  GIT_WRAPPER_PREFLIGHT_SILENCE_MILLISECONDS,
  GitWrapperPreflightError,
  GitWrapperPreflightUnansweredError,
  WRAPPER_COMMAND,
  refuseUnlessTheWrapperAnswersGit,
} from './git-wrapper-preflight.ts';
export {
  NO_SUCH_PROGRAM,
  programOnAPath,
} from './program-on-a-path.ts';
export { siblingCommandEntry, } from './sibling-command-entry.ts';
/**
 The library surface of one run's scratch folder: naming it, making it, clearing it, and the words and the file moves each of those
 answers with, kept in a file of its own for the same reason.
 */
export * from './index-of-a-runs-scratch-folder.ts';
export {
  type TailKeeper,
  tailKeeper,
} from './tail-of-a-command.ts';
export {
  firstWordOf,
  isDigitsOnly,
  valueOfOption,
} from './text-of-an-option.ts';
export { optionIn, } from './option-in.ts';

/**
 A review whose run wrote no review file, and the command that saves its last message:
 `save-the-final-message-of-a-review-that-wrote-no-review-file.ts`.
 */
export {
  SAVED_REVIEW_NOTE,
  type SavedReview,
  lastAssistantTextIn,
  longestAssistantTextIn,
  newestRunOf,
  saveTheLastMessage,
} from './last-message-of-a-review.ts';
export {
  SAVE_REVIEW_USAGE,
  SaveReviewOptionsError,
  parseSaveReviewOptions,
} from './parse-save-review-options.ts';
export {
  NOT_RUNNING_LOOKS_TO_END,
  type UnitWaitOutcome,
  UNIT_STATE_INTERVAL_MILLISECONDS,
  UNIT_WAIT_GRACE_SECONDS,
  unitStateOf,
  waitForUnitToEnd,
} from './wait-for-a-unit-to-end.ts';

/**
 Reading the runs of a machine: what a running run's feed says, what ended since a time, how long each run started since a time
 took to give its first answer, and waiting for a unit to come up. The commands are `list-running-pi-runs-with-their-turns.ts`,
 `list-runs-that-ended-since.ts`, `the-first-answer-of-every-run-started-since-a-time.ts` and `wait-for-a-unit-to-become-active.ts`.
 */
export {
  type FeedOfARunningRun,
  ageTextOf,
  feedOfARunningRun,
  runningRunLineOf,
  runningRunLinesOf,
  turnsInFeed,
} from './turns-of-running-runs.ts';
export * from './index-of-runs-a-start-reads-after.ts';

/**
 The first answer of every run started since a time: the time to first answer the search for how many agents this machine carries
 judges a level's half by, with every answer past the bound marked and every run that gave none named. The command is
 `the-first-answer-of-every-run-started-since-a-time.ts`.
 */
export {
  type FirstAnswers,
  type ReadingOfARun,
  type RunLeftOut,
  type RunStartedSince,
  FIRST_ANSWER_BOUND_MILLISECONDS,
  firstAnswerIn,
  firstAnswersOldestFirst,
  firstAnswersOfRunsStartedSince,
  pastTheBound,
} from './first-answers-of-runs-started-since.ts';
export {
  firstAnswerLineOf,
  firstAnswersSummaryLineOf,
  leftOutLineOf,
  leftOutNameLinesOf,
  otherHalfLineOf,
} from './the-lines-the-first-answers-print.ts';

/**
 What one run's Pi is handed: its environment with every credential-named variable, every variable naming the owner's desktop
 display and every secret value taken out, the stand-ins for the two service-manager tools first on its `PATH`, and the words that
 load the guard's extension.
 */
export {
  type EnvironmentOfARun,
  environmentOfARun,
} from './environment-of-a-run.ts';

/**
 The system-manager guard: its links, its option table, the reading of one call, the decision about it and what a stand-in does with
 it. Kept in a file of its own, and re-exported here, because this file had come to the line budget a file is allowed.
 */
export * from './index-of-the-system-manager-guard.ts';
