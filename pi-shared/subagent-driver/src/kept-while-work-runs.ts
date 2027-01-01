/**
 Keeping a run whose agent ended its turn while work it started still runs: the feed line that names what is waited for, the
 message that sends the agent back once that work is gone, and the line that says what Pi made of it.

 An agent that ends its turn while a build compiles is waiting for that build, not finished with its task; a driver that closed
 that session as `idle` lost the work of two runs on 2026-11-12. Briefs tell agents that ending a turn while work runs is right,
 so this is where the driver makes that true.

 That message can meet an agent that is already awake: Pi starts a turn of its own when a tool it ran in the background reports,
 so the end of the work and the driver's message arrive together. Pi answers a prompt that meets a running agent with its busy
 error unless the prompt names a streaming behaviour, and queues it into that turn when one is named; on 2026-11-19 the driver
 read the busy error as a refusal, ended the run `prompt-rejected`, and cut off the turn the agent had already started. The
 message now asks to be steered into the running turn, and the busy error is read as the agent being awake, never as a refusal of
 the message (`a-busy-answer-of-pi.ts`).

 A read of that work can fail while it is asked, and then nothing says whether the work ended: the failure is kept beside the run
 rather than ending it, the read is asked again on every look, and reads that keep failing for `UNREADABLE_WORK_MILLISECONDS` end
 the run `driver-failed`, with the work the driver knew of and the last failure named in its summary.

 @module
 */

import { foundTheAgentAlreadyAwake, } from './a-busy-answer-of-pi.ts';
import { FEED_PREVIEW_CHARACTERS, } from './driver-constants.ts';
import type { CommandAnswer, } from './driver-types.ts';
import { preview, } from './previews-of-pi-messages.ts';
import { fieldsOf, } from './read-pi-fields.ts';
import type { WatchRequest, } from './watch-request.ts';
import { wakeMessageOf, } from './work-the-run-left-running.ts';

/**
 How long the reads of the work a run left running may fail before the run ends as one the driver could not read that work of.

 The owner answered that such a run gets a limit of its own, shorter than the run's wall clock, which is two hours by default
 (`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md`, "A run kept because its scan cannot be read":
 "A shorter limit, then end as failed (Recommended)"). The number is the one the round that first built this state chose (`gh issue
 view 6425`, "Scan for work a run left running (`58bfdf1ced`, fourth run)": "the span a run may sit on unreadable work is counted by
 the clock (30 s)"), and what it rests on is that no failed read this machine's record holds lasted: of the 233 summaries in
 `${HOME}/temp/agent/pi-runs` read on 2026-12-04, none carried a `workProblem`, and the eight runs that ended beside a
 `work-unreadable` line on 2026-11-15 each ended within 50 ms of it, a record that has since expired. One scan of the process table
 cost 12 to 52 ms here over three rounds on 2026-12-04, against 42 to 102 ms for the same scan on 2026-11-15, so about a hundred
 looks of a scan fit inside the span.
 */
export const UNREADABLE_WORK_MILLISECONDS = 30_000;

/**
 Where the driver stands with the work a run left running.
 */
export type WorkWaitedFor = {
  /**
   The lines that named the work when the driver began to wait, or nothing while it waits for none.
   */
  work?: readonly string[];

  /**
   How many settles Pi had produced when the driver last sent the agent back to its work, or nothing while no message is owed
   a reply.

   A settle, or a prompt Pi handled without starting a turn, is counted: what this waits for is Pi's answer to that message, and
   the run has had neither since it was woken.
   */
  wokenAtSettle?: number;

  /**
   The failure the last read of the work ended with, or nothing while no read has failed since one that answered.

   The read is asked again on every look while a failure stands, so one failure that lasts is noted on the feed once rather than on
   each of those looks.
   */
  unreadable?: string;

  /**
   How long the run had lasted when the first read of its work to fail since the last that answered came back failing, or nothing
   while the last read answered.

   This is what the span of failed reads is counted from, on the clock the run's own feed records, so the rest the run has had
   cannot stretch it and a read that answers starts the next failure's span at its own instant.
   */
  unreadableSince?: number;
};

