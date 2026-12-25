/**
 Library surface of the Pi subagent driver. The bin is `drive-pi-subagent.ts`.

 @module
 */

export {
  type CommandRequest,
  type ConnectionListeners,
  type ConnectionRequest,
  type ConnectionToPi,
  startConnectionToPi,
  type ShutDownOutcome,
  type ShutDownRequest,
} from './connection-to-pi.ts';
export {
  type CheckedRuns,
  defaultCheckedRunsFile,
  readCheckedRuns,
  writeCheckedRuns,
} from './checked-runs.ts';
/**
 The word every unit of this package that must outlive the kernel's kill of one of its processes is given.
 */
export { OOM_POLICY_OF_A_UNIT, } from './oom-policy-of-a-unit.ts';
export {
  COMMAND_ANSWER_MILLISECONDS,
  FEED_PREVIEW_CHARACTERS,
  IDLE_SECONDS_OF_A_RUN,
  ASKS_TO_GO_ON_AFTER_A_REFUSAL_FOR_SIZE,
  CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,
  MODEL_ERROR_RETRY_BASE_SECONDS,
  MODEL_ERROR_RETRY_CAP,
  MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS,
  NESTED_RUN_VARIABLE,
  NO_PI_RETRY_GAVE_UP,
  NO_RUN_FAILURE,
  POLL_MILLISECONDS,
  SCRATCH_ROOT_VARIABLE,
  SHUTDOWN_GRACE_MILLISECONDS,
  SHUTDOWN_STAGES,
  START_UP_ANSWER_MILLISECONDS,
  STOP_FILE_NAME,
  TEARDOWN_ANSWER_MILLISECONDS,
  TEARDOWN_MILLISECONDS,
} from './driver-constants.ts';
export type {
  AskToGoOn,
  CommandAnswer,
  CommandEnding,
  CompactionOfPi,
  CutCall,
  DriverOptions,
  EndedCommand,
  EndReason,
  EventObservation,
  LastStretch,
  PiExit,
  PiRecord,
  PiRetryGaveUp,
  RecordOfPiRun,
  RetryTaken,
  RunEnding,
  RunFailure,
  RunProgress,
  RunSummary,
} from './driver-types.ts';
/**
 What a model error is, and what the driver does about one: the kinds a failure's text names, the waits and prompts an attempt
 carries, and the one kind the run's own events decide. Kept in a file of its own so this list stays within the line budget a file
 is allowed.
 */
export * from './index-of-model-errors.ts';
export {
  DRIVER_USAGE,
  DriverOptionsError,
  parseDriverOptions,
} from './parse-driver-options.ts';
export {
  LAST_STRETCH_CEILING_SECONDS,
  LAST_STRETCH_SHARE_DIVISOR,
  REPORT_RESERVE_CEILING_SECONDS,
  REPORT_RESERVE_SHARE_DIVISOR,
  lastStretchSecondsForWallClock,
  reportReserveSecondsForWallClock,
} from './last-stretch-constants.ts';
export {
  lastStretchMessageOf,
  reportAfterCutMessageOf,
} from './last-stretch-of-a-run.ts';
export {
  preview,
  textOfParts,
  thinkingLengthOf,
} from './previews-of-pi-messages.ts';
export {
  fieldsOf,
  isRecord,
  recordsIn,
  textOf,
} from './read-pi-fields.ts';
export {
  type RecordOfPiRunRequest,
  startRecordOfPiRun,
} from './record-of-pi-run.ts';
export { END_REASONS, } from './driver-types.ts';
export {
  CLEAN_END_REASONS,
  endReasonOfPromptWait,
  finalEndReason,
} from './end-reasons.ts';
export {
  carriesCredentialName,
  CREDENTIAL_NAME_WORDS,
  type EnvironmentWithoutCredentials,
  stripCredentialsFromEnvironment,
  type VariableKeptWithItsReason,
  VARIABLES_KEPT_DESPITE_CREDENTIAL_NAME,
} from './environment-without-credentials.ts';
export {
  answerModelError,
  type RetryWaiting,
} from './answer-a-model-error.ts';
export {
  CARGO_SHADOW_PRIVATE_CARGO_STATE_FOLDER_NAME,
  CARGO_SHADOW_PRIVATE_CARGO_STATE_VARIABLE,
  cargoShadowPrivateCargoStateOfARun,
} from './cargo-shadow-private-state-of-a-run.ts';

