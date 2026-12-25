/**
 What the driver knows about a run: the feed it writes as events arrive, and the counts that decide when the run is over.

 @module
 */

import type {
  AskToGoOn,
  CutCall,
  EndedCommand,
  EventObservation,
  PiRecord,
  RecordOfPiRun,
  RetryTaken,
  RunEnding,
  RunFailure,
  RunSummary,
} from './driver-types.ts';
import {
  assistantMessageOf,
  isAssistantMessageEnd,
} from './read-assistant-message.ts';
import {
  FEED_PREVIEW_CHARACTERS,
} from './driver-constants.ts';
import {
  MASKING_NOTHING,
  type TextMasking,
} from './secret-value-masking.ts';
import {
  type Feed,
  startFeed,
} from './feed-of-a-run.ts';
import {
  startObservingPiRun,
} from './observe-pi-events.ts';
import type { ObservedPiRun, } from './observed-pi-run.ts';
import { preview, } from './previews-of-pi-messages.ts';
import {
  modelErrorOf,
  piRetryOf,
} from './model-error-fields-of-a-summary.ts';
import {
  isRateLimit,
  kindOfModelError,
} from './retries-of-a-model-error.ts';

/**
 What Pi reported of a compaction, when that is why the run could not go on, as the summary carries it.

 @param run - what the run's events said

 @returns the summary's field, or nothing when Pi reported nothing of a compaction it could not finish
 */
function compactionProblemOf(run: ObservedPiRun,): { readonly compactionProblem?: string } {
  /**
   What Pi said of the compaction the run ended on, if any.
   */
  const failure = run.compactionProblem();
  return failure.failed ? { compactionProblem: failure.problem, } : {};
}

/**
 The longest assistant text as the summary carries it, when a later message replaced a longer one as the last.

 @param run - what the run's events said

 @returns the summary's field, or nothing when the longest text is the last message or there is none

 @example
 ```ts
 const field = longestAssistantTextOf(run,);
 ```
 */
function longestAssistantTextOf(run: ObservedPiRun,): { readonly longestAssistantText?: string } {
  /**
   The longest assistant text the run said since the last prompt the driver delivered.
   */
  const longest = run.longestAssistantText();
  /**
   The last assistant text the run said.
   */
  const last = run.lastAssistantText();
  return ((longest !== '') && (longest !== last)) ? { longestAssistantText: longest, } : {};
}

/**
 The feed's failure as the summary carries it, when the feed could not be written.

 @param runFeed - the run's feed

 @returns the summary's field, or nothing
 */
function feedProblemOf(runFeed: Feed,): { readonly feedProblem?: string } {
  /**
   What the feed ended with.
   */
  const failure = runFeed.problem();
  return failure.failed ? { feedProblem: failure.problem, } : {};
}

/**
 The asks to go on after a refusal for size, as the summary carries them, or nothing when the run asked its session to go on for
 no refusal.

 @param asks - the asks the run made, in the order they happened

 @returns the summary's field, or nothing

 @example
 ```ts
 const field = asksToGoOnOf([{ problem: '400 "Context limit exceeded"', compactionReason: 'threshold', },],);
 ```
 */
function asksToGoOnOf(asks: readonly AskToGoOn[],): { readonly asksToGoOn?: readonly AskToGoOn[] } {
  return (asks.length === 0) ? {} : { asksToGoOn: asks, };
}

/**
 Why a run that asked its session to go on after a refusal for size ended on that same refusal, in words that name the refusal and
 the compaction, or nothing when no ask explains the end.

 A refusal that stands after the driver asked the session to go on is the refusal that going-on answered, word for word: a reply
 that succeeded would have cleared it. So the last ask explains the end whenever the failure the run stands on is that ask's own, and
 a run ended by the stop file or its wall clock says the same, because the refusal still stood then.

 @param asks - the asks the run made, in the order they happened

 @param failure - the model error the run stands on, when it stands on one

 @returns the summary's field, or nothing
 */
