/**
 When a run may end as one that came back: Pi has rested, nothing it settled on is unanswered, and no message the driver sent is
 owed a reply.

 Kept apart from the watch that calls it, because the rest a run has had and the messages still owed a reply are two questions a
 reader asks separately, and the watch file is at the length one file is allowed.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { answeredItsWake, } from './kept-while-work-runs.ts';
import type { WatchRequest, } from './watch-request.ts';

/**
 Tells whether Pi has rested long enough. With no window, the settle is enough even if the record's clock has not ticked.

 @param watch - watch request

 @returns whether the idle wait has passed
 */
function idleLongEnough(watch: WatchRequest,): boolean {
  /**
   Progress on the run and the CLI options that govern its end.
   */
  const {
    record,
    options,
  } = watch;
  if (record.isRunning()) {
    return false;
  }
  if (record.settledCount() < 1) {
    return false;
  }
  /**
   How long to wait for a new message after the run settles.
   */
  const { idleSeconds, } = options;
  if (idleSeconds === 0) {
    return true;
  }
  /**
   Idle window in the same units as the record's clock.
   */
  const idleMilliseconds = idleSeconds * MILLISECONDS_PER_SECOND;
  return record.silentMilliseconds() > idleMilliseconds;
}

/**
 Tells whether the run may end as one that came back with nothing to report: Pi has rested long enough, no failure it settled on
 is still unanswered, and no message the driver sent it is still owed a reply.

 A failure stays until a reply succeeds, so a prompt Pi only handled leaves the run ending on that failure rather than making it
 look like a run that finished its task with nothing to say. A run the driver sent back to work it left is up until the reply to
 that message settles: the message went a moment ago, and the silence before it is not the silence of a run with nothing left.
 A run whose call the report reserve cut is up until an assistant message that said words comes after the cut: the abort settles
 Pi with an empty assistant message, and a look after that settle is not the run's answer while the report the cut asked for is
 still owed, so the run ends on its wall clock if it stays silent instead of `idle` or `empty-answer`.

 @param watch - watch request

 @param wokenAtSettle - how many settles Pi had when the driver last woke the agent, from the work it left running

 @returns whether nothing stands between the run and its end but the rest it has had

 @example
 ```ts
 const ready = mayEndIdle({ watch, wokenAtSettle: undefined, },);
 ```
 */
export function mayEndIdle({
  watch,
  wokenAtSettle,
}: {
  readonly watch: WatchRequest;
  readonly wokenAtSettle?: number
},): boolean {
  /**
   The failure the run settled on, when nothing after it recovered.
   */
  const failure = watch.record
    .unrecoveredModelError();
  return (!failure.failed) && idleLongEnough(watch,)
    && (!watch.record
      .reportAfterCallCutOwed())
    && answeredItsWake({
      ...(wokenAtSettle === undefined ? {} : { wokenAtSettle, }),
      settledNow: watch.record
        .settledCount(),
    },);
}