/**
 The driver of one run: its starts, the watch that follows the prompt, and what the run is put away with. Kept in a file of its own
 so this list stays within the line budget a file is allowed.
 */
export * from './index-of-a-driver-run.ts';

/**
 The masking of this machine's secret values: the values it is armed with, and the extension Pi loads with them. Kept in a file of
 its own for the same reason.
 */
export * from './index-of-secret-value-masking.ts';

/**
 The guard that keeps a run's `edit` and `write` calls out of the repository's main checkout: the folders it holds, the extension
 Pi loads with them, and the decision it answers. Kept in a file of its own for the same reason.
 */
export * from './index-of-the-main-checkout-guard.ts';

/**
 What the watch for runs that should have come back reads, and the lines it answers with. The command is
 `watch-overdue-pi-runs.ts`.
 */
export {
  END_REASONS_WITHOUT_A_JOB,
  type FinishedPiRun,
  finishedPiRunsIn,
} from './finished-pi-runs.ts';
export {
  type OverdueLook,
  type OverdueLookRequest,
  lookAtPiRuns,
} from './look-at-pi-runs.ts';
export {
  BUSY_COMMAND_CHARACTERS,
  NO_BUSY_PROGRAM,
  averageProcessorsTextOf,
  busyProgramLineOf,
} from './busy-program-line.ts';
export {
  BUSY_PROCESSOR_AVERAGE,
  BUSY_PROCESSOR_AVERAGE_VARIABLE,
  BUSY_PROCESSOR_SECONDS,
  BUSY_PROCESSOR_SECONDS_VARIABLE,
  type BusyProcessBars,
  busyProcessBarsOf,
} from './busy-process-constants.ts';
export {
  type ProgramUnderARun,
  programsUnderARun,
} from './programs-under-a-pi-run.ts';
export {
  averageProcessorsOf,
  cpuSecondsInStat,
  programOfCommand,
} from './process-records-of-a-run.ts';
export {
  LOOK_INTERVAL_MILLISECONDS,
  MILLISECONDS_PER_MINUTE,
  OPEN_CALL_PERCENTILE,
  OVERDUE_PERCENTILE,
  RECHECK_MILLISECONDS,
} from './overdue-constants.ts';
export {
  comparedAgainstTextOf,
  deadlineTextOf,
  limitsTextOf,
  minutesOf,
  percentTextOf,
} from './overdue-line-text.ts';
export {
  type FinishedRunEvidence,
  evidenceFromRunsFolder,
  NO_SAMPLE,
  percentileOf,
} from './overdue-limits.ts';
export {
  CHECK_IN_USAGE,
  type CheckInOptions,
  CheckInOptionsError,
  parseCheckInOptions,
} from './parse-check-in-options.ts';
export {
  type WatchOptions,
  WATCH_USAGE,
  WatchOptionsError,
  parseWatchOptions,
} from './parse-watch-options.ts';
export {
  parseProcessListing,
  type ProcessUnderARun,
  ProcessListingUnreadableError,
  processesUnder,
  startProcessTable,
} from './processes-under-a-pi-run.ts';
export {
  type CommandOutput,
  type RunCommand,
  outputOfACommandThatThrew,
  runCommandWithChildProcess,
} from './run-command.ts';
export { latestRunFolderOf, } from './run-folder-of-a-unit.ts';
export {
  monotonicMicrosecondsNow,
  parseRunningPiUnits,
  PiUnitsUnreadableError,
  type RunningPiUnit,
  runNameOfUnit,
  startRunningPiUnits,
  unitNameOfGiven,
} from './running-pi-units.ts';
export {
  type OpenToolCall,
  type ToolCallTimes,
  toolCallTimesOfFeed,
} from './tool-call-times-of-a-feed.ts';
/**
 The naming of a tool call a run holds open past the limit the finished runs give, and the reading of the lines it wrote: what a
 start and `check-in-on-pi-runs` meet without a watch, beside the watch's own two commands above.
 */
export * from './naming-a-call-open-past-what-finished-calls-take.ts';
/**
 The desktop notification of a call named as open past what finished calls take: the one notification the naming starts through
 `@monochromatic-dev/desktop-notification-core`, the channel it is posted on, and the one line a delivery that did not go out
 leaves on the run's standard error.
 */
