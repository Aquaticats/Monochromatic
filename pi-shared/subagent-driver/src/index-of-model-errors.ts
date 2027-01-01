/**
 What a model error is, and what the driver does about one: the kinds a failure's text names, the waits and prompts an attempt
 carries, and the one kind the run's own events decide.

 Kept in a file of its own so the package's export list stays within the line budget a file is allowed.

 @module
 */

export {
  type AskToGoOnAfterARefusal,
  askToGoOnAfterARefusal,
  type CompactionAfterARefusal,
  NO_COMPACTION_AFTER_A_REFUSAL,
  promptThatSendsTheSessionOn,
} from './asking-a-session-to-go-on-after-a-refusal.ts';
export {
  continuationPromptOf,
  driverRetries,
  isRateLimit,
  kindOfModelError,
  type ModelErrorKind,
  retryDelayMilliseconds,
  type WaitAskedByProvider,
  waitAskedByProvider,
} from './retries-of-a-model-error.ts';
