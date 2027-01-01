/**
 What the turn cap does before it ends a run: it cuts the calls still open, asks for the report and takes one answer, so the
 summary of a run that ends `turn-cap` carries a report.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';
import {
  abortCutCalls,
  cutCallsOf,
} from './calls-cut-for-a-report.ts';
import {
  FEED_PREVIEW_CHARACTERS,
  MILLISECONDS_PER_SECOND,
  POLL_MILLISECONDS,
} from './driver-constants.ts';
import { REPORT_RESERVE_CEILING_SECONDS, } from './last-stretch-constants.ts';
import { reportAtTurnCapMessageOf, } from './last-stretch-messages.ts';
import {
  outcomeTextOf,
  takenByPi,
} from './pi-answer-outcome.ts';
import { preview, } from './previews-of-pi-messages.ts';
import type { WatchRequest, } from './watch-request.ts';

/**
 Cuts the calls still open when the turn cap is reached, asks for the report, and waits for one answer or the wait's bound,
 so the run ends `turn-cap` with the report in its summary.

 @param watch - the watch of the run

 @example
 ```ts
 await takeTheReportAtTheTurnCap({ watch, },);
 ```
 */
export async function takeTheReportAtTheTurnCap({ watch, }: { readonly watch: WatchRequest },): Promise<void> {
  /**
   The calls Pi still holds open at the cap.
   */
  const calls = cutCallsOf({
    open: watch.record
      .openCalls(),
    elapsed: watch.record
      .millisecondsSoFar(),
  },);
  watch.record
    .noteTurnCapCallsCut(calls,);
  watch.record
    .note({
      kind: 'turn_cap_cut',
      calls,
    },);
  /**
   The wait's bound: the wall clock, or the report reserve ceiling measured from finished runs, whichever comes first.
   */
  const waitDeadline = Math.min(
    watch.deadline,
    Date.now() + (REPORT_RESERVE_CEILING_SECONDS * MILLISECONDS_PER_SECOND),
  );
  await abortCutCalls({
    watch,
    calls,
    abortKind: 'turn_cap_abort',
    deadline: waitDeadline,
  },);
  /**
   The message asking for the report at the cap.
   */
  const message = reportAtTurnCapMessageOf({ calls, },);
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
      deadline: waitDeadline,
    },);
  watch.record
    .note({
      kind: 'report_at_turn_cap',
      success: takenByPi(answer,),
      error: outcomeTextOf(answer,),
      preview: preview({
        value: message,
        length: FEED_PREVIEW_CHARACTERS.inboxMessage,
      },),
    },);
  /* oxlint-disable eslint/no-await-in-loop -- each wait is one look at Pi's answer, bounded until the report arrives or the
     deadline passes. See doc/lint/sequential-awaits.md. */
  while ((!watch.record
    .reportAfterTurnCap())
    && (Date.now() < waitDeadline)
    && (!watch.connection
      .hasExited())) {
    await wait(POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