export * from './notification-of-a-named-call.ts';
export * from './overdue-calls-of-running-runs.ts';
export {
  type OverdueWatchRequest,
  watchForOverdueRuns,
} from './watch-for-overdue-runs.ts';

/**
 Whether one process is descended from another, which tells the work a run started from the work of the session, run or person
 that started it.
 */
export {
  NO_PARENT_RECORD,
  descendsFrom,
  parentOfProcess,
} from './processes-descended-from-a-process.ts';

/**
 The step a launcher takes after its unit ended: an agent that ended its turn while work it started still runs is waited for, then
 resumed with a short note. The launcher `start-pi-run-in-a-worktree.ts` takes it.
 */
export {
  WAKE_LIMIT,
  WORK_POLL_MILLISECONDS,
  OWN_WORK_GRACE_SECONDS,
  OWN_WORK_GRACE_VARIABLE,
  ownWorkGraceSecondsOf,
  OWN_WORK_NAMED_IN_A_NOTE,
  type WakeOutcome,
  type WakeResumeAnswer,
  wakeIfItsOwnWorkOutlivesItsTurn,
  workWaitMillisecondsOf,
} from './wake-a-run-whose-work-outlives-its-turn.ts';
export {
  cgroupOf,
  unitNamedBy,
  wakeMessageOf,
  workOutlivingTheTurnIn,
  workTheToolReportedIn,
} from './work-the-run-left-running.ts';

/**
 A batch started as its own systemd user unit, so it outlives the process that asked for it: `start-a-batch-in-its-own-unit.ts`.
 */
export {
  BATCH_UNIT_CPU_PERCENT,
  BATCH_UNIT_IO_WEIGHT,
  BATCH_UNIT_MEMORY,
  BATCH_UNIT_SECONDS,
  BATCH_UNIT_TASK_COUNT,
  type BatchUnitRequest,
  batchOutputFileOf,
  batchUnitCommandOf,
  batchUnitNameOf,
  startedLineOf,
} from './batch-run-as-a-unit.ts';

/**
 Which run worktrees are finished, which worktree no run folder claims, and how one of those is removed:
 `index-of-worktree-removal.ts` holds the list so this one stays inside its line budget.
 */
export * from './index-of-worktree-removal.ts';

/**
 Whether a path is inside a folder, read over the paths themselves: `finished-worktrees.ts`. It is re-exported here by name because
 the main checkout's guard exports a reader of the same name, which resolves symbolic links, and a star export of both would make
 the name ambiguous.
 */
export { isInside, } from './finished-worktrees.ts';

/**
 The launchers that outlived their units: which processes are launchers, which of them have outlived a unit that ended, and the
 order they are ended in. The command is `list-launchers-whose-unit-has-ended.ts`.
 */
export {
  LAUNCHER_MINIMUM_AGE_SECONDS,
  NO_RUN_RECORD,
  RUN_ENDED_GRACE_SECONDS,
  type LauncherPastItsUnit,
  type LauncherProcess,
  type SignalProcess,
  STOP_SIGNAL,
  childrenOf,
  launcherLineOf,
  launchersIn,
  launchersPastTheirUnits,
  optionWordOf,
  signalFailureLineOf,
  stopLaunchers,
  stopTargetsOf,
  wordsInCommand,
} from './launchers-whose-unit-has-ended.ts';
export { unitStateIsRunning, } from './wait-for-a-unit-to-end.ts';

/**
 The library surface of the commands that read what is going on, kept in a file of its own for the same reason.
 */
export * from './index-of-reading-what-is-going-on.ts';

/**
 The count of the machines a listing of rented machines holds, by the two-letter prefix of each machine's name against the
 rounds running, and the lines the command `list-rented-machines-by-prefix-against-running-rounds` prints.
 */
export * from './machines-standing-by-prefix.ts';
export * from './the-lines-a-machines-standing-count-prints.ts';

/**
 The counting of the context a Claude subagent reads with each answer, and the wait for a mark a session names: its reader, the
 lines the command prints and the bounded wait. Kept in a file of its own for the same reason as the lists below.
 */
