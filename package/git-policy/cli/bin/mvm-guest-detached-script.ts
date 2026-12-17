/**
 A guest script a driver starts detached and reads back later, so a build that outlives its command still reports, and
 the log a pull or a copy brings back as the run's evidence.

 The guest's crate build ran for ten minutes and the two compiling jobs of the first runs exhausted the guest's memory,
 where the run lost the command's process and the reason with it. A script started this way runs under `setsid nohup`,
 writes its log where the host can read it, and ends by appending its own status line to that log. The host asks whether
 the script has ended, pulls the log, and reads its status out of the whole log.

 Where the host learns that the script has ended, and how the log reaches it, are the caller's to say:
 {@link lastLineFromTheGuest} asks the guest agent for the log's last line, `e2e/step-22-arms/host-shared-log.ts` reads the
 host's own side of the shared folder because a busy agent then hides nothing, and {@link pullGuestLog} is `mvm`'s own
 copy. Both were answers of the three sets of guest helpers, and the polling, the pull and the judgement of the status
 are the one answer this module holds.

 The guest-name check a detached script carries is `{@link detachedScriptFiles}`'s distinguishing switch: the step 22
 driver's scripts answer it in the step file, the adoption driver's and the start probe's in the launcher, and the
 removal-lineage, settling and cancel-and-settle drivers' scripts carry none.

 A log the guest holds and never wrote answers empty text, the way the host-side reader of a mounted share always
 answered it, so a run says the log holds nothing rather than reporting a copy that refused; a pull that failed while
 the guest holds the file stays a refusal and says so.

 The launcher is a command this host waits for, and the status it exits with is read: a launcher that was refused, and
 one whose step file never recorded that its own shell ran, say so at once instead of leaving the run to wait out the
 bound for a log no guest will write.
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  doneStatusOf,
  endedLineHolds,
} from './mvm-guest-command-line.ts';
import { POLL_INTERVAL_MS, } from './mvm-guest-bounds.ts';

import { GuestDriverError, } from './mvm-guest-error.ts';
import { requireAPulledLogHoldsText, } from './mvm-guest-arm-log.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';

import {
  lastLineFromTheGuest,
  pullGuestLog,
} from './mvm-guest-detached-script-the-guest-log-files.ts';

export {
  startDetachedGuestScript,
  lastLineFromTheGuest,
  pullGuestLog,
  discardGuestLog,
} from './mvm-guest-detached-script-the-guest-log-files.ts';

/**
 How one driver learns that a detached script has ended.

 @param chosen - the run's guest and log folder, which a reader asking the guest agent needs

 @param file - the log's name inside the guest's shared folder

 @returns the log's last line, which is the status line once the script has ended

 @example
 ```ts
 const line = await lastLine({ chosen, file: 'build.log' });
 ```
 */
export type LastLine = (argumentsRead: {
  readonly chosen: GuestFacts;
  readonly file: string;
},) => Promise<string>;

/**
 How one driver brings a detached script's log onto this host.

 @param chosen - the run's guest and log folder

 @param file - the log's name inside the guest's shared folder

 @param log - the name of the pull's own host log

 @returns the log's whole text, as the host now holds it, or empty text when the guest holds no such log

 @example
 ```ts
 const pulled = await pull({ chosen, file: 'build.log', log: 'host-pull-build.log' });
 ```
 */
export type Pull = (argumentsRead: {
  readonly chosen: GuestFacts;
  readonly file: string;
  readonly log: string;
},) => Promise<string>;

/**
 How one driver takes a detached script's log away before it starts a new one.

 A script appends its status line to its log, so a log a previous attempt left still ends with that line, and the wait for
 the new script's end reads it as the new script's own end before the guest has even opened the file. Measured
 2026-11-28: the ninth `run` of this driver read the eighth attempt's `DONE=124` five seconds after starting its build, so a
 build that then ran for an hour was never waited for.

 @param chosen - the run's guest and log folder

 @param file - the log's name inside the guest's shared folder

 @example
 ```ts
 await discard({ chosen, file: 'build.log' });
 ```
 */
export type Discard = (argumentsRead: {
  readonly chosen: GuestFacts;
  readonly file: string;
},) => Promise<void>;