function askToGoOnProblemOf({
  asks,
  failure,
}: {
  readonly asks: readonly AskToGoOn[];
  readonly failure: RunFailure
},): { readonly askToGoOnProblem?: string } {
  /**
   The ask the refusal standing now answered, when one did.
   */
  const last = asks.at(-1,);
  if ((last === undefined) || (!failure.failed)) {
    return {};
  }
  if (failure.problem !== last.problem) {
    return {};
  }
  return {
    askToGoOnProblem: `the model refused the attempt for the size of its request (${last.problem}), Pi compacted the transcript after that (${last.compactionReason}), the driver asked the session to go on, and the refusal stood when the run ended`,
  };
}

/**
 What starting the record of a run needs.
 */
export type RecordOfPiRunRequest = {
  /**
   File that receives one JSON line per noted event.
   */
  readonly feedFile: string;

  /**
   Where the record reads the time. A test gives its own, so a silence is measured instead of waited for.
   */
  readonly now?: () => number;

  /**
   The masking every feed line goes through, which is one boundary for every record a run writes: a tool's arguments, a tool's
   result, an inbox preview, a problem, and Pi's own event detail all pass it.

   The field has no default: a caller that writes a run's feed has to say what masks it, so a line nobody thought about cannot be
   written as it came. A caller that holds no values passes {@link MASKING_NOTHING} and says so.
   */
  readonly mask: TextMasking;
};

/**
 Starts the record of a run.

 @param feedFile - file that receives one JSON line per noted event

 @param now - where the record reads the time

 @param mask - the masking every feed line goes through

 @returns the record

 @example
 ```ts
 const record = startRecordOfPiRun({ feedFile: 'feed.jsonl', },);
 ```
 */
