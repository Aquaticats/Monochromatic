/**
 The last stretch of a run: the steering message that tells the run how many minutes are left and what to do, and the report
 reserve that cuts a call still open and asks for the report.

 A run whose wall clock never reaches these points hears and notices nothing: a run that is quick, or one watched with no wall
 clock, sends no message and writes no summary field.

 @module
 */

import {
  FEED_PREVIEW_CHARACTERS,
  MILLISECONDS_PER_SECOND,
} from './driver-constants.ts';
import type { CutCall, } from './driver-types.ts';
import {
  lastStretchSecondsForWallClock,
  reportReserveSecondsForWallClock,
} from './last-stretch-constants.ts';
import { MILLISECONDS_PER_MINUTE, } from './overdue-constants.ts';
import {
  outcomeTextOf,
  takenByPi,
} from './pi-answer-outcome.ts';
import { preview, } from './previews-of-pi-messages.ts';
import type { WatchRequest, } from './watch-request.ts';

/**
 What the last-stretch steering message says: how many minutes are left of the wall clock, and what the run must do before it
 ends.
 *
 * @param minutesLeft - the minutes of wall clock left, at least one
 *
 * @returns the message the run is steered with
 *
 * @example
 * ```ts
 * const message = lastStretchMessageOf({ minutesLeft: 25, });
 * ```
 */
export function lastStretchMessageOf({ minutesLeft, }: { readonly minutesLeft: number },): string {
  /**
   The phrase for the time left, singular for one minute.
   */
  const timeLeft = (minutesLeft === 1) ? '1 minute is' : `${String(minutesLeft,)} minutes are`;
  return `About ${timeLeft} left of this run's wall clock. Commit what you have and say in the message what is unfinished, start nothing long any more, end every rented machine you started and check that it is gone, and write your report as your last message.`;
}

/**
 What the prompt after the report reserve cut says: that the call was cut, what it was, and that the report is now the only
 thing to write.
 *
 * @param calls - the calls the report reserve cut
 *
 * @returns the message asking for the report
 *
 * @example
 * ```ts
 * const message = reportAfterCutMessageOf({ calls: [{ tool: 'bash', argumentsPreview: '', openMilliseconds: 1, },], });
 * ```
 */
export function reportAfterCutMessageOf({ calls, }: { readonly calls: readonly CutCall[] },): string {
  /**
   Each cut call as the prompt names it: the tool and the command or arguments it ran.
   */
  const cut = calls.map(function describe(call,) {
    /**
     What the call ran, whole when it named a command and otherwise its arguments preview.
     */
    const what = call.command ?? call.argumentsPreview;
    return (what === '')
      ? `${call.tool} (no arguments recorded)`
      : `${call.tool} (${what})`;
  },)
    .join('; ',);
  return `The report reserve was reached, so the tool call that was still open was cut: ${cut}. Write your report now as your last message, starting nothing long and making no tool call.`;
}

/**
 What the watch of one run's last stretch does on every look.
 */
export type LastStretchWatch = {
  readonly look: () => Promise<void>;
};

/**
 Starts the last-stretch watch of one run.

 The two moments are fixed when the watch starts: the steering message at `lastStretchSeconds` before the wall clock, and the
 report reserve at `reportReserveSeconds` before it. A wall clock whose moment is already past at the watch's start, as a quick
 run's is and an absent one's is for ever, is left alone: the watch notices nothing.

 @param watch - the watch of the run

 @returns the last-stretch watch, which the watch loop asks on every tick

 @example
 ```ts
 const lastStretch = startLastStretchWatch({ watch, });
 ```
 */
