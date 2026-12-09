/**
 What a run ends with once Pi has settled, nothing it started still runs and nothing is owed a reply: the reason it ends, or the one
 line that sends its agent back to a call it wrote out as text.

 A last answer that ends in a tool call written out as the characters of the model's own call markup, with words before it or none,
 made no call, so nothing ran and the run's work stopped in the middle (`an-answer-that-ends-in-a-call-written-as-text.ts`). Ending that
 run as `idle` told a coordinator the agent's work was done and readable, and four runs of 2026-12-08 lost the rest of their work to it
 (`doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`). So the run is sent one line that says no call was made, asks for
 the call again as a call if the agent meant to make it, and tells an agent whose work is finished and whose call was only quoted to
 answer in words that it is finished and make no call; and it stays up for the reply the way a run woken for work it left running
 does: the settle count the line went at is what `mayEndIdle` waits to pass, so no look sends the line twice and no look ends the run
 before the agent answers. A run that answers the line with a real answer ends `idle` as any answer does, and a run that answers it
 the same way again ends `empty-answer`, because nothing in it says its task was done.

 @module
 */

import { foundTheAgentAlreadyAwake, } from './a-busy-answer-of-pi.ts';
import {
  CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,
  FEED_PREVIEW_CHARACTERS,
} from './driver-constants.ts';
import type { EndReason, } from './driver-types.ts';
import {
  dispositionOf,
  outcomeTextOf,
  refusedByIt,
  takenByPi,
  type WorkWaitedFor,
} from './kept-while-work-runs.ts';
import { preview, } from './previews-of-pi-messages.ts';
import type { WatchRequest, } from './watch-request.ts';

/**
 The `kind` of the feed line the watch notes when it sends the line that asks for a call written as text to be made again as a
 call: it carries what Pi answered and whether it took the line.
 */
export const CALL_WRITTEN_AS_TEXT_LINE_KIND = 'call_written_as_text';

/**
 The line a run is sent when its last answer ended in a call written as text, which says no call was made, asks for the call again as
 a call if the agent meant to make it, and gives an agent whose work is finished and whose call was only quoted its way out: answer in
 words that it is finished, and make no call.

 It names no call markup of its own: the model that wrote the characters is told in words that they did nothing, and is never shown
 the characters again, which a model that copies what it reads could write once more.

 The condition on the call is what keeps the line from ordering a call the agent only quoted. A run that truly finished, and whose
 report ends by quoting a call, is sent the line as any such answer is; the second condition is the way out it reads there, and its
 answer in words ends the run `idle` as any answer does.
 */
export const LINE_THAT_ASKS_FOR_THE_CALL_AGAIN: string =
  'Your last message ended in a tool call written out as plain text, so no call was made and nothing ran. '
    + 'If you meant to make that call, make it again as a real tool call and go on with your task; '
    + 'if you wrote that call only to quote it and your work is finished, make no call and answer in words that you are finished.';

/**
 What a settled run goes on to: one of the reasons it ends with, or that its agent was sent back to its task and the run goes on.
 */
export type SettledRunEnding = EndReason | 'go-on';

/**
 Sends the line that asks for a call written as text to be made again, counts it, and notes what Pi made of it.

 A turn Pi started of its own between the look that found the run resting and this line answers it as its agent being already
 processing. Nothing was refused and no line was taken, so nothing is counted: the turn that met the line may make the call, which
 is what the line was for. The run stays up until that turn settles, and what stands then is read afresh.

 @param watch - watch request

 @param waited - where the driver stands with the work and the messages it is owed a reply for, which this fills

 @returns that the run goes on, or that Pi refused the line, which leaves the run no run that came back

 @example
 ```ts
 const ending = await sendTheLineThatAsksForTheCallAgain({ watch, waited, },);
 ```
 */
