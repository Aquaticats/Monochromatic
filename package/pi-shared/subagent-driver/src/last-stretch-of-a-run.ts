/**
 The last stretch of a run: the wall-clock and turn-cap steering messages that tell the run what is left and what to do, and the
 report reserve that cuts a call still open and asks for the report from the reserve on. What the turn cap does when it is reached
 is in `report-at-the-turn-cap.ts`.

 A run whose wall clock never reaches these points and stays far below its turn cap hears and notices nothing: a run that is
 quick, or one watched with no wall clock and a high cap, sends no message and writes no summary field.

 @module
 */

import {
  FEED_PREVIEW_CHARACTERS,
  MILLISECONDS_PER_SECOND,
} from './driver-constants.ts';
import type { CutCall, } from './driver-types.ts';
import {
  abortCutCalls,
  cutCallsOf,
  keyOfCall,
} from './calls-cut-for-a-report.ts';
import {
  REPORT_RESERVE_CUT_ROUNDS,
  TURNS_THE_TURN_STRETCH_NEEDS,
  lastStretchSecondsForWallClock,
  reportReserveSecondsForWallClock,
  turnStretchTurnsForCap,
} from './last-stretch-constants.ts';
import {
  lastStretchMessageOf,
  reportAfterCutMessageOf,
  turnStretchMessageOf,
} from './last-stretch-messages.ts';
import { MILLISECONDS_PER_MINUTE, } from './overdue-constants.ts';
import {
  outcomeTextOf,
  takenByPi,
} from './pi-answer-outcome.ts';
import { preview, } from './previews-of-pi-messages.ts';
import type { WatchRequest, } from './watch-request.ts';

export {
  lastStretchMessageOf,
  reportAfterCutMessageOf,
  reportAtTurnCapMessageOf,
  turnStretchMessageOf,
} from './last-stretch-messages.ts';

/**
 What the watch of one run's last stretch does on every look.
 */
export type LastStretchWatch = {
  readonly look: () => Promise<void>;
};

/**
 The phrase for minutes left, derived from a deadline and the current time.

 @param deadline - the wall clock's deadline, possibly infinite

 @returns the minutes left, at least one
 */
function minutesLeftAt(deadline: number,): number {
  return Math.max(
    1,
    Math.ceil(millisecondsLeftAt(deadline,) / MILLISECONDS_PER_MINUTE),
  );
}

