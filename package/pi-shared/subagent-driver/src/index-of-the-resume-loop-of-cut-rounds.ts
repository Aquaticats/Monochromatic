/**
 The library surface of the loop that starts the rounds a provider cut again and names the running rounds that fell silent: the
 lines a pass writes, the numbers the gate of held batches reads out of them, the batch list one name carries, and the steps of a
 pass.

 This was the session's scratch script `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.sh.txt` until it
 became commands of this package (`gh issue view 6893`). Its tests read what this file exports.

 @module
 */

export {
  type ResumeAnswer,
  type SilentRound,
  type SilentRounds,
  COMMAND_SECONDS,
  PASS_SECONDS,
  RUN_DEADLINE_SECONDS,
  SILENT_ROUND_SECONDS,
  SilentRoundUnreadableError,
  batchListUnreadableLineOf,
  batchNotStartedLineOf,
  cutLineOf,
  keepingNoneLineOf,
  nameASilentRound,
  resumeCommandSaidNothingLineOf,
  resumeAnswerOf,
  roundIsNamedIn,
  runningRoundNamesOf,
  silentRoundLineOf,
  silentRoundsFileTextOf,
  silentRoundsOf,
  uncountedBatchLineOf,
  whatAFailedCommandSaid,
} from './a-pass-of-the-resume-loop.ts';
export {
  type PassSettings,
  askTheResumeCommand,
  fetchOriginOfTheLoop,
  linesOf,
  startTheBatch,
} from './the-commands-a-pass-of-the-resume-loop-starts.ts';
export { nameTheSilentRounds, } from './the-silent-rounds-a-pass-of-the-resume-loop-names.ts';
export {
  onePassOfTheResumeLoop,
  startWhatThisPassMay,
} from './the-rounds-a-pass-of-the-resume-loop-starts.ts';
export {
  type BatchListOf,
  type RoundsInAList,
  batchFileOf,
  roundsInAList,
} from './the-batch-list-a-resume-names.ts';
