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
  SessionFileUnreadableError,
  sessionFileInSummary,
  sessionFileOfRun,
} from './session-file-of-a-run.ts';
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
  checkoutFolderOf,
} from './checkout-of-a-command.ts';
export {
  PI_LOAD_FAILURE_TEXT,
  PI_START_CHECK_MEMORY_SECONDS,
  type PiStartAnswer,
  type PiStartCheckOutcome,
  type PiStartCheckRecord,
  type StartChecks,
  StartRefusedError,
  answersIn,
  baseProblemIn,
  piProblemIn,
  piStartCheckFileIn,
  nameProblemIn,
  promptProblemIn,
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
export {
  UNIT_GRACE_SECONDS,
  UNIT_IO_WEIGHT,
  type UnitCommandRequest,
  runtimeMaxSecondsOf,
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
export {
  AGENT_SCRATCH_FOLDER_PARTS,
  KEPT_FOLDER_NAME,
  SCRATCH_FOLDER_NAME_END,
  type ScratchFolderOutcome,
  clearScratchFolderOfARun,
  scratchFolderOfARun,
} from './scratch-folder-of-a-run.ts';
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
 Reading the runs of a machine: what a running run's feed says, what ended since a time, and waiting for a unit to come up. The
 commands are `list-running-pi-runs-with-their-turns.ts`, `list-runs-that-ended-since.ts` and
 `wait-for-a-unit-to-become-active.ts`.
 */
export {
  type FeedOfARunningRun,
  ageTextOf,
  feedOfARunningRun,
  runningRunLineOf,
  runningRunLinesOf,
  turnsInFeed,
} from './turns-of-running-runs.ts';
export {
  type EndedRun,
  endedRunIn,
  endedRunLineOf,
  endedRunsSince,
  timeIn,
} from './runs-that-ended-since.ts';
export {
  type UnitWaitForActive,
  ACTIVATING_STATE,
  waitedLineOf,
  waitForUnitToBecomeActive,
} from './waiting-for-a-unit-to-become-active.ts';
export { SUMMARY_FILE_NAME, } from './runs-that-ended-since.ts';

/**
 What one run's Pi is handed: its environment with every credential-named variable and every secret value taken out, the stand-ins
 for the two service-manager tools first on its `PATH`, and the words that load the guard's extension.
 */
export {
  type EnvironmentOfARun,
  environmentOfARun,
} from './environment-of-a-run.ts';

/**
 The system-manager guard a run is armed with: the links that stand in front of `systemctl`, `systemd-run` and the four names this
 machine links to `systemctl`, the table of options those tools read, the reading of one call, the decision about it, and what a
 stand-in does with the call it was given. The entry itself is `system-manager-guard-stand-in.ts`, which is not exported: it runs a
 program and replaces its process.
 */
export {
  type ArmingOfTheStandIns,
  armingOfTheStandIns,
  realToolPathOf,
} from './arming-the-stand-ins-of-a-run.ts';
export {
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  isAProgramThatEndsTheMachine,
  LINK_NAMES_OF_THE_GUARD,
  PROGRAMS_THAT_END_THE_MACHINE,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  REAL_TOOL_VARIABLE_OF,
  STAND_IN_ENTRY_NAME,
  STAND_IN_FOLDER_NAME,
  STAND_IN_PROGRAMS,
  type AProgramTheGuardStandsInFor,
  type MachineEndingProgram,
} from './names-of-the-stand-ins.ts';
export {
  type DecisionOfACallToTheSystemManager,
  decisionOfACallToTheSystemManager,
  SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
} from './refusal-of-a-call-to-the-system-manager.ts';
export {
  OPTIONS_OF_SYSTEMCTL,
  OPTIONS_OF_SYSTEMD_RUN,
  type OptionArity,
  type OptionOfATool,
  VERBS_OF_SYSTEMCTL_THAT_ONLY_READ,
} from './options-the-system-manager-tools-accept.data.ts';
export {
  readTheWordsOfACall,
  type ReadingOfTheWords,
  type ScopeOfACall,
  type SystemManagerProgram,
} from './reading-the-words-of-a-call-to-the-system-manager.ts';
export {
  type BecomingTheRealTool,
  type OutcomeOfAStandInCall,
  outcomeOfACallToTheSystemManager,
  pathOfTheRealTool,
  programOfThisStandIn,
} from './the-call-a-stand-in-runs.ts';
