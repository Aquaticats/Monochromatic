/**
 The library surface of resuming every round a provider error ended: the rule that says which rounds those are, what a pass reads out
 of the runs folder and out of git, the prompt it writes, and the lines the command prints. Kept in a file of its own because the list
 of the tools that start, hold and wait for rounds had come to the line budget a file is allowed.

 @module
 */

export {
  ENDS_LEFT_FOR_A_PERSON,
  ERROR_TEXT_CHARACTERS,
  PROVIDER_ERROR_KINDS,
  PROVIDER_ERROR_TEXTS,
  PROVIDER_ERROR_WINDOW_SECONDS,
  type ProviderErrorKind,
  QUOTED_ERROR_CHARACTERS,
  batchLineOf,
  endedByAPoolCut,
  leftForAPerson,
  leftForAPersonLineOf,
  mergedAlreadyLineOf,
  noBatchEntryLineOf,
  noWorktreeLineOf,
  nothingToResumeLineOf,
  providerErrorKindOf,
  resumesLineOf,
  stateUnreadableLineOf,
  whyOf,
} from './a-provider-error-that-ends-a-round.ts';
export {
  type NewestRun,
  type SummaryEnding,
  newestRunsIn,
  ownEntriesIn,
  runOf,
  summaryEndingIn,
} from './a-runs-folder-read-for-a-resume.ts';
export {
  type LocalMoment,
  localMomentOf,
  resumeAfterAProviderErrorPromptOf,
} from './a-resume-prompt-for-a-provider-ended-round.ts';
export {
  type ProviderErrorResumesRequest,
  resumesOfProviderErrors,
} from './the-rounds-a-provider-error-ended.ts';
export {
  type RoundWork,
  type RoundWorkRequest,
  mergedWithNothingSince,
  whereTheWorkStands,
} from './where-a-rounds-work-stands.ts';
