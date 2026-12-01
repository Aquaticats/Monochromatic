/**
 Naming a tool call that a run holds open past the limit the finished runs give, in a file the run's own folder holds.

 The watch for runs that should have come back is a command a session starts, and it ends at its own deadline; the two runs that
 sat about eleven hours inside one tool call on 2026-11-30 were named by nothing, because no watch was running through those
 hours (issue 6795). The driver of each run is alive for the whole of it, so it is the one process that can name a call of its own
 while a session is doing something else.

 It writes the same finding the watch prints for an open call, into `overdue-call.txt` in the run folder: a reader of the folder,
 `check-in-on-pi-runs`, and a start of any run meet it without having started a watch. It says the same line, with the run named in
 front of it, on the driver's own standard error, which is the run's unit journal: a session that reads a unit's journal meets a
 stuck run there, and `AGENTS.md` rule `LOG` asks a branch of a watch to leave a trace behind. It also starts one desktop
 notification carrying that line, once for each naming, through the channel its caller hands in: the owner's answer of 2026-12-01
 asks for it, and the notice reaches someone who is not reading a journal. Nothing here ends, signals, steers or records anything.

 The limit is the one the watch computes, read from the finished runs of the runs folder the run folder belongs to: it is never
 written down here, and a runs folder holding no finished call sets none.

 @module
 */

import { appendFile, } from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import { driverLogger, } from './the-logger-a-driver-reports-through.ts';
import {
  type NotificationFailureReport,
  type NotifyOfNamedCall,
  reportNotificationFailureOnStandardError,
  startNotificationOfNamedCall,
} from './notification-of-a-named-call.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  LOOK_INTERVAL_MILLISECONDS,
  MILLISECONDS_PER_MINUTE,
  OPEN_CALL_PERCENTILE,
} from './overdue-constants.ts';
import {
  minutesOf,
  percentTextOf,
} from './overdue-line-text.ts';
import {
  type FinishedRunEvidence,
  evidenceFromRunsFolder,
} from './overdue-limits.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';

/**
 The name of the file, in a run folder, that holds one line per open call that passed the limit.
 */
export const OVERDUE_CALL_FILE_NAME = 'overdue-call.txt';

/**
 Says one line about a call that passed the limit on the driver's own standard error, and so in its unit's journal.

 The journal holds the line because the run folder's file is written while a session that started no watch is elsewhere: a person
 or a session reading a unit's journal meets the line without opening the run folder. The words are the file's own, with the run
 named in front of them, so the same finding reads the same in both places.

 This is the only channel the line takes. Pi's RPC runs on the streams the driver and Pi share, and the feed is the record the
 naming leaves alone, so the line reaches neither.

 @param line - the line the run folder's file holds for this call, with the run named in front of it

 @example
 ```ts
 await sayTheCallPastTheLimit('copy-route-4: STUCK? bash open 25 min, and 99.9% of 24,728 finished calls ended within 19 min; started 4 min into the run',);
 ```
 */
export async function sayTheCallPastTheLimit(line: string,): Promise<void> {
  /**
   The logger of this module's own lines, tagged with the name of the function that writes them.
   */
  const l = tagged({
    l: driverLogger,
    tag: sayTheCallPastTheLimit.name,
  },);
  l.error(line,);
  // The line leaves before the caller goes on: the sink holds a record for one microtask before it writes it, and a run puts itself
  // away moments after naming a call, so a line left to a later tick could outlive nothing.
  await l.flush();
}

/**
 Says one named call where a reader of the run's journal meets it.

 @param line - the line the run folder's file holds for this call, with the run named in front of it

 @example
 ```ts
 const say: SayNamed = sayTheCallPastTheLimit;
 ```
 */
export type SayNamed = (line: string) => Promise<void>;

/**
 What names the calls a run holds open past the limit.
 */
export type OverdueCallNaming = {
  /**
   Looks once: reads the limit when that is owed, and writes a line for every open call that passed it and was not named yet.

   A look that names nothing writes nothing, and a look costs one reading of the finished runs only when no limit is held yet or an
   open call passed the one held.
   */
  readonly look: () => Promise<void>;
};

