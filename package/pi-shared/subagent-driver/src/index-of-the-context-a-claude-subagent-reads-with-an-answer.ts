/**
 The library surface of counting the context a Claude subagent reads with each answer, kept in a file of its own so the package's
 index stays within the line budget a file is allowed.

 The command is `report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer.ts`, which reports one line per transcript
 and waits, bounded, for a mark its caller names. Nothing here is a reader of Pi's own records: a Pi run's feed, summary and turns
 are read by `index-of-reading-a-run.ts`.

 @module
 */

export {
  type AnswerOfATranscript,
  type AnswersOfATranscript,
  FIELDS_OF_THE_CONTEXT_AN_ANSWER_READS,
  type RowOfATranscript,
  TranscriptUnreadableError,
  answersOfTranscript,
  readTokensOf,
  rowInLine,
} from './a-claude-transcript-read-as-the-answers-it-holds.ts';
export {
  type ContextReadWithAnAnswer,
  TRANSCRIPT_NAME_CHARACTERS,
  contextReadIn,
  millionsShownOf,
  nameShownOf,
  thousandsShownOf,
} from './the-context-a-claude-subagent-reads-with-an-answer.ts';
export {
  nonePassedTheMarkLineOf,
  pastTheMarkLineOf,
  transcriptLineOf,
} from './the-lines-a-transcript-reading-prints.ts';
export {
  type MarkWaitEnding,
  waitForATranscriptToPassItsMark,
} from './waiting-for-a-transcript-to-pass-a-mark.ts';