export function startLastStretchWatch({ watch, }: { readonly watch: WatchRequest },): LastStretchWatch {
  /**
   When the watch started, so a moment already past belongs to a run too quick to notice anything.
   */
  const watchStartedAt = Date.now();
  /**
   The wall clock's deadline, which is infinite for a run with none, and the options this watch reads.
   */
  const {
    deadline: wallDeadline,
    options: {
      lastStretchSeconds: namedLastStretchSeconds,
      reportReserveSeconds: namedReportReserveSeconds,
      wallSeconds,
    },
  } = watch;
  /**
   Seconds before the wall clock the steering message goes.
   */
  const lastStretchSeconds = namedLastStretchSeconds ?? lastStretchSecondsForWallClock({ wallSeconds, },);
  /**
   Seconds before the wall clock the report reserve keeps for the report.
   */
  const reportReserveSeconds = namedReportReserveSeconds ?? reportReserveSecondsForWallClock({ wallSeconds, },);
  /**
   When the steering message is due, or no moment at all for a run whose wall clock cannot reach it.
   */
  const lastStretchAt = (Number.isFinite(wallDeadline,)
    && ((wallDeadline - (lastStretchSeconds * MILLISECONDS_PER_SECOND)) > watchStartedAt))
    ? wallDeadline - (lastStretchSeconds * MILLISECONDS_PER_SECOND)
    : undefined;
  /**
   When the report reserve is due, or no moment at all for a run whose wall clock cannot reach it.
   */
  const reportReserveAt = ((lastStretchAt !== undefined)
    && ((wallDeadline - (reportReserveSeconds * MILLISECONDS_PER_SECOND)) > watchStartedAt))
    ? wallDeadline - (reportReserveSeconds * MILLISECONDS_PER_SECOND)
    : undefined;
  /**
   What the watch has already done, so neither moment fires twice.
   */
  const done: {
    steered: boolean;
    consideredCut: boolean;
  } = {
    steered: false,
    consideredCut: false,
  };

  /**
   Sends the last-stretch steering message once.
   */
  async function steer(): Promise<void> {
    done.steered = true;
    watch.record
      .noteLastStretchBegan();
    /**
     How many minutes the run has left of its wall clock, never less than one.
     */
    const minutesLeft = Math.max(
      1,
      Math.ceil(millisecondsLeftAt(wallDeadline,) / MILLISECONDS_PER_MINUTE),
    );
    /**
     The message the run is steered with.
     */
    const message = lastStretchMessageOf({ minutesLeft, },);
    /**
     What Pi answered.
     */
    const answer = await watch.connection
      .send({
        command: {
          type: 'prompt',
          message,
          streamingBehavior: 'steer',
        },
        deadline: wallDeadline,
      },);
    watch.record
      .note({
        kind: 'last_stretch',
        minutesLeft,
        success: takenByPi(answer,),
        error: outcomeTextOf(answer,),
        preview: preview({
          value: message,
          length: FEED_PREVIEW_CHARACTERS.inboxMessage,
        },),
      },);
  }

  /**
   Cuts the calls still open once the report reserve is reached and asks for the report: Pi's own `abort`, then the prompt that
   says what was cut.
   */
  async function cutAndAskForTheReport(): Promise<void> {
    done.consideredCut = true;
    /**
     The calls Pi still holds open, oldest first.
     */
    const open = watch.record
      .openCalls();
    if (open.length === 0) {
      return;
    }
    /**
     How long the run has lasted now, on the record's own clock.
     */
    const elapsed = watch.record
      .millisecondsSoFar();
    /**
     What the summary carries of the cut calls.
     */
    const calls: readonly CutCall[] = open.map(function cutCallOf(call,) {
      return {
        tool: call.tool,
        ...(call.toolCallId === undefined ? {} : { toolCallId: call.toolCallId, }),
        ...(call.command === undefined ? {} : { command: call.command, }),
        argumentsPreview: call.argumentsPreview,
        openMilliseconds: Math.max(
          0,
          elapsed - call.startedMilliseconds,
        ),
      };
    },);
    watch.record
      .noteCallsCut(calls,);
    watch.record
      .note({
        kind: 'call_cut',
        calls,
      },);
    /**
     Pi's answer to the abort, which ends the call before the report is asked for.
     */
    const aborted = await watch.connection
      .send({
        command: { type: 'abort', },
        deadline: wallDeadline,
      },);
    watch.record
      .note({
        kind: 'call_cut_abort',
        success: takenByPi(aborted,),
        error: outcomeTextOf(aborted,),
      },);
    /**
     The message asking for the report after the cut.
     */
    const message = reportAfterCutMessageOf({ calls, },);
    /**
     What Pi answered.
     */
    const answer = await watch.connection
      .send({
        command: {
          type: 'prompt',
          message,
          streamingBehavior: 'steer',
        },
        deadline: wallDeadline,
      },);
    watch.record
      .note({
        kind: 'report_after_cut',
        success: takenByPi(answer,),
        error: outcomeTextOf(answer,),
        preview: preview({
          value: message,
          length: FEED_PREVIEW_CHARACTERS.inboxMessage,
        },),
      },);
  }

  /**
   Does whatever this look is due: the steering message at the last stretch, then the cut at the report reserve.
   */
  async function look(): Promise<void> {
    /**
     Whether this look reached the report reserve.
     */
    const atReportReserve = (reportReserveAt !== undefined) && (Date.now() >= reportReserveAt);
    /**
     Whether this look reached the last stretch, or is at the report reserve with the steering message still owing.
     */
    const atLastStretch = ((lastStretchAt !== undefined) && (Date.now() >= lastStretchAt)) || atReportReserve;
    if ((!done.steered) && atLastStretch) {
      await steer();
    }
    if ((!done.consideredCut) && atReportReserve) {
      await cutAndAskForTheReport();
    }
  }

  return { look, };
}

/**
 How much time is left before a deadline, zero once it is past and zero for a wall clock that never ends.

 @param deadline - when the run must be over, in milliseconds since the epoch

 @returns the milliseconds left

 @example
 ```ts
 const left = millisecondsLeftAt(Date.now() + 500,);
 ```
 */
function millisecondsLeftAt(deadline: number,): number {
  if (!Number.isFinite(deadline,)) {
    return 0;
  }
  return Math.max(
    0,
    deadline - Date.now(),
  );
}