/**
 What starting the naming needs.
 */
export type OverdueCallNamingRequest = {
  /**
   The folder the finished runs are read from, which is the runs folder the run folder belongs to.
   */
  readonly runsFolder: string;

  /**
   The folder this run writes to, which is where the line goes.
   */
  readonly runFolder: string;

  /**
   The calls Pi has started and not ended, oldest first.
   */
  readonly openCalls: () => readonly OpenToolCall[];

  /**
   How long this run has lasted, on the same clock the feed records each call's start with.
   */
  readonly elapsedMilliseconds: () => number;

  /**
   Where a look reads the time, which a test replaces so no look waits for a clock.
   */
  readonly now?: () => number;

  /**
   Where the reason a look could not write its line goes: the feed of the run, so a reader of the run learns why the folder holds
   no line.
   */
  readonly noteProblem: (problem: string) => void;

  /**
   How the finished runs are read, which a test replaces where it counts the readings rather than making a folder.
   */
  readonly readEvidence?: (request: { readonly runsFolder: string }) => Promise<FinishedRunEvidence>;

  /**
   Where a line saying what was named goes, which is this run's own standard error, and so its unit's journal: a test replaces it
   where the lines it would write belong to the test's own record rather than to the suite's output.
   */
  readonly sayNamed?: SayNamed;

  /**
   How the desktop is told about a call this look names, once for that naming: a caller that names none reaches the real desktop,
   and a test hands one that records, so no test sends a notification.
   */
  readonly notifyOfNamedCall?: NotifyOfNamedCall;

  /**
   Where a line about a notification that did not go out goes, which is this run's own standard error: a test replaces it so the
   suite's output stays its own.
   */
  readonly reportRefusal?: NotificationFailureReport;
};

/**
 Reads a length of time as a line prints it: whole minutes, or whole seconds below one minute, so a limit a test sets short is
 still told apart from the age of a call.

 @param milliseconds - the length of time
 
 @returns the length in minutes, or in seconds below one minute
 
 @example
 ```ts
 const shown = durationTextOf(1_500,);
 ```
 */
function durationTextOf(milliseconds: number,): string {
  return (milliseconds < MILLISECONDS_PER_MINUTE)
    ? `${String(Math.round(milliseconds / MILLISECONDS_PER_SECOND,),)} s`
    : `${minutesOf(milliseconds,)} min`;
}

/**
 Builds the line that names one open call, in the words the watch names a stuck call with.

 @param openCall - the call that passed the limit

 @param openMilliseconds - how long it has been open

 @param limitMilliseconds - how long a call may stay open

 @param toolCalls - how many finished calls the limit came from

 @returns the line, without its line ending

 @example
 ```ts
 const line = overdueCallLineOf({ openCall, openMilliseconds: 660_000, limitMilliseconds: 600_000, toolCalls: 24, },);
 ```
 */
export function overdueCallLineOf({
  openCall,
  openMilliseconds,
  limitMilliseconds,
  toolCalls,
}: {
  readonly openCall: OpenToolCall;
  readonly openMilliseconds: number;
  readonly limitMilliseconds: number;
  readonly toolCalls: number;
},): string {
  return `STUCK? ${openCall.tool} open ${durationTextOf(openMilliseconds,)}, and ${percentTextOf(OPEN_CALL_PERCENTILE,)} of ${String(toolCalls,)} finished calls ended within ${durationTextOf(limitMilliseconds,)}; started ${durationTextOf(openCall.startedMilliseconds,)} into the run`;
}

/**
 Reads a call as the key the run's own naming counts it under: a call is named once, whatever the number of looks after it.

 @param openCall - the call

 @returns the key

 @example
 ```ts
 const key = keyOfCall(openCall,);
 ```
 */
function keyOfCall(openCall: OpenToolCall,): string {
  return `${openCall.tool}@${String(openCall.startedMilliseconds,)}`;
}