/**
 Starts the last-stretch watch of one run.

 The wall clock's two moments are fixed when the watch starts: the steering message at `lastStretchSeconds` before the wall clock,
 and the report reserve at `reportReserveSeconds` before it. A wall clock whose moment is already past at the watch's start, as a
 quick run's is and an absent one's is for ever, is left alone for the wall clock. The turn cap's steering message goes when
 one quarter of the cap is left, counted on the turns Pi started other than its own automatic retry attempts.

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
      turnCap,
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
   Turns left of the cap when the turn-cap steering message goes.
   */
  const turnStretchTurns = turnStretchTurnsForCap({ turnCap, },);
  /**
   What the watch has already done, so no moment fires twice and no endless chain of calls draws endless prompts.
   */
  const done: {
    steered: boolean;
    turnSteered: boolean;
    cutRounds: number;
    cutCallKeys: Set<string>;
  } = {
    steered: false,
    turnSteered: false,
    cutRounds: 0,
    cutCallKeys: new Set<string>(),
  };

  /**
   Sends one steering message at the wall clock's last stretch, the turn cap's last stretch, or both when both are due in one
   look, and records what Pi made of it.

   @param wantTurn - whether the turn cap's last stretch is due

   @param wantClock - whether the wall clock's last stretch is due
   */
  async function steer({
    wantTurn,
    wantClock,
  }: {
    readonly wantTurn: boolean;
    readonly wantClock: boolean
  },): Promise<void> {
    /**
     How many turns are left of the cap now, counted on all turns because Pi's retries spend it too, never less than one.
     */
    const turnsLeft = Math.max(
      1,
      turnCap
        - watch.record
          .turnCount(),
    );
    /**
     The message both limits name.
     */
    const message = (wantTurn && (!wantClock))
      ? turnStretchMessageOf({
        turnsLeft,
        minutesLeft: minutesLeftAt(wallDeadline,),
      },)
      : lastStretchMessageOf({
        minutesLeft: minutesLeftAt(wallDeadline,),
        turnsLeft,
      },);
    if (wantClock) {
      done.steered = true;
      watch.record
        .noteLastStretchBegan();
    }
    if (wantTurn) {
      done.turnSteered = true;
      watch.record
        .noteTurnStretchBegan(turnsLeft,);
    }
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
        kind: (wantTurn && (!wantClock)) ? 'turn_stretch' : 'last_stretch',
        minutesLeft: minutesLeftAt(wallDeadline,),
        turnsLeft,
        success: takenByPi(answer,),
        error: outcomeTextOf(answer,),
        preview: preview({
          value: message,
          length: FEED_PREVIEW_CHARACTERS.inboxMessage,
        },),
      },);
  }

  /**
   Cuts the open calls of one report-reserve round and asks for the report.

   @param calls - the calls this round cut
   */
  async function cutAndAskForTheReport(calls: readonly CutCall[],): Promise<void> {
    watch.record
      .noteCallsCut(calls,);
    watch.record
      .note({
        kind: 'call_cut',
        calls,
      },);
    await abortCutCalls({
      watch,
      calls,
      abortKind: 'call_cut_abort',
      deadline: wallDeadline,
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
   Does whatever this look is due: the steering messages, then a new call the report reserve cuts and asks the report for.
   */
  async function look(): Promise<void> {
    /**
     Whether the report reserve has been reached.
     */
    const atReportReserve = (reportReserveAt !== undefined) && (Date.now() >= reportReserveAt);
    /**
     Whether the wall clock's last stretch is due.
     */
    const atWallStretch = ((lastStretchAt !== undefined) && (Date.now() >= lastStretchAt)) || atReportReserve;
    /**
     Whether the turn cap's last stretch is due, counted on turns that are not Pi's own automatic retries. The answer to the
     message is a turn of its own, so it goes only where the run keeps a turn after that answer, and only to a run at work: one
     that has settled needs no turn, and the message would make it take one.
     */
    const atTurnStretch = (!done.turnSteered)
      && (turnStretchTurns >= TURNS_THE_TURN_STRETCH_NEEDS)
      && watch.record
        .isRunning()
      && (watch.record
        .turnCount()
        > 0)
      && (watch.record
        .turnCount()
        < turnCap)
      && (watch.record
        .turnsWithoutPiRetries()
        >= (turnCap - turnStretchTurns));
    /**
     Whether the wall clock's last stretch is still owed.
     */
    const wantClock = (!done.steered) && atWallStretch;
    /**
     Whether the turn cap's last stretch is owed.
     */
    const wantTurn = atTurnStretch;
    if (wantClock || wantTurn) {
      await steer({
        wantTurn,
        wantClock,
      },);
    }
    if (atReportReserve) {
      /**
       The calls Pi still holds open that no earlier round cut.
       */
      const open = watch.record
        .openCalls()
        .filter(function notCutYet(call,) {
          return !done.cutCallKeys
            .has(keyOfCall(call,),);
        },);
      if ((open.length > 0)
        && (done.cutRounds < REPORT_RESERVE_CUT_ROUNDS)
        && (!watch.record
          .reportAfterCallCut())) {
        for (const call of open) {
          done.cutCallKeys
            .add(keyOfCall(call,),);
        }
        done.cutRounds += 1;
        await cutAndAskForTheReport(cutCallsOf({
          open,
          elapsed: watch.record
            .millisecondsSoFar(),
        },),);
      }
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