/**
 Tells whether the run has answered the message that last woke it.

 A run whose agent was sent back to work it can now read is not a run that has finished its turn: the reply to that message, and
 the settle after it, are what the driver is up. Counting from the settle before the message went means a fast reply satisfies
 this at once, and no reply at all keeps the run up until its own wall clock ends it.

 @param wokenAtSettle - how many settles Pi had when that message went, or nothing while no message is owed a reply

 @param settledNow - how many settles Pi has produced

 @returns whether any message the driver sent the agent has been answered

 @example
 ```ts
 const free = answeredItsWake({ settledNow: 3, },);
 ```
 */
export function answeredItsWake({
  wokenAtSettle,
  settledNow,
}: {
  readonly wokenAtSettle?: number;
  readonly settledNow: number
},): boolean {
  return (wokenAtSettle === undefined) || (settledNow > wokenAtSettle);
}

/**
 What asking about the work answered.
 */
export type WorkAsked =
  /**
   Work still runs, or the read of it failed and the span it may fail for has not passed, so the run is not over and the driver
   keeps it.
   */
  | 'kept'
  /**
   The work ended, so the agent was sent back to read it and the run goes on.
   */
    | 'resumed'
  /**
   The work ended and Pi refused the message that sends the agent back, so the run cannot go on.
   */
    | 'refused'
  /**
   Nothing runs, so nothing stands between the run and its end but the rest it has had.
   */
    | 'nothing'
  /**
   The reads of the work failed for longer than `UNREADABLE_WORK_MILLISECONDS`, so the run ends as one the driver could not read
   the work of: nothing says whether that work ended.
   */
    | 'unreadable';

/**
 Asks what the run left running, and does what that answer needs.

 A run with nothing running is left to the caller to end; a run whose work still runs is kept, with one line naming that work the
 first time it is seen; and a run whose work has ended is sent a message naming what ended, so the agent goes on.

 @param watch - watch request

 @param waited - where the driver stands with the work, which this fills and clears

 @returns what stands between the run and its end

 @example
 ```ts
 const asked = await askAboutItsWork({ watch, waited, },);
 ```
 */
export async function askAboutItsWork({
  watch,
  waited,
}: {
  readonly watch: WatchRequest;
  readonly waited: WorkWaitedFor;
},): Promise<WorkAsked> {
  return await answerAboutTheWorkItFound({
    watch,
    waited,
    work: await workTheRunStillHasRunning({ watch, },),
  },);
}

/**
 The lines that name the work the run still has running, or none when the caller gave nothing to read.

 @param watch - watch request

 @returns the lines naming that work

 @example
 ```ts
 const work = await workTheRunStillHasRunning({ watch, },);
 ```
 */
async function workTheRunStillHasRunning({ watch, }: { readonly watch: WatchRequest },): Promise<readonly string[]> {
  return (watch.workLeftRunning === undefined) ? [] : await watch.workLeftRunning();
}

/**
 Does what an answer about the run's work needs, which the span of failed reads never reaches.

 A run with nothing running is left to the caller to end; a run whose work still runs is kept, with one line naming that work the
 first time it is seen; and a run whose work has ended is sent a message naming what ended, so the agent goes on.

 @param watch - watch request

 @param waited - where the driver stands with the work, which this fills and clears

 @param work - the lines that name the work the run still has running, or none when nothing runs

 @returns what stands between the run and its end

 @example
 ```ts
 const asked = await answerAboutTheWorkItFound({ watch, waited, work: [], },);
 ```
 */
