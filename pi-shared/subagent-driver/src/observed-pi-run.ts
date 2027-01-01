/**
 The shape of what one run has seen: the questions the watch, the record and the run's own naming of a call past the limit ask of
 Pi's events. Kept apart from the code that fills it, which is `observe-pi-events.ts`, so neither file carries the other's length.

 @module
 */

import type { CompactionAfterARefusal, } from './asking-a-session-to-go-on-after-a-refusal.ts';
import type {
  EventObservation,
  PiRecord,
  PiRetryGaveUp,
  RunFailure,
} from './driver-types.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';

/**
 What one run has seen.
 */
export type ObservedPiRun = {
  readonly isRunning: () => boolean;
  readonly settledCount: () => number;
  readonly turnCount: () => number;

  /**
   How many turns Pi started other than its own automatic retry attempts after a rate limit.
   */
  readonly turnsWithoutPiRetries: () => number;
  readonly lastAssistantText: () => string;

  /**
   The longest assistant text the run said since the last prompt the driver delivered, which is the report when a later short
   message answered a notice after it. It is empty until an assistant message that holds words ends.
   */
  readonly longestAssistantText: () => string;

  /**
   Whether the run's last assistant message said nothing, which no earlier message's text can answer: a run that answered with no
   words at the end may have words from earlier, and `lastAssistantText` would show them.
   */
  readonly lastAnswerWasEmpty: () => boolean;

  /**
   Whether the run's last assistant message ended in a tool call written out as text, which made no call: it is read from that
   message alone, so a later message that made a call or said a word answers it.
   */
  readonly lastAnswerEndedInACallWrittenAsText: () => boolean;

  readonly unrecoveredModelError: () => RunFailure;

  /**
   What Pi reported of its own automatic retry when it stopped retrying the error the run stands on, or that it said nothing of
   one.
   */
  readonly piRetryGaveUp: () => PiRetryGaveUp;

  /**
   What Pi reported of its own session, when that is why the run could not go on: a compaction that failed, or one still under
   way as the run ended.
   */
  readonly compactionProblem: () => RunFailure;

  /**
   What Pi reported of a compaction that finished after the refusal the run's standing model error names, or that none came.
   */
  readonly compactionAfterTheRefusal: () => CompactionAfterARefusal;
  readonly toolHistogram: () => Readonly<Record<string, number>>;
  readonly toolErrors: () => readonly PiRecord[];
  readonly dialogs: () => readonly PiRecord[];

  /**
   The calls Pi started and has not ended, oldest first, which is what a run's own naming of a call past the limit reads.
   */
  readonly openCalls: () => readonly OpenToolCall[];
  readonly observe: (observation: EventObservation,) => void;

  /**
   Counts a prompt Pi handled without starting a run, for which no `agent_settled` will come.
   */
  readonly countPromptHandled: () => void;
};