async function sendTheLineThatAsksForTheCallAgain({
  watch,
  waited,
}: {
  readonly watch: WatchRequest;
  readonly waited: WorkWaitedFor
},): Promise<'go-on' | 'prompt-rejected'> {
  /**
   How many settles Pi had when the line went, which its own reply is counted from. The reply can arrive in the same read as Pi's
   answer to the line, so it is read before the send.
   */
  const settledBefore = watch.record
    .settledCount();
  /**
   Pi's answer, waited for within the run's own deadline.

   The line asks to be steered, so a turn the agent started by itself takes it instead of refusing it, as the wake does. Pi ignores
   the field while its agent rests, so the line starts a turn as any prompt does.
   */
  const answer = await watch.connection
    .send({
      command: {
        type: 'prompt',
        message: LINE_THAT_ASKS_FOR_THE_CALL_AGAIN,
        streamingBehavior: 'steer',
      },
      deadline: watch.deadline,
    },);
  /**
   Whether Pi answered that its agent is already in a turn of its own, which took no line.
   */
  const alreadyAwake = foundTheAgentAlreadyAwake({ answer, },);
  // The line is counted here, once the wait for Pi's answer to it has ended, unless Pi said its agent was already in a turn: a line
  // that went and was refused or never answered was sent, and a second one would meet the same Pi, while a line that met the
  // agent's own turn was never taken by anyone.
  if (!alreadyAwake) {
    watch.record
      .countContinuationAfterACallWrittenAsText();
  }
  /**
   What Pi said it did with the line.
   */
  const disposition = dispositionOf(answer,);
  watch.record
    .note({
      kind: CALL_WRITTEN_AS_TEXT_LINE_KIND,
      problem: 'the last answer ended in a tool call written out as text, so no call was made: the run was sent one line that asks '
        + 'for the call again as a call, or for words that say its work is finished',
      success: takenByPi(answer,),
      disposition,
      error: outcomeTextOf(answer,),
      counted: !alreadyAwake,
      of: CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,
      preview: preview({
        value: LINE_THAT_ASKS_FOR_THE_CALL_AGAIN,
        length: FEED_PREVIEW_CHARACTERS.inboxMessage,
      },),
    },);
  if (alreadyAwake) {
    watch.record
      .note({
        kind: 'problem',
        problem: 'Pi was already in a turn of its own when the line that asks for the call again went, so the line was not taken and '
          + 'no continuation was counted for it: the run stays up until that turn settles, and the agent was not told by it that its '
          + 'call was not made',
      },);
    waited.wokenAtSettle = settledBefore;
    return 'go-on';
  }
  // A line Pi refused asked nobody for anything, so nothing is owed a reply and the run cannot go on.
  if (refusedByIt({ answer, },)) {
    return 'prompt-rejected';
  }
  // A line Pi took into a turn is answered by that turn, and the run stays up until its reply settles. A line Pi handled without
  // starting a turn is never answered by one, so nothing is owed a reply and the next look ends the run.
  if (takenByPi(answer,) && (disposition !== 'handled')) {
    waited.wokenAtSettle = settledBefore;
  }
  return 'go-on';
}

/**
 Decides what a run that has settled ends with, or sends it the line that asks for its call again and says it goes on.

 This is asked once the run has rested, no failure stands, nothing it started still runs, and no message the driver sent is owed a
 reply. A last answer that held no words, or that is a call written as text a second time after the line went, is a run that came
 back with nothing: `empty-answer`. A last answer that is a call written as text while the line has not gone is sent the line. Every
 other last answer is the end of a run whose agent said what it had to say: `idle`.

 @param watch - watch request

 @param waited - where the driver stands with the work and the messages it is owed a reply for, which a sent line fills

 @returns the reason the run ends with, or that the agent was sent back to its task and the run goes on

 @example
 ```ts
 const ending = await whatASettledRunEndsWith({ watch, waited, },);
 ```
 */
export async function whatASettledRunEndsWith({
  watch,
  waited,
}: {
  readonly watch: WatchRequest;
  readonly waited: WorkWaitedFor
},): Promise<SettledRunEnding> {
  /**
   What the run has seen of its own answers.
   */
  const { record, } = watch;
  /**
   Whether the last answer made no call and ended in the one it meant, written as text.
   */
  const callWrittenAsText = record.lastAnswerEndedInACallWrittenAsText();
  if (callWrittenAsText
    && (record.continuationsAfterACallWrittenAsText() < CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT)) {
    return await sendTheLineThatAsksForTheCallAgain({
      watch,
      waited,
    },);
  }
  // An agent that ended its turn having said nothing has not answered, so the run is no run that came back: its reason says so
  // rather than the `idle` a coordinator reads as an agent whose work is done and readable. A call written as text again after the
  // line asked for it as a call is the same: nothing in the run says the task was done.
  return (record.lastAnswerWasEmpty() || callWrittenAsText) ? 'empty-answer' : 'idle';
}