export function startRecordOfPiRun({
  feedFile,
  now = Date.now,
  mask,
}: RecordOfPiRunRequest,): RecordOfPiRun {
  /**
   When the run started.
   */
  const startedAt = now();
  /**
   The run's feed, which also counts as activity.
   */
  const feed = startFeed({
    feedFile,
    startedAt,
    now,
  },);
  /**
   What changes about the driver's own part of the run.
   */
  const state: {
    driverError?: string;

    /**
     What the driver failed to read when it asked what the run left running.
     */
    workProblem?: string;

    /**
     How many attempts after a model error the run made.
     */
    retries: number;

    /**
     How many attempts the run made at the error it now stands on, which a reply that succeeded ends.
     */
    retriesSinceAnswer: number;

    /**
     How many assistant messages have replied without an error.
     */
    answers: number;

    /**
     The asks to go on after a refusal for size the run made, in the order they happened.
     */
    asksToGoOn: AskToGoOn[];

    /**
     The commands the driver ended for writing no byte past the idle limit, in the order they were ended.
     */
    endedCommands: EndedCommand[];

    /**
     How many times the run was sent the line that asks for a call written as text to be made again as a call.
     */
    callContinuations: number;

    /**
     How many model errors named a rate limit or a quota.
     */
    rateLimitErrors: number;

    /**
     Whether Pi took the run's first prompt, which is where work may begin.
     */
    tookPrompt: boolean;

    /**
     How long the run had lasted when its last-stretch steering message went, or nothing before it went.
     */
    lastStretchBeganMilliseconds?: number;

    /**
     The calls the report reserve cut for a report, or nothing when none was cut.
     */
    cutCalls?: readonly CutCall[];

    /**
     Whether the run is waiting for the report after the cut, so an assistant message that says words is the report.
     */
    awaitingReportAfterCut: boolean;

    /**
     Whether an assistant message that said words came after the report reserve cut the calls still open.
     */
    reportedAfterCut: boolean;
  } = {
    retries: 0,
    retriesSinceAnswer: 0,
    answers: 0,
    asksToGoOn: [],
    endedCommands: [],
    callContinuations: 0,
    rateLimitErrors: 0,
    tookPrompt: false,
    awaitingReportAfterCut: false,
    reportedAfterCut: false,
  };

  /**
   When something was last heard or noted.
   */
  const activity: { at: number } = { at: startedAt };

  /**
   How long the run has lasted, for the records the summary keeps.

   @returns milliseconds since it started
   */
  function millisecondsSoFar(): number {
    return now() - startedAt;
  }

  /**
   Writes one feed line, which also counts as activity.

   @param entry - fields of the line
   */
  function note(entry: PiRecord,): void {
    activity.at = now();
    // One boundary for every line: the entry is masked as the data it serialises to, so a field nobody thought of, a key, and a
    // method an object carries are all covered by the same answer.
    /**
     The entry as data, or why it could not be masked.
     */
    const masked = mask.maskData(entry,);
    feed.note(
      ('value' in masked)
        // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the line's own fields are what the round trip proved.
        ? masked.value as PiRecord
        : {
          kind: 'withheld',
          cause: masked.cause,
        },
    );
  }

  /**
   What the run's events say about it.
   */
  const observed = startObservingPiRun({
    note,
    millisecondsSoFar,
    countModelError: function countModelError(problem,) {
      if (isRateLimit(kindOfModelError(problem,),)) {
        state.rateLimitErrors += 1;
      }
    },
    noteAnswer: function noteAnswer() {
      state.answers += 1;
      state.retriesSinceAnswer = 0;
    },
  },);

  return {
    isRunning: observed.isRunning,
    settledCount: observed.settledCount,
    turnCount: observed.turnCount,
    lastAnswerWasEmpty: observed.lastAnswerWasEmpty,
    lastAnswerEndedInACallWrittenAsText: observed.lastAnswerEndedInACallWrittenAsText,
    continuationsAfterACallWrittenAsText: function continuationsAfterACallWrittenAsText(): number {
      return state.callContinuations;
    },
    countContinuationAfterACallWrittenAsText: function countContinuationAfterACallWrittenAsText(): void {
      state.callContinuations += 1;
    },
    millisecondsSoFar,
    noteLastStretchBegan: function noteLastStretchBegan(): void {
      state.lastStretchBeganMilliseconds = millisecondsSoFar();
    },
    noteCallsCut: function noteCallsCut(calls,): void {
      state.cutCalls = calls;
      state.awaitingReportAfterCut = true;
      state.reportedAfterCut = false;
    },
    reportAfterCallCut: function reportAfterCallCut(): boolean {
      return state.reportedAfterCut;
    },
    openCalls: observed.openCalls,
    silentMilliseconds: function silentMilliseconds(): number {
      return now() - activity.at;
    },
    note,
    countHandledPrompt: observed.countPromptHandled,
    countPromptTaken: function countPromptTaken(): void {
      state.tookPrompt = true;
    },
    promptTaken: function promptTaken(): boolean {
      return state.tookPrompt;
    },
    feedProblem: feed.problem,
    unrecoveredModelError: observed.unrecoveredModelError,
    retriesTaken: function retriesTaken(): number {
      return state.retries;
    },
    asksToGoOnTaken: function asksToGoOnTaken(): number {
      /**
       The asks this run made, in the order they happened.
       */
      const { asksToGoOn, } = state;
      return asksToGoOn.length;
    },
    compactionAfterTheRefusal: observed.compactionAfterTheRefusal,
    answersTaken: function answersTaken(): number {
      return state.answers;
    },
    countRetry: function countRetry(retry: RetryTaken,): void {
      state.retries += 1;
      // A reply that arrived while this attempt's command was being answered belongs to this attempt, so the attempt is
      // credited to the failures before it rather than to the ones after it.
      if (state.answers === retry.answersBefore) {
        state.retriesSinceAnswer += 1;
      }
      /**
       What Pi reported of the compaction this attempt answers with, when this attempt is the ask that follows one.
       */
      const { compactionAfterTheRefusal, } = retry;
      /**
       The asks this run made before this attempt, in the order they happened.
       */
      const { asksToGoOn, } = state;
      // An attempt the run made because Pi compacted the transcript after the refusal is the ask the summary counts apart from
      // the waits: it answers nothing new, and a reader of the run wants to know it happened.
      if (compactionAfterTheRefusal !== undefined) {
        asksToGoOn.push({
          problem: retry.problem,
          compactionReason: compactionAfterTheRefusal.reason,
        },);
      }
      note({
        kind: 'retry',
        attempt: retry.attempt,
        of: retry.of,
        delayMilliseconds: retry.delayMilliseconds,
        errorKind: retry.kind,
        error: preview({
          value: retry.problem,
          length: FEED_PREVIEW_CHARACTERS.modelError,
        },),
        ...(compactionAfterTheRefusal === undefined
          ? {}
          : { compactionAfterTheRefusal: compactionAfterTheRefusal.reason, }),
      },);
    },
    noteDriverFailure: function noteDriverFailure(failure,): void {
      state.driverError = failure;
      note({
        kind: 'driver-failed',
        failure,
      },);
    },
    noteEndedCommand: function noteEndedCommand(ended,): void {
      state.endedCommands
        .push(ended,);
      note({
        kind: 'ended-command',
        ...ended,
      },);
    },
    noteWorkProblem: function noteWorkProblem(failure,): void {
      state.workProblem = failure;
      note({
        kind: 'work-unreadable',
        failure,
      },);
    },
    observe: function observe(observation,): void {
      activity.at = now();
      observed.observe(observation,);
      if (state.awaitingReportAfterCut && isAssistantMessageEnd(observation.event,)) {
        /**
         What the assistant message said.
         */
        const { text, } = assistantMessageOf(observation.event,);
        if (text !== '') {
          state.reportedAfterCut = true;
          state.awaitingReportAfterCut = false;
        }
      }
    },
    summarize: function summarize({
      endReason,
      piExit,
      piHasExited,
      sessionStats,
      piStartAttempts,
      piStartFailures,
      piStartStoppedBy,
      sessionAtRest,
      startThatEndedWithoutARun,
      endedUnits,
    }: RunEnding,): RunSummary {
      return {
        endReason,
        ...(piHasExited ? { piExit, } : {}),
        totalMilliseconds: now() - startedAt,
        turns: observed.turnCount(),
        settled: observed.settledCount(),
        toolHistogram: observed.toolHistogram(),
        toolErrors: observed.toolErrors(),
        dialogs: observed.dialogs(),
        sessionStats,
        lastAssistantText: observed.lastAssistantText(),
        ...longestAssistantTextOf(observed,),
        retries: state.retries,
        rateLimitErrors: state.rateLimitErrors,
        ...asksToGoOnOf(state.asksToGoOn,),
        ...(state.endedCommands
          .length
          === 0
          ? {}
          : { endedCommands: state.endedCommands, }),
        ...((endedUnits === undefined) || (endedUnits.length === 0) ? {} : { endedUnits, }),
        ...((state.lastStretchBeganMilliseconds === undefined)
          ? {}
          : {
            lastStretch: {
              beganMilliseconds: state.lastStretchBeganMilliseconds,
              ...((state.cutCalls === undefined) ? {} : { cutCalls: state.cutCalls, }),
            },
          }),
        ...((state.cutCalls === undefined) ? {} : { reportAfterCallCut: state.reportedAfterCut, }),
        ...askToGoOnProblemOf({
          asks: state.asksToGoOn,
          failure: observed.unrecoveredModelError(),
        },),
        piStartAttempts: piStartAttempts ?? 1,
        ...(piStartFailures === undefined ? {} : { piStartFailures, }),
        ...(piStartStoppedBy === undefined ? {} : { piStartStoppedBy, }),
        ...(sessionAtRest === undefined ? {} : { sessionAtRest, }),
        ...(startThatEndedWithoutARun === undefined ? {} : { startThatEndedWithoutARun, }),
        ...modelErrorOf({
          run: observed,
          retries: state.retriesSinceAnswer,
        },),
        ...piRetryOf(observed,),
        ...feedProblemOf(feed,),
        ...(state.driverError === undefined ? {} : { driverError: state.driverError, }),
        ...(state.workProblem === undefined ? {} : { workProblem: state.workProblem, }),
        ...compactionProblemOf(observed,),
      };
    },
    close: feed.close,
  };
}
