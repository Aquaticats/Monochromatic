/**
 Library surface of one driver run: the starts Pi makes before one of them takes the prompt, the watch that follows the prompt,
 how the run is put away, and the line the driver prints as a run that did not end on its own terms ends.

 Kept in a file of its own, as the other surfaces are, so no one list outgrows the line budget a file is allowed.

 @module
 */

export {
  isAboveTheTaskTimeLimit,
  TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
  TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
  TASK_TIME_LIMIT_SECONDS,
  aboveTheTaskTimeLimitRefusalOf,
} from './the-time-limit-of-one-task.ts';
export { secondsWithinTheTaskTimeLimit, } from './checking-a-time-limit.ts';
export {
  type AnotherStart,
  anotherStartOf,
  type StartThatTookNoPrompt,
  startThatTookNoPromptOf,
  waitForAnotherStart,
} from './another-start-after-a-pi-exited-before-its-prompt.ts';
export {
  answerModelError,
  type RetryWaiting,
} from './answer-a-model-error.ts';
export {
  endsInACallWrittenAsText,
  endsInCallMarkup,
} from './an-answer-that-ends-in-a-call-written-as-text.ts';
export {
  CALL_WRITTEN_AS_TEXT_LINE_KIND,
  LINE_THAT_ASKS_FOR_THE_CALL_AGAIN,
} from './what-a-settled-run-ends-with.ts';
export {
  COMMAND_ANSWER_MILLISECONDS,
  FEED_PREVIEW_CHARACTERS,
  MILLISECONDS_PER_SECOND,
  NESTED_RUN_VARIABLE,
  START_ATTEMPTS,
  START_PAUSE_MILLISECONDS,
  START_SEQUENCE_MILLISECONDS,
  START_UP_ANSWER_MILLISECONDS,
} from './driver-constants.ts';
export type {
  NoFurtherStart,
  PiStartFailure,
} from './driver-types.ts';
export { errorCodeOf, } from './error-code-of.ts';
export {
  type RunPutAway,
  putTheRunAway,
} from './put-the-run-away.ts';
export {
  type StartsOfARun,
  startsOfARun,
} from './starts-of-a-run.ts';
export { wholePathOfACall, } from './whole-path-of-a-call.ts';
export {
  NestedDriverError,
  PiRunEndedEarlyError,
  supervisePiRun,
} from './supervise-pi-run.ts';
export {
  type Ending,
  endReasonOfRun,
} from './take-the-first-prompt.ts';
export {
  firstPromptOfARun,
  scratchFolderLineOf,
} from './the-first-prompt-of-a-run.ts';
export {
  makeTemporaryFolderOfARun,
  TEMPORARY_FOLDER_MODE,
  TEMPORARY_FOLDER_NAME,
  TEMPORARY_FOLDER_VARIABLES,
  TemporaryFolderNotMadeError,
  type TemporaryFolderVariables,
  variablesNamingTemporaryFolder,
} from './temporary-folder-of-a-run.ts';
export {
  ShortPathNotMadeError,
  shortPathToTheTemporaryFolderOfARun,
  TEMPORARY_FOLDER_LINK_KEY_CHARACTERS,
  TEMPORARY_FOLDER_LINKS_MODE,
  TEMPORARY_FOLDER_LINKS_NAME,
  temporaryFolderLinkNameOf,
} from './short-path-to-the-temporary-folder-of-a-run.ts';
export {
  noteSocketProblemOfTheTemporaryFolder,
  scratchRootOf,
} from './temporary-folder-of-a-run.ts';

/**
 The sockets a test binds: at one path, at a browser's depth under a folder a run is handed, and at the longest path the platform
 answers for. Exported so a test asks the platform rather than the code under test.

 @internal
 */
export {
  type BindAnswer,
  bindsABrowsersSocketUnder,
  bindsSocketAt,
  pathWithLength,
  platformSocketPathLimit,
} from './socket-binding-for-tests.ts';

/**
 The socket a browser binds under the folder a run's temporary files are given, which the driver answers for before it starts Pi.

 @internal
 */
export {
  bindsATemporaryFolderSocket,
  browserSocketPathUnder,
} from './socket-under-the-temporary-folder-of-a-run.ts';
export { endingLineOf, } from './the-line-a-driver-ends-with.ts';
export {
  type UnitsEnded,
  endTheUnitsOfARun,
  unitsRecordedIn,
} from './ending-the-units-a-run-started.ts';
export {
  type Clock,
  machineClock,
} from './the-clock-a-connection-reads.ts';
export { watchUntilEnded, } from './watch-pi-run.ts';
export {
  CLAIM_NAME_START,
  dropKeptNamesThatHoldNothing,
  keepFailure,
} from './an-inbox-message-pi-did-not-take.ts';
export type { WatchRequest, } from './watch-request.ts';
export {
  type StartWaitingRequest,
  startWaitingForAnAnswer,
  type WaitingForAnAnswer,
} from './wait-for-an-answer.ts';
export {
  LAST_STRETCH_CEILING_SECONDS,
  LAST_STRETCH_SHARE_DIVISOR,
  REPORT_RESERVE_CEILING_SECONDS,
  REPORT_RESERVE_CUT_ROUNDS,
  REPORT_RESERVE_SHARE_DIVISOR,
  TURN_STRETCH_SHARE_DIVISOR,
  TURNS_THE_TURN_STRETCH_NEEDS,
  lastStretchSecondsForWallClock,
  reportReserveSecondsForWallClock,
  turnStretchTurnsForCap,
} from './last-stretch-constants.ts';
export {
  lastStretchMessageOf,
  reportAfterCutMessageOf,
  reportAtTurnCapMessageOf,
  turnStretchMessageOf,
} from './last-stretch-of-a-run.ts';
export type {
  CutCall,
  LastStretch,
  TurnStretch,
} from './driver-types.ts';