/**
 Starts naming the calls this run holds open past the limit.

 @param runsFolder - the folder the finished runs are read from, which is the runs folder the run folder belongs to

 @param runFolder - the folder this run writes to, which is where the line goes

 @param openCalls - the calls Pi has started and not ended, oldest first

 @param elapsedMilliseconds - how long this run has lasted, on the clock the feed records each call's start with

 @param now - where a look reads the time, which a test replaces so no look waits for a clock

 @param noteProblem - where the reason a look could not write its line goes

 @param readEvidence - how the finished runs are read, which a test replaces where it counts the readings rather than making a folder

 @param sayNamed - where a line saying what was named goes, which is this run's own standard error

 @param notifyOfNamedCall - how the desktop is told about a call this look names, which a test replaces so no test sends one

 @param reportRefusal - where a line about a notification that did not go out goes, which a test replaces so the suite's output
 stays its own

 @returns what to look with on every look of the run's watch

 @example
 ```ts
 const naming = startNamingOverdueCalls({ runsFolder: '/runs', runFolder: '/runs/a-1', openCalls: record.openCalls, elapsedMilliseconds: record.millisecondsSoFar, noteProblem: (problem) => record.note({ kind: 'problem', problem }), },);
 ```
 */
export function startNamingOverdueCalls({
  runsFolder,
  runFolder,
  openCalls,
  elapsedMilliseconds,
  now = Date.now,
  noteProblem,
  readEvidence = evidenceFromRunsFolder,
  sayNamed = sayTheCallPastTheLimit,
  notifyOfNamedCall = startNotificationOfNamedCall,
  reportRefusal = reportNotificationFailureOnStandardError,
}: OverdueCallNamingRequest,): OverdueCallNaming {
  /**
   The file the lines go to.
   */
  const file = join(
    runFolder,
    OVERDUE_CALL_FILE_NAME,
  );
  /**
   What the naming holds between looks: the limit it last read, the calls it named, and when it last asked the runs folder, so a
   folder holding no finished call yet is asked once per look interval rather than on every look.
   */
  const held: {
    evidence?: FinishedRunEvidence;
    named: Set<string>;
    askedAt?: number;
    failedAt?: number;
  } = { named: new Set(), };

  /**
   Reads the limit from the finished runs.

   A reading that was asked for and did not happen answers `false`: nothing is named on a limit that could not be read at this
   look, so a line never rests on a reading older than the call it names. A folder that could not be read is tried again once per
   look interval, never on every look.

   @param at - the time of this look

   @returns whether the finished runs answered
   */
  async function readTheLimit(at: number,): Promise<boolean> {
    if ((held.failedAt !== undefined) && ((at - held.failedAt) < LOOK_INTERVAL_MILLISECONDS)) {
      return false;
    }
    held.askedAt = at;
    try {
      held.evidence = await readEvidence({ runsFolder, },);
      delete held.failedAt;
      return true;
    }
    catch (error) {
      held.failedAt = at;
      noteProblem(`the finished runs under ${runsFolder} could not be read, so no call of this run is named as past a limit: ${String(error,)}`,);
      return false;
    }
  }

  return {
    look: async function look(): Promise<void> {
      /**
       The calls Pi has open now, and the time of this look.
       */
      const calls = openCalls();
      if (calls.length === 0) {
        return;
      }
      /**
       The calls already named, which is what keeps one call from being named twice.
       */
      const { named, } = held;
      /**
       The calls no look named yet, which are the only ones a line can be about.
       */
      const unnamed = calls.filter(function notNamedYet(call,) {
        /**
         The key this call is counted under.
         */
        const key = keyOfCall(call,);
        return !named.has(key,);
      },);
      if (unnamed.length === 0) {
        return;
      }
      /**
       The moment this look reads.
       */
      const at = now();
      /**
       What the last reading said.
       */
      const beforeThisLook = held.evidence;
      /**
       The limit that reading gave for an open call: a call inside it says nothing new, and a call past it may be past the limit the
       folder gives now, which only a reading can say.
       */
      const heldLimit = beforeThisLook?.openCallMilliseconds;
      if (heldLimit === undefined) {
        // A runs folder that gave no limit yet is asked once per look interval: a run that finishes meanwhile is what gives one, and
        // a run of this machine starts when the folder holds finished runs to size its turn cap from.
        if ((held.askedAt !== undefined) && ((at - held.askedAt) < LOOK_INTERVAL_MILLISECONDS)) {
          return;
        }
      }
      else if (!unnamed.some(function pastTheHeldLimit(call,) {
        return (elapsedMilliseconds() - call.startedMilliseconds) > heldLimit;
      },)) {
        return;
      }
      // The reading is the one that decides: a limit read when the call was younger would answer a question about another call.
      if (!await readTheLimit(at,)) {
        return;
      }
      /**
       What this look's own reading said.
       */
      const reading = held.evidence;
      /**
       How long a call may stay open, as the folder gives it: a folder holding no finished call sets none, and nothing is named.
       */
      const limit = reading?.openCallMilliseconds;
      if (limit === undefined) {
        return;
      }
      /**
       The lines of the calls that passed it.
       */
      const lines: string[] = [];
      /**
       The keys of those calls, which are counted as named once the file holds every one of the lines.
       */
      const keys: string[] = [];
      for (const call of unnamed) {
        /**
         How long the call has been open.
         */
        const openMilliseconds = elapsedMilliseconds() - call.startedMilliseconds;
        if (openMilliseconds <= limit) {
          continue;
        }
        lines.push(overdueCallLineOf({
          openCall: call,
          openMilliseconds,
          limitMilliseconds: limit,
          toolCalls: reading?.toolCalls ?? 0,
        },),);
        keys.push(keyOfCall(call,),);
      }
      if (lines.length === 0) {
        return;
      }
      try {
        await appendFile(
          file,
          `${lines.join('\n',)}\n`,
          { encoding: 'utf8', },
        );
      }
      catch (error) {
        held.failedAt = at;
        noteProblem(`the call past the limit could not be named in ${file}: ${String(error,)}`,);
        return;
      }
      for (const key of keys) {
        named.add(key,);
      }
      /**
       The run's own name, as the runs folder holds the folder these lines went into: the line the journal takes says which run it
       is about, since a journal is read across runs, and a desktop showing several runs has nothing else to tell them by either,
       because the folder's line never names the run.
       */
      const runName = basename(runFolder,);
      // The journal is told after the file holds the line, so a naming the folder could not keep is not one the journal claims, and
      // is told once per call, as the file is written once. Each line is independent of the others, so they are said together.
      try {
        await Promise.all(lines.map(async function sayOne(line,) {
          await sayNamed(`${runName}: ${line}`,);
        },),);
      }
      catch (error) {
        // A journal that will not take the line is no reason to end a run, which is what a throw here would do: the naming ends,
        // signals and steers nothing. What the folder holds stands, and the run's own record says what the journal did not get.
        noteProblem(`the call past the limit was named in ${file}, but the line about it did not reach this run's own journal: ${String(error,)}`,);
      }
      // The desktop is told after the run's own records hold the line, once per call, as the file is written once: a naming the
      // folder could not keep is not one a notification claims. The channel starts the delivery and returns, so a slow, refusing or
      // absent desktop cannot hold this look, which is the driver's only handle on the run meanwhile.
      for (const line of lines) {
        try {
          notifyOfNamedCall({
            runName,
            line,
          },);
        }
        catch (error) {
          // A channel that throws is a wiring fault rather than a desktop refusal, and neither may end or hold the run: the line
          // the folder holds stands, and one line on the run's standard error says what the desktop did not get.
          reportRefusal(`${runName}: the call named as open too long is in the run's folder, but this look could not hand it to the desktop: ${caughtValueText(error,)}`,);
        }
      }
    },
  };
}
