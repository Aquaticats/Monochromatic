/**
 The library surface of the tools that start, hold and wait for rounds, kept in a file of its own so that the package's index stays
 within the line budget a file is allowed.

 Each of these was a script of the coordinating session's scratch folder until 2026-12-02, when the day-old cleaner removed two of
 them under running work (`gh issue view 6893`). Their tests read what this file exports: the queue of held batches, the gate a pass
 puts to the pools, the frame a brief is written in, and the lines each command prints.

 @module
 */

export {
  type ClaimAttempt,
  type ClaimHolder,
  type ClaimHolderInFile,
  type HeldFileClaim,
  type HolderLiveness,
  type LivenessReader,
  ClaimOfAHeldFileError,
  aProcessIsThere,
  claimAHeldFile,
  claimFileOfHeldFile,
  claimHolderUnreadableLineOf,
  claimStillHeldLineOf,
  claimTakenOverLineOf,
  claimUnreadableLineOf,
  holderInAClaim,
  holderOfThisProcess,
  releaseTheClaim,
  startTickInAProcessRecord,
} from './a-claim-on-a-held-file.ts';
export {
  type FailedStarts,
  type ReadFailedStarts,
  failedStartsFileOf,
  failedStartsOf,
  failedStartsUnreadableLineOf,
  readsAsFailedStarts,
  removedFailedStarts,
  wroteFailedStarts,
} from './a-held-files-failed-starts.ts';
export {
  type TextOfAFile,
  parsedJSON,
  textOfAFile,
} from './text-of-a-file.ts';
export {
  type HeldBatchesOfOnePass,
  startedTheHeldBatchesOfOnePass,
} from './starting-the-held-batches-of-one-pass.ts';
export {
  type DriverBuildRequest,
  type DriversBuiltFiles,
  bringTheDriversBuiltFilesUpToDate,
} from './bringing-the-drivers-built-files-up-to-date.ts';
export {
  type BuiltFilePrint,
  type DriversBuiltFilesRecord,
  BUILT_ENTRY_NAME,
  BUILT_FOLDER_PARTS,
  DRIVER_PACKAGE_NAME,
  DRIVERS_BUILT_FILES_CLAIM_NAME,
  DRIVERS_BUILT_FILES_STAMP_FILE_NAME,
  builtFolderIn,
  changedCount,
  filesOfTheBuild,
  isCurrent,
  printsIn,
  recordsFolderIn,
  sameAsTheRecord,
} from './the-drivers-built-files.ts';
export {
  type HeldBatch,
  batchNameOfHeldFile,
  heldBatchesIn,
  heldBatchesOf,
  heldFileLeftLineOf,
  holdBatch,
  isHeldFileName,
  markBatchStarted,
  orderOfHeldFile,
} from './held-batches.ts';
export {
  HELD_SECONDS,
  type RefusedHeldBatch,
  noCandidateLineOf,
  overflowCandidateLineOf,
} from './held-batches-the-pool-refuses.ts';
export { batchUnitServiceNameOf, } from './batch-run-as-a-unit.ts';
export {
  type BatchTurnEnding,
  ROUND_NOT_STARTED,
  type RoundStanding,
  START_DEADLINE_SECONDS,
  addsInFlightOf,
  mayStartNow,
  roomForBatch,
  roundsGoingOf,
  roundsNamedInUnitListingOf,
  standingOfRound,
  startOneBatchInTurn,
} from './a-batch-started-in-turn.ts';
export {
  batchStartedOf,
  batchStandingLineOf,
  failedToStartLineOf,
  startEndedLineOf,
  startingLineOf,
  waitForRoomExpiredLineOf,
} from './the-lines-a-batch-turn-prints.ts';
export {
  type HandledBrief,
  type PlanOfABriefsFile,
  type PlannedBrief,
  type WrittenBrief,
  WRAPPER_ROUND_FRAME,
  frameOfAKind,
  planOfABriefsFile,
} from './a-briefs-file-becomes-prompts-and-batches.ts';
export {
  ARCSTATS_FILE,
  AT_ONCE,
  BYTES_PER_GIB,
  FAILED_AGENT_LINE,
  FILLING_PERIOD_SECONDS,
  FREE_GIB,
  GIB_FOR_A_START,
  QUEUE_FILE_NAME,
  READINGS_BEFORE_A_START,
  STARTED_FILE_NAME,
  START_SECONDS,
  basenameOfFolder,
  cacheTargetGibOf,
  clockTextOf,
  emptyQueueLineOf,
  memoryShortLineOf,
  queueLinesOf,
  queueTextWithoutLine,
  startedWaitingBriefLineOf,
  startsGoingLineOf,
  startingWaitingBriefLineOf,
  waitingBriefNotStartedLineOf,
} from './filling-each-place-of-a-waiting-queue.ts';
export {
  type PassPace,
  LAUNCHER_SECONDS,
  holdingLineOf,
  launcherEndedByItsOwnBoundLineOf,
  millisecondsBeforeTheNextPass,
  mostBatchesThisPass,
  notStartedLineOf,
  reasonInAFailedLauncher,
  startOneHeldBatch,
  startedHeldBatchLineOf,
  startingHeldBatchLineOf,
  withdrewEmptyHeldFileLineOf,
} from './a-pass-of-held-batches.ts';
export * from './index-of-the-resume-loop-of-cut-rounds.ts';
export {
  STARTED_BY_VARIABLE,
  StartedByItselfError,
  environmentForTheChild,
  refuseWhenStartedByItself,
} from './a-round-tool-that-starts-another.ts';
export {
  problemsOfTwoBriefsOnOneFile,
} from './two-briefs-that-name-one-file.ts';
export {
  CEILING_ROUNDS,
  CUT_LINE_AGE_SECONDS,
  CUT_TEXTS,
  CUT_WINDOW_SECONDS,
  type GateRequest,
  type ReadSummary,
  type RoundsRunning,
  cutByItsError,
  cutsInWindow,
  mayStartThisPass,
  resumeLoopIsActive,
  roundsRunningNow,
  summariesInWindow,
  waitingRoundsOf,
  whyLineOf,
} from './whether-a-held-batch-may-start-this-pass.ts';
export {
  BRIEF_BRANCH_TYPES,
  BRIEF_KINDS,
  BRIEF_KEYS,
  BRIEF_SIZED_AS_TEXTS,
  type Brief,
  type BriefBranchType,
  type BriefKind,
  branchTypeIn,
  kindIn,
  listOfNamesIn,
  sizedAsIn,
  textIn,
} from './values-a-brief-carries.ts';
export {
  type BriefRead,
  type BriefsFileRead,
  briefIn,
  briefsOfAFile,
} from './checks-of-a-file-of-briefs.ts';
export {
  bodyProblemsOf,
  briefNamedInALine,
  keysLineOf,
  valueLineOf,
} from './lines-a-refused-brief-gets.ts';
export {
  EMPTY_ANSWER_SENTENCE,
  type EndingOfARound,
  SummaryNotWholeError,
  didNotFinishLineOf,
  endingOfANewestRun,
  finishedLineOf,
  notWholeProblemOf,
} from './ending-of-a-rounds-newest-run.ts';
export {
  BatchFileError,
  batchEntriesOf,
  batchKeptLineOf,
  cutRoundsLineOf,
  longestWaitingFirst,
  RESUME_STEP_ROUNDS,
  RESUME_WINDOW_SECONDS,
  roundsKeptInBatch,
  roundsToStartAgain,
  waitedSecondsOfRounds,
  writeBatchFileWhole,
} from './how-many-cut-rounds-may-start-again.ts';
export {
  type WaitedItem,
  RoundBranchError,
  WAITED_KINDS,
  type WaitEnding,
  branchInPrompt,
  endedLineOf,
  itemsOf,
  keyOfItem,
  mergeAfterLogCallOf,
  mergeLogCallOf,
  mergeOfBranch,
  mergedAgainLineOf,
  mergedLineOf,
  nothingCameTrueLineOf,
  waitForTheRounds,
} from './rounds-that-merged.ts';
export {
  ROUND_STANDINGS,
  RoundStateUnreadableError,
  type RoundStandingNow,
  newestRunNumberOf,
  resumeBatchNameOf,
  resumeEntryOf,
  resumePromptOf,
  roundStandingNow,
} from './a-resume-of-one-ended-round.ts';
export {
  batchListNameOf,
  batchListPatternOf,
  batchListsCarrying,
  batchNameOfAList,
} from './name-of-a-batch-list.ts';
export {
  type RoundEntryRequest,
  entryOfARound,
} from './entry-of-a-rounds-batch-list.ts';
export {
  PLAIN_GIT_SENTENCE,
  ROUND_FRAME_NAMES,
  type RoundFrameName,
  RoundFrameError,
  frameTextOf,
  isRoundFrameName,
  type PromptRequest,
  promptFromFrame,
  scratchOfARound,
  sentencesMissingFrom,
  worktreeOfARound,
} from './frames-of-a-round.ts';
export {
  LABEL_REGEXP_TEXT,
  type LabelsRead,
  MachinePrefixUnreadableError,
  PREFIX_FIRST_LETTERS_IN_HABIT_ORDER,
  PROMPT_FILE_ENDING,
  type PrefixWalk,
  type PromptsRead,
  answerLineOf,
  firstFreePrefix,
  isAPrefix,
  isASeries,
  prefixesOfAPrompt,
  prefixesOfTheWalk,
  prefixesOfTreeLabels,
} from './the-next-free-machine-prefix.ts';
export {
  prefixesInTheRunsFolder,
  prefixesInTheTreeOfMain,
} from './the-reads-of-a-machine-prefix.ts';
export {
  wordCountOf,
  wordsInProse,
} from './words-of-a-text.ts';