/**
 Whether the log the host can read already ends with the line a finished script writes.

 @param lastLine - how this driver reads the log's last line

 @param file - the log's name inside the guest's shared folder

 @param deadline - the wall-clock time, in milliseconds, past which this stops asking

 @returns true when the log's last line is a status line, false when the deadline passed first

 @example
 ```ts
 const ended = await endedWithin({ lastLine, file: 'build.log', deadline });
 ```
 */
async function endedWithin({
  chosen,
  lastLine,
  file,
  deadline,
}: {
  readonly chosen: GuestFacts;
  readonly lastLine: LastLine;
  readonly file: string;
  readonly deadline: number;
},): Promise<boolean> {
  if (Date.now() >= deadline)
    return false;
  /**
   The log's last line, as the host answered this look.
   */
  const line = await lastLine({
    chosen,
    file,
  },);
  if (endedLineHolds({ text: line, },))
    return true;
  await wait(POLL_INTERVAL_MS,);
  // Each look waits for the one before it, so the next look is asked for here rather than by a loop around both: a loop
  // holding an `await` would read as work that could have run beside itself, and this one cannot.
  return await endedWithin({
    chosen,
    lastLine,
    file,
    deadline,
  },);
}

/**
 Wait for one detached guest script's own status line, pull its log, and refuse anything but a zero status.

 The log is pulled and read before either judgement is made, so the failing run's own output is on this host whatever
 the wait found.

 @param chosen - the run's guest and log folder

 @param log - the log's name inside the guest's shared folder

 @param finishTimeoutMilliseconds - milliseconds the host waits before giving up on the script

 @param lastLine - how this driver learns the script has ended, which asks the guest unless a driver says otherwise

 @param pull - how this driver brings the log onto the host, which is `mvm`'s own copy unless a driver says otherwise

 @returns what the script wrote, which is the whole of its pulled log

 @throws GuestDriverError when the guest wrote no log at all, when the script did not finish inside the bound, or when it
   ended with a status other than zero

 @example
 ```ts
 const pulled = await awaitDetachedGuestScript({ chosen, log: 'build.log', finishTimeoutMilliseconds: 2_580_000 });
 ```
 */
export async function awaitDetachedGuestScript({
  chosen,
  log,
  finishTimeoutMilliseconds,
  lastLine,
  pull,
}: {
  readonly chosen: GuestFacts;
  readonly log: string;
  readonly finishTimeoutMilliseconds: number;
  readonly lastLine?: LastLine;
  readonly pull?: Pull;
},): Promise<string> {
  /**
   How this run learns the script has ended, which asks the guest agent unless the driver named its own reader.
   */
  const readLastLine: LastLine = lastLine ?? lastLineFromTheGuest;
  /**
   How this run brings the log onto the host, which is `mvm`'s own copy unless the driver named its own.
   */
  const readPull: Pull = pull ?? pullGuestLog;
  /**
   Whether the script had written its status line before the host stopped asking.
   */
  const finished = await endedWithin({
    chosen,
    lastLine: readLastLine,
    file: log,
    deadline: Date.now() + finishTimeoutMilliseconds,
  },);
  /**
   What the script wrote, which is the whole of its pulled log.
   */
  const pulled = await readPull({
    chosen,
    file: log,
    log: `host-pull-${log}`,
  },);
  // A log the guest holds and never wrote is its own state, said before the bound: a run that reported only the bound
  // named a slow step as the cause of a log that nothing ever wrote.
  requireAPulledLogHoldsText({
    text: pulled,
    subject: `the pulled log ${log}`,
    because: `the guest wrote nothing to it, so no step of this run has anything to report and a slow step is not the explanation`,
  },);
  if (!finished) {
    throw new GuestDriverError(`${log}: the guest script did not finish inside ${String(finishTimeoutMilliseconds,)} ms; see ${log}`,);
  }
  /**
   The status the script wrote before it ended, absent when the log holds no status line at all.
   */
  const ended = doneStatusOf({ text: pulled, },);
  if (!(ended.found && (ended.status === '0'))) {
    throw new GuestDriverError(
      `${log}: the guest script ended ${ended.found ? ended.status : 'without a status'}; see ${log}`,
    );
  }
  return pulled;
}