async function answerAboutTheWorkItFound({
  watch,
  waited,
  work,
}: {
  readonly watch: WatchRequest;
  readonly waited: WorkWaitedFor;
  readonly work: readonly string[];
},): Promise<WorkAsked> {
  if (work.length > 0) {
    if (waited.work === undefined) {
      // One line at the start of the wait names what is waited for, so a reader of the feed sees why the run is still up.
      waited.work = work;
      watch.record
        .note({
          kind: 'waiting',
          work,
          problem: `the agent ended its turn while work it started still runs, so the run is kept until it ends: ${work.join(', ',)}`,
        },);
    }
    return 'kept';
  }
  /**
   The work the driver was waiting for, when it was waiting for any.
   */
  const ended = waited.work;
  if (ended === undefined) {
    return 'nothing';
  }
  /**
   The message that sends the agent back to work it can now read.
   */
  const said = wakeMessageOf({ work: ended, },);
  /**
   How many settles Pi had when that message went, which its own reply is counted from.
   */
  const settledBefore = watch.record
    .settledCount();
  /**
   Pi's answer, waited for within the run's own deadline.

   The message asks to be steered, so a turn the agent started by itself takes it instead of refusing it: Pi delivers a steering
   message after the running assistant turn and before the next request, which is the agent reading what ended and going on. Pi
   ignores the field while its agent rests, so the message starts a turn as it always did.
   */
  const answer = await watch.connection
    .send({
      command: {
        type: 'prompt',
        message: said,
        streamingBehavior: 'steer',
      },
      deadline: watch.deadline,
    },);
  /**
   What Pi said it did with the message.
   */
  const disposition = dispositionOf(answer,);
  watch.record
    .note({
      kind: 'wake',
      work: ended,
      success: takenByPi(answer,),
      disposition,
      error: outcomeTextOf(answer,),
      preview: preview({
        value: said,
        length: FEED_PREVIEW_CHARACTERS.inboxMessage,
      },),
    },);
  delete waited.work;
  // A Pi that answered that its agent is already processing refused nothing: the agent is awake in a turn of its own, which is
  // the wake the work's end began, so the run stays up until that turn settles. Ending it here is what cut off a turn of the run
  // of 2026-11-19 and reported a run that came back as one Pi refused.
  if (foundTheAgentAlreadyAwake({ answer, },)) {
    watch.record
      .note({
        kind: 'problem',
        problem: 'Pi was already in a turn of its own when the message that names the ended work went, so the message was not '
          + 'taken: the run stays up until that turn settles, and the agent was not told by it that its work ended',
      },);
    waited.wokenAtSettle = settledBefore;
    return 'resumed';
  }
  // A message Pi refused woke nobody, so nothing is owed a reply and the run cannot go on: the agent was never told its work ended.
  if (refusedByIt({ answer, },)) {
    return 'refused';
  }
  // A message Pi took into a turn is answered by that turn, and the run stays up until its reply settles. A message Pi handled
  // without starting a turn is never answered by one, so nothing is owed a reply.
  if (takenByPi(answer,) && (disposition !== 'handled')) {
    waited.wokenAtSettle = settledBefore;
  }
  return 'resumed';
}

/**
 Asks what the run left running, keeps a read that fails, and ends the run once those reads have failed for the span.

 By the time this is asked the agent has ended its turn and the run is only waiting out its own idle time, so a read that fails
 says nothing about whether the run did its work: one failed read never ends a settled run at once, and ending it on the first one
 is what reported eleven runs of this machine as failures on 2026-11-13 whose reviews were whole and whose Pi had exited 0. The
 failure goes to the feed and the summary under its own name, and the run is kept because nothing says its work ended. Reads that
 fail for `UNREADABLE_WORK_MILLISECONDS` are not a passing failure: the run ends `driver-failed`, with the work the driver knew of
 and the last failure named beside it, because the driver cannot say whether that work ended.

 Only the read is caught here: a message that fails to go out is no failed read, and it is answered where it is sent.

 @param watch - watch request

 @param waited - where the driver stands with the work, which this fills and clears

 @returns what stands between the run and its end, which is `kept` while a read fails and `unreadable` once the span is spent

 @example
 ```ts
 const asked = await askAboutItsWorkOrReportAFailure({ watch, waited, },);
 ```
 */
