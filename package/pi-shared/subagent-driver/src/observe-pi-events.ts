/**
 What a run's events change: the tools it started, the dialogs it was asked, the reply it ended on, and whether it is at work.

 @module
 */

import {
  type CompactionAfterARefusal,
  NO_COMPACTION_AFTER_A_REFUSAL,
} from './asking-a-session-to-go-on-after-a-refusal.ts';
import {
  FEED_PREVIEW_CHARACTERS,
  MODEL_ERROR_WITHOUT_TEXT,
  NO_PI_RETRY_GAVE_UP,
  NO_RUN_FAILURE,
} from './driver-constants.ts';
import type {
  EventObservation,
  PiRecord,
  PiRetryGaveUp,
  RunFailure,
} from './driver-types.ts';
import { preview, } from './previews-of-pi-messages.ts';
import {
  assistantMessageOf,
  isAssistantMessageEnd,
} from './read-assistant-message.ts';
import {
  isRecord,
  fieldsOf,
  textOf,
} from './read-pi-fields.ts';
import { startRunTallies, } from './run-tallies.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';

/**
 The events worth a feed line of their own detail: a compaction of the session, how it ended, Pi's own automatic retry and whether
 it ended in a reply or gave up, and the other waits a run makes a reader sit through.
 */
const NOTED_EVENT_TYPES: ReadonlySet<string> = new Set([
  'auto_retry_start',
  'auto_retry_end',
  'compaction_start',
  'compaction_end',
  'queue_update',
],);

/**
 What Pi reports of its own session, measured on the run's own clock rather than the epoch's.
 */
type CompactionInTheRun =
  | { readonly compacting: false }
    | {
      readonly compacting: true;

    /**
     Why Pi began the compaction, as `compaction_start` reports it.
     */
      readonly reason: string;

    /**
     How long the run had lasted when it saw the compaction begin.
     */
      readonly sinceMilliseconds: number;
    };

/**
 What one run has seen.
 */