export * from './index-of-the-context-a-claude-subagent-reads-with-an-answer.ts';

/**
 A runs folder a test writes its own runs into, so no test reads the real one.

 @internal
 */
export {
  type DisposableRunsFolder,
  type RunFixture,
  standInRunsFolder,
} from './stand-in-runs-folder-for-tests.ts';

/**
 Exported so a test can hand the splitter the chunks it chooses, instead of hoping a scheduler splits a record.
 @internal
 */
export {
  startLineSplitter,
  type SplitPiOutputRequest,
} from './split-pi-output.ts';

/**
 The summary a writer of a summary that stops between its steps publishes, exported so the test that kills that writer can name the
 bytes it would have left.
 @internal
 */
export { summaryTheStoppingWriterPublishes, } from './summary-the-stopping-writer-publishes-for-tests.ts';

/**
 A run's summary, which a folder holds once: written whole or not at all, refused when a summary is already there, and refused at
 the start of a run that was given the folder of one.
 */
export {
  type BetweenSummaryWriteSteps,
  type SummaryWriteStep,
  RunFolderHoldsAnEarlierAttemptError,
  earlierAttemptProblemIn,
  earlierAttemptProblemOf,
  refuseWhenTheFolderHoldsAnEarlierAttempt,
  writeSummary,
} from './write-summary.ts';

/**
 The name of the note a start's launcher writes into the run folder before it starts the driver, which the check for an earlier
 attempt's records leaves out because it is this start's own.
 */
export { PI_PLUGINS_REFRESH_FILE_NAME, } from './saying-what-the-refresh-owed-a-start.ts';

/**
 The library surface of reading a run's own records, kept in a file of its own for the same reason.
 */
export * from './index-of-reading-a-run.ts';

/**
 The library surface of starting a run, kept in a file of its own so that neither list outgrows the line budget.
 */
export * from './index-of-starting-a-run.ts';

/**
 The library surface of the built files Pi loads of this repository's plugins, kept in a file of its own for the same reason.
 */
export * from './index-of-the-built-files-of-the-pi-plugins.ts';

/**
 The library surface of the two units that rebuild those files at each move of `main`, kept in a file of its own for the same reason.
 */
export * from './index-of-the-pi-plugins-rebuild-unit.ts';

/**
 The library surface of the review commands, kept in a file of its own for the same reason.
 */
export * from './index-of-reviewing-a-change.ts';

/**
 The library surface of the tools that start, hold and wait for rounds, kept in a file of its own for the same reason.
 */
export * from './index-of-the-round-tools.ts';

/**
 The library surface of resuming every round a provider error ended, kept in a file of its own for the same reason.
 */
export * from './index-of-the-resume-of-a-provider-ended-round.ts';

/**
 The library surface of ending a shell command that wrote no byte past the idle limit, kept in a file of its own for the same
 reason.
 */
export * from './index-of-idle-commands.ts';

/**
 The library surface of the commands that steer a run and read what it answered, kept in a file of its own for the same reason.
 */
export * from './index-of-launcher-tools.ts';

/**
 The library surface of the write-and-sync probe of the search for how many agents this machine carries, kept in a file of its own
 for the same reason.
 */
export * from './index-of-the-write-and-sync-probe.ts';

/**
 The library surface of the check a merge owner runs after a merge to this package's source: the verdict one run folder answers, the
 sentences it refuses with, and the stand-in Pi it starts the driver against. Kept in a file of its own because this list had come to the
 line budget a file is allowed.
 */
export * from './index-of-the-check-after-a-merge.ts';

/**
 The library surface of the step that inserts the missing Markdown line breaks of a run once its unit has ended. Kept in a file of its
 own for the same reason.
 */
export * from './index-of-the-markdown-line-breaks-of-a-run.ts';

/**
 The library surface of the step that reads a finished run's branch against its pnpm lockfile. Kept in a file of its own for the same
 reason.
 */
export * from './index-of-the-pnpm-lock-a-run-owes.ts';

/**
 The library surface of the agent watch and the send-back of an ended agent, kept in a file of its own for the same reason.
 */
export * from './index-of-the-agent-watch-and-send-back.ts';

/**
 The landing's library surface: the branch selection its `find` text reads and the lock every landing takes.
 */
export * from './index-of-a-landing.ts';