export async function askAboutItsWorkOrReportAFailure({
  watch,
  waited,
}: {
  readonly watch: WatchRequest;
  readonly waited: WorkWaitedFor;
},): Promise<WorkAsked> {
  /**
   How long a read of the run's work may keep failing, which a control may shorten.
   */
  const spanMilliseconds = watch.unreadableWorkMilliseconds ?? UNREADABLE_WORK_MILLISECONDS;
  /**
   What the read of the run's work found.
   */
  const read = await readTheWorkItLeftRunning({
    watch,
    waited,
  },);
  if (!read.found) {
    if (!theReadsHaveFailedForTooLong({
      ...(waited.unreadableSince === undefined ? {} : { since: waited.unreadableSince, }),
      millisecondsSoFar: watch.record
        .millisecondsSoFar(),
      spanMilliseconds,
    },)) {
      return 'kept';
    }
    watch.record
      .noteDriverFailure(whyTheRunEndedOnWorkItCouldNotRead({
        spanMilliseconds,
        known: waited.work ?? [],
        lastFailure: read.failure,
      },),);
    return 'unreadable';
  }
  // A read that answered is what a later failure is a change from: the last failure is news again once a good read has stood
  // between them, and the span of the next failure is counted from its own instant.
  delete waited.unreadable;
  delete waited.unreadableSince;
  return await answerAboutTheWorkItFound({
    watch,
    waited,
    work: read.work,
  },);
}

/**
 What one look's read of the work found, or that read failed.
 */
type WorkRead =
  | {
    readonly found: true;
    readonly work: readonly string[];
  }
    | {
      readonly found: false;

      /**
       What the failed read said, which names the path and the code it failed with.
       */
      readonly failure: string;
    };

/**
 Reads what the run has running now, keeping a read that fails for the caller rather than throwing it on.

 @param watch - watch request

 @param waited - where the driver stands with the work, which keeps the last failure it noted and when the failed reads began

 @returns what the read found, or that it failed

 @example
 ```ts
 const read = await readTheWorkItLeftRunning({ watch, waited, },);
 ```
 */
async function readTheWorkItLeftRunning({
  watch,
  waited,
}: {
  readonly watch: WatchRequest;
  readonly waited: WorkWaitedFor;
},): Promise<WorkRead> {
  try {
    return {
      found: true,
      work: await workTheRunStillHasRunning({ watch, },),
    };
  }
  catch (error) {
    /**
     What the failed read said, which names the path and the code it failed with.
     */
    const failure = String(error,);
    // The read is asked again on every look, so one failure that lasts is noted on the feed once rather than on each of them.
    if (waited.unreadable !== failure) {
      waited.unreadable = failure;
      watch.record
        .noteWorkProblem(failure,);
    }
    // The span is counted from the first look that failed since the last one that answered, on the run's own clock.
    waited.unreadableSince ??= watch.record
      .millisecondsSoFar();
    return {
      found: false,
      failure,
    };
  }
}

/**
 Says why a run ends because the reads of the work it left running failed for the span, naming the work the driver knew of and the
 read that last failed, so a reader of the summary needs no log.

 @param spanMilliseconds - how long the reads failed for

 @param known - the lines that named the work when the driver began to wait, or none while it knew of nothing

 @param lastFailure - what the last read that failed said

 @returns why the run ended, in the driver's own words

 @example
 ```ts
 const failure = whyTheRunEndedOnWorkItCouldNotRead({ spanMilliseconds: 30_000, known: [], lastFailure: 'ENOTDIR', },);
 ```
 */