export type ObservedPiRun = {
  readonly isRunning: () => boolean;
  readonly settledCount: () => number;
  readonly turnCount: () => number;
  readonly lastAssistantText: () => string;

  /**
   Whether the run's last assistant message said nothing, which no earlier message's text can answer: a run that answered with no
   words at the end may have words from earlier, and `lastAssistantText` would show them.
   */
  readonly lastAnswerWasEmpty: () => boolean;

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

/**
 Starts watching what Pi's events say about a run.

 @param note - where a feed line goes

 @param millisecondsSoFar - how long the run has lasted, for the records kept in the summary

 @param countModelError - told once for each assistant message that ended in an error, before anything recovers it

 @param noteAnswer - told for each assistant message that did not end in an error, which ends the error a run stood on

 @returns what the run has seen, and where its events go

 @example
 ```ts
 const observed = startObservingPiRun({ note, millisecondsSoFar: () => 0, countModelError: () => {}, noteAnswer: () => {}, },);
 ```
 */
export function startObservingPiRun({
  note,
  millisecondsSoFar,
  countModelError,
  noteAnswer,
}: {
  readonly note: (entry: PiRecord,) => void;
  readonly millisecondsSoFar: () => number;
  readonly countModelError: (problem: string,) => void;
  readonly noteAnswer: () => void
},): ObservedPiRun {
  /**
   What the run counts about its tools and dialogs.
   */
  const tallies = startRunTallies({
    note,
    millisecondsSoFar,
  },);
  /**
   What changes during the run.
   */
  const state: {
    running: boolean;
    settled: number;
    turns: number;
    lastAssistantText: string;

    /**
     Whether the last assistant message said nothing, which is what a run whose agent answered with no words ends as.
     */
    lastAnswerWasEmpty: boolean;

    /**
     The error of the last assistant message, which is a model error only if nothing after it succeeds.
     */
    pendingModelError?: string;

    /**
     What Pi reported when its own automatic retry stopped retrying the error the run stands on.
     */
    piRetryGaveUp?: PiRetryGaveUp;

    /**
     The error Pi settled on, which is why a run ends as a model error.
     */
    unrecoveredModelError?: string;

    /**
     What Pi reports of its own session, since what it said of the last compaction that failed.
     */
    compaction: CompactionInTheRun;

    /**
     What Pi said when its last compaction failed, which answers why a prompt was never taken.
     */
    compactionFailure?: string;

    /**
     Why Pi began the last compaction that finished after the assistant message the standing error names, and nothing when no
     compaction finished after it.
     */
    compactionAfterTheError?: { readonly reason: string };
  } = {
    running: false,
    settled: 0,
    turns: 0,
    lastAssistantText: '',
    lastAnswerWasEmpty: false,
    compaction: { compacting: false, },
  };

  /**
   Notes an assistant message, keeps its text, and remembers how it ended.

   @param event - `message_end` record
   */
  function observeMessageEnd(event: PiRecord,): void {
    if (!isAssistantMessageEnd(event,)) {
      return;
    }
    /**
     What the message says.
     */
    const message = assistantMessageOf(event,);
    if (message.text !== '') {
      state.lastAssistantText = message.text;
    }
    // The text kept above is the last message that held any, because a reader of the summary wants the run's last words; whether the
    // very last message held any words is asked apart from it, and it is what tells a run that answered with nothing.
    state.lastAnswerWasEmpty = (message.text === '');
    /**
     Whether the message ended in an error, which is a model error only when nothing after it recovers.
     */
    const endedInError = message.stop === 'error';
    if (endedInError) {
      state.pendingModelError = message.error === '' ? MODEL_ERROR_WITHOUT_TEXT : message.error;
      // A compaction that finished before this failure says nothing of a request built now: what the refusal is about is the
      // transcript it was asked with, and this failure is a new one.
      delete state.compactionAfterTheError;
      // A failure of its own supersedes what Pi said about the retry that answered the one before it, so a run that ends on
      // this failure names no retry of an earlier one.
      delete state.piRetryGaveUp;
      countModelError(state.pendingModelError,);
    }
    else {
      noteAnswer();
      delete state.pendingModelError;
      delete state.unrecoveredModelError;
      delete state.compactionAfterTheError;
      // A reply that succeeded answers the error Pi's own retry was retrying, so nothing is left of that retry either.
      delete state.piRetryGaveUp;
    }
    note({
      kind: 'assistant',
      stop: message.stop,
      text: preview({
        value: message.text,
        length: FEED_PREVIEW_CHARACTERS.assistantText,
      },),
      thinkingChars: message.thinkingChars,
      toolCalls: message.parts
        .filter(function isToolCall(part,) {
          return part.type === 'toolCall';
        },)
        .length,
      usage: {
        input: message.usage
          .input,
        output: message.usage
          .output,
        cost: fieldsOf(message.usage
          .cost,)
          .total,
      },
      error: message.error === '' ? null : message.error,
    },);
  }

  /**
   What each kind of event changes.
   */
  const eventHandlers: ReadonlyMap<string, (observation: EventObservation,) => void> = new Map<
    string,
    (observation: EventObservation,) => void
    >([
      [
        'agent_start',
        function onAgentStart(): void {
          state.running = true;
        },
      ],
      [
        'agent_settled',
        function onAgentSettled(): void {
          state.running = false;
          state.settled += 1;
          if (state.pendingModelError !== undefined) {
            state.unrecoveredModelError = state.pendingModelError;
          }
          note({
            kind: 'settled',
            n: state.settled,
          },);
        },
      ],
      [
        'turn_start',
        function onTurnStart(): void {
          state.turns += 1;
          note({
            kind: 'turn_start',
            n: state.turns,
          },);
        },
      ],
      [
        'tool_execution_start',
        function onToolStart({ event, }: { readonly event: PiRecord },): void {
          tallies.countToolStart(event,);
        },
      ],
      [
        'tool_execution_end',
        function onToolEnd({ event, }: EventObservation,): void {
          tallies.noteToolEnd(event,);
        },
      ],
      [
        'message_end',
        function onMessageEnd({ event, }: EventObservation,): void {
          observeMessageEnd(event,);
        },
      ],
      [
        'extension_ui_request',
        function onInterfaceRequest(observation: EventObservation,): void {
          tallies.declineDialog(observation,);
        },
      ],
      [
        'auto_retry_end',
        function onAutoRetryEnd({ event, }: EventObservation,): void {
          if (event.success === true) {
            // Pi's retry ended in a reply that worked, and the reply itself is what clears the error it answered.
            return;
          }
          /**
           How many attempts Pi's retry made at the error, which only its own event knows.
           */
          const attempts = ((typeof event.attempt) === 'number') ? event.attempt : 0;
          /**
           What Pi said when it stopped, which is the error's own text unless Pi named none there.
           */
          const said = textOf(event.finalError,);
          state.piRetryGaveUp = {
            gaveUp: true,
            attempts,
            problem: (said === '') ? (state.pendingModelError ?? MODEL_ERROR_WITHOUT_TEXT) : said,
          };
        },
      ],
      [
        'compaction_start',
        function onCompactionStart({ event, }: EventObservation,): void {
          state.compaction = {
            compacting: true,
            reason: textOf(event.reason,),
            sinceMilliseconds: millisecondsSoFar(),
          };
          // The compaction that matters to a refusal is the one that finished after it, so a start of another one leaves nothing
          // of the compaction before it standing.
          delete state.compactionAfterTheError;
        },
      ],
      [
        'compaction_end',
        function onCompactionEnd({ event, }: EventObservation,): void {
          state.compaction = { compacting: false, };
          /**
           What Pi said of the failure, which is empty for a compaction that worked.
           */
          const message = textOf(event.errorMessage,);
          if (message !== '') {
            state.compactionFailure = message;
            return;
          }
          if (event.aborted === true) {
            state.compactionFailure = 'Pi aborted the compaction';
            return;
          }
          // A compaction that finished carries the result Pi summarised the session into, and it is the one thing that makes a
          // request built now smaller than the one a refusal for size turned away. A failure leaves `result` off and names its
          // `errorMessage` instead, and both are read above.
          if (isRecord(event.result,) && (state.pendingModelError !== undefined)) {
            state.compactionAfterTheError = { reason: textOf(event.reason,), };
          }
        },
      ],
    ],);

  /**
   Notes what an event says, and hands it to whatever it changes.

   @param observation - the event and how to decline a dialog
   */
  function observe(observation: EventObservation,): void {
    /**
     The kind of event.
     */
    const type = textOf(observation.event
      .type,);
    if (NOTED_EVENT_TYPES.has(type,)) {
      note({
        kind: type,
        detail: preview({
          value: observation.event,
          length: FEED_PREVIEW_CHARACTERS.eventDetail,
        },),
      },);
    }
    eventHandlers.get(type,)?.(observation,);
  }

  return {
    isRunning: function isRunning(): boolean {
      return state.running;
    },
    settledCount: function settledCount(): number {
      return state.settled;
    },
    turnCount: function turnCount(): number {
      return state.turns;
    },
    lastAssistantText: function lastAssistantText(): string {
      return state.lastAssistantText;
    },
    lastAnswerWasEmpty: function lastAnswerWasEmpty(): boolean {
      return state.lastAnswerWasEmpty;
    },
    unrecoveredModelError: function unrecoveredModelError(): RunFailure {
      return (state.unrecoveredModelError === undefined) ? NO_RUN_FAILURE : {
        failed: true,
        problem: state.unrecoveredModelError,
      };
    },
    piRetryGaveUp: function piRetryGaveUp(): PiRetryGaveUp {
      return state.piRetryGaveUp ?? NO_PI_RETRY_GAVE_UP;
    },
    compactionProblem: function compactionProblem(): RunFailure {
      /**
       The compaction under way, or the fact that there is none.
       */
      const { compaction } = state;
      if (compaction.compacting) {
        return {
          failed: true,
          problem: `Pi was still compacting (${compaction.reason}) after ${String(millisecondsSoFar() - compaction.sinceMilliseconds,)} ms`,
        };
      }
      /**
       What Pi said when its last compaction failed, if one did.
       */
      const { compactionFailure } = state;
      return (compactionFailure === undefined) ? NO_RUN_FAILURE : {
        failed: true,
        problem: compactionFailure,
      };
    },
    compactionAfterTheRefusal: function compactionAfterTheRefusal(): CompactionAfterARefusal {
      /**
       Why Pi began the compaction that finished after the standing refusal, when one did.
       */
      const { compactionAfterTheError } = state;
      return (compactionAfterTheError === undefined) ? NO_COMPACTION_AFTER_A_REFUSAL : {
        compacted: true,
        reason: compactionAfterTheError.reason,
      };
    },
    toolHistogram: tallies.toolHistogram,
    toolErrors: tallies.toolErrors,
    dialogs: tallies.dialogs,
    openCalls: tallies.openCalls,
    observe,
    countPromptHandled: function countPromptHandled(): void {
      state.settled += 1;
    },
  };
}