function whyTheRunEndedOnWorkItCouldNotRead({
  spanMilliseconds,
  known,
  lastFailure,
}: {
  readonly spanMilliseconds: number;
  readonly known: readonly string[];
  readonly lastFailure: string;
},): string {
  /**
   What the driver knew of, as the summary names it.
   */
  const knownWork = (known.length === 0) ? 'none' : known.join(', ',);
  return `the reads of the work this run left running failed for ${String(spanMilliseconds,)} ms without answering, so the driver`
    + ` cannot say whether that work ended, and it kept the worktree. The work it knew of: ${knownWork}`
    + `. The last read failed with: ${lastFailure}`;
}

/**
 Tells whether the run's reads of the work it left running have failed for the span.

 The span is counted by the clock, from the first look that failed since the last that answered, so the rest the run has had cannot
 stretch it and a read that answers clears it.

 @param since - how long the run had lasted when the failed reads now standing began, or nothing while the last read answered

 @param millisecondsSoFar - how long the run has lasted, which is the clock the span is counted on

 @param spanMilliseconds - how long the reads may fail before the run ends, which a control shortens

 @returns whether the failed reads have lasted for the span

 @example
 ```ts
 const over = theReadsHaveFailedForTooLong({ since: 0, millisecondsSoFar: 30_000, spanMilliseconds: 30_000, },);
 ```
 */
function theReadsHaveFailedForTooLong({
  since,
  millisecondsSoFar,
  spanMilliseconds,
}: {
  readonly since?: number;
  readonly millisecondsSoFar: number;
  readonly spanMilliseconds: number;
},): boolean {
  return (since !== undefined) && ((millisecondsSoFar - since) >= spanMilliseconds);
}

/**
 Tells whether Pi refused the message itself, which is no answer and no run started.

 @param answer - how waiting for Pi's answer ended

 @returns whether Pi answered with a refusal

 @example
 ```ts
 const refused = refusedByIt({ answer: { ending: 'answered', record: { success: false } }, },);
 ```
 */
export function refusedByIt({ answer, }: { readonly answer: CommandAnswer },): boolean {
  if (answer.ending !== 'answered') {
    return false;
  }
  /**
   Pi's own record, which is what an answered wait carries.
   */
  const { record } = answer;
  return record.success === false;
}

/**
 What Pi said it did with a prompt.

 @param answer - how waiting for Pi's answer ended

 @returns what Pi said, or nothing when Pi answered nothing

 @example
 ```ts
 const disposition = dispositionOf({ ending: 'answered', record: { data: { disposition: 'handled' } }, },);
 ```
 */
export function dispositionOf(answer: CommandAnswer,): unknown {
  if (answer.ending !== 'answered') {
    return undefined;
  }
  /**
   Pi's own record, which is what an answered wait carries.
   */
  const { record } = answer;
  /**
   What Pi did with the prompt.
   */
  const { disposition, } = fieldsOf(record.data,);
  return disposition;
}

/**
 Tells whether Pi took a message.

 @param answer - how waiting for Pi's answer ended

 @returns whether Pi answered that it handled it

 @example
 ```ts
 const taken = takenByPi({ ending: 'answered', record: { success: true }, },);
 ```
 */
export function takenByPi(answer: CommandAnswer,): boolean {
  if (answer.ending !== 'answered') {
    return false;
  }
  /**
   Pi's own record, which is what an answered wait carries.
   */
  const { record } = answer;
  return record.success === true;
}

/**
 What the feed says of a message: Pi's own word for a refusal, or the bound that ended the wait.

 @param answer - how waiting for Pi's answer ended

 @returns what the feed keeps

 @example
 ```ts
 const said = outcomeTextOf({ ending: 'silence', problem: 'no answer' },);
 ```
 */
export function outcomeTextOf(answer: CommandAnswer,): unknown {
  if (answer.ending !== 'answered') {
    return answer.problem;
  }
  /**
   Pi's own record, which is what an answered wait carries.
   */
  const { record } = answer;
  return record.error ?? null;
}
