/**
 What one pass decides about one hook run: whether it moved, whether the end signal is due, and the two signals themselves.

 The decisions are here and the orchestration that walks every run of every session is next door, so each file answers one
 question: this one reads a set, compares it with the last reading it kept, and sends what the test calls for.

 Nothing here resolves a process number to a process. Every signal is sent only after the member's start time has been read
 again and found to be the one the run was judged by, so a number the kernel gave to another process in between is never
 signalled. What that leaves open is stated where the check is made.

 @module
 */

import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import { HOOK_RUN_QUIET_INTERVALS, } from './constants.ts';
import {
  NO_HOOK_RUN_CLAIM,
  type HookRunClaim,
} from './hook-run-claim.ts';
import {
  type HookRunMember,
  movedSince,
  stillTheSameProcess,
} from './hook-run-counters.ts';
import {
  endingLine,
  type RefusedSignal,
} from './hook-run-watch-line.ts';
import type {
  HookRunEnding,
  HookRunQuiet,
} from './types.ts';

/**
 Sends one signal to every member of a set that is still the same process, and answers the members it went to.

 The start time is read again immediately before each signal, which is the last moment this program looks at the process. The
 gap that leaves is the time between that read and the kernel taking the signal, in which the process could exit and the kernel
 give its number to another process; node exposes no handle on a process that closes it, so the read is the whole of the check.
 A signal that names a process which is already gone is ordinary here and is not an error.

 @param members - the processes the run was judged to hold
 
 @param signal - the signal, as node names it
 
 @param procRoot - directory of the proc filesystem
 
 @param ending - the signal boundary and the mode this pass runs in

 @returns the members the kernel took the signal for, and the ones it refused it for with the system's own words

 @example
 ```ts
 await signalMembers({ members, signal: 'SIGTERM', procRoot: '/proc', ending, },); // { sent: [...], refused: [] }
 ```
 */
export async function signalMembers({
  members,
  signal,
  procRoot,
  ending,
}: Readonly<{
  members: readonly HookRunMember[];
  signal: NodeJS.Signals;
  procRoot: string;
  ending: HookRunEnding;
}>,): Promise<Readonly<{
  sent: readonly HookRunMember[];
  refused: readonly RefusedSignal[]
}>> {
  /**
   The members the kernel took the signal for, and the ones it refused it for.
   */
  const outcome = await members.reduce(
    async function next(
      previous: Promise<Readonly<{
        sent: HookRunMember[];
        refused: RefusedSignal[]
      }>>,
      member: HookRunMember,
    ): Promise<Readonly<{
      sent: HookRunMember[];
      refused: RefusedSignal[]
    }>> {
    /**
     What the members before this one answered.
     */
      const so = await previous;
    // Each signal follows the read of its own member's start time, so this is one at a time by nature and not in parallel.
      if (!(await stillTheSameProcess({
        procRoot,
        member,
      },))) return so;
    /**
     What the kernel did with this member's signal.
     */
      const delivery = ending.send({
        pid: member.pid,
        signal,
      },);
      if (delivery.state === 'sent') {
        return {
          sent: [
            ...so.sent,
            member,
          ],
          refused: so.refused,
        };
      }
      if (delivery.state === 'refused') {
        return {
          sent: so.sent,
          refused: [
            ...so.refused,
            {
              member,
              reason: delivery.reason,
            },
          ],
        };
      }
      return so;
    },
    Promise.resolve({
      sent: [] as HookRunMember[],
      refused: [] as RefusedSignal[],
    },),
  );
  return outcome;
}

/**
 Builds the record of a run seen for the first time, whose counters at this reading are the baseline the next one is compared
 against.

 @param members - the set this pass read

 @returns the record of a run nothing is known of yet

 @example
 ```ts
 beginRun({ members, },); // { phase: 'watching', members, quiet: 0, told: '' }
 ```
 */
export function beginRun({ members }: Readonly<{ members: readonly HookRunMember[] }>,): HookRunQuiet {
  return {
    phase: 'watching',
    members,
    quiet: 0,
    told: '',
  };
}

/**
 Advances the record of one run that has not been signalled yet: whether it moved since the last reading, and whether it has
 now made no progress for long enough to be ended.

 @param previous - the run's record from the last pass
 
 @param members - the set this pass read
 
 @param sessionPid - the session the run belongs to
 
 @param ending - the signal boundary and the mode this pass runs in
 
 @param procRoot - directory of the proc filesystem
 
 @param l - logger of the watch
 
 @param claim - what the run says of itself as one that decides whether a call may run, or that it says nothing
 
 @param runAgeMs - how long the run's own process has lived, in milliseconds

 @returns the run's record for the next pass

 @example
 ```ts
 await advanceRun({ previous, members, sessionPid: 4000, ending, procRoot: '/proc', l, claim: NO_HOOK_RUN_CLAIM, runAgeMs: 6_000, },);
 ```
 */
export async function advanceRun({
  previous,
  members,
  sessionPid,
  ending,
  procRoot,
  l,
  claim,
  runAgeMs,
}: Readonly<{
  previous: HookRunQuiet;
  members: readonly HookRunMember[];
  sessionPid: number;
  ending: HookRunEnding;
  procRoot: string;
  l: Logger;
  claim: HookRunClaim | typeof NO_HOOK_RUN_CLAIM;
  runAgeMs: number;
}>,): Promise<HookRunQuiet> {
  /**
   The first member, which names the run in a line; every set holds at least the run's own process.
   */
  const [run,] = members;
  if (run === undefined) throw new Error('a hook run was read with no process of its own',);
  // The end signal has gone out, or would have in the report mode, and this pass has already sent the one that cannot be
  // refused from the record alone, which is why this carries the record forward and signals nothing itself.
  if (previous.phase === 'stopping') {
    return {
      ...previous,
      members,
    };
  }
  /**
   How many intervals in a row, with the one this pass closes, nothing of the run moved.
   */
  const quiet = movedSince({
    previous: previous.members,
    current: members,
  },)
    ? 0
    : (previous.quiet + 1);
  if (quiet < HOOK_RUN_QUIET_INTERVALS) {
    return {
      phase: 'watching',
      members,
      quiet,
      told: '',
    };
  }
  // A deciding run is left alone until its own bound is over and one further watcher interval has passed, so a hook that
  // answers when its bound ends has its refusal written and its process seen gone before the watcher would end it.
  if ((claim !== NO_HOOK_RUN_CLAIM) && (runAgeMs < (claim.deadlineMs + ending.intervalMs))) {
    return {
      phase: 'watching',
      members,
      quiet,
      told: '',
    };
  }
  /**
   The clause a deciding run that stood past its bound adds to its line, when its claim named one.
   */
  const unjudged = claim === NO_HOOK_RUN_CLAIM ? {} : { unjudgedDeadlineMs: claim.deadlineMs, };
  /**
   The members the kernel took the end signal for, or every member of the set in the mode that only reports.
   */
  const signalled = ending.mode === 'end'
    ? await signalMembers({
      members,
      signal: 'SIGTERM',
      procRoot,
      ending,
    },)
    : {
      sent: members,
      refused: [],
    };
  /**
   The one line the run gets: what was sent, or what would have been.
   */
  const line = endingLine({
    kind: ending.mode === 'end' ? 'ended' : 'would-end',
    sessionPid,
    run,
    intervals: quiet,
    intervalMs: ending.intervalMs,
    members: signalled.sent,
    signal: 'SIGTERM',
    refused: signalled.refused,
    ...unjudged,
  },);
  if (ending.mode === 'end') l.warn(line,);
  else l.info(line,);
  return {
    phase: 'stopping',
    members,
    quiet,
    stopped: signalled.sent,
    reinforced: false,
    told: '',
    sessionPid,
    program: run.program,
    ...unjudged,
  };
}

/**
 Sends the signal that cannot be refused to every member a run's end signal went to that is still the same process, once, and
 says so in one line.

 The record alone answers this, not a reading of the session: a member that outlives the run's own process is still a member
 of the set the watcher judged, and the run is no longer a hook run of any session once its own process is gone, so a pass that
 waited for a fresh reading would leave that member running.

 
 @param record - the run's record, whose `stopped` names the set the end signal went to
 
 @param ending - the signal boundary and the mode this pass runs in
 
 @param procRoot - directory of the proc filesystem
 
 @param l - logger of the watch

 @returns the record for the next pass, marked as reinforced

 @example
 ```ts
 await escalateStopping({ record, ending, procRoot: '/proc', l, },);
 ```
 */
export async function escalateStopping({
  record,
  ending,
  procRoot,
  l,
}: Readonly<{
  record: Extract<HookRunQuiet, { phase: 'stopping' }>;
  ending: HookRunEnding;
  procRoot: string;
  l: Logger;
}>,): Promise<HookRunQuiet> {
  // One line per run: a member that stood through the kill is left to the age alert and is not told of again here.
  if (record.reinforced) return record;
  /**
   The record this pass leaves, which is the previous one marked as reinforced.
   */
  const reinforced: HookRunQuiet = {
    ...record,
    reinforced: true,
  };
  if (record.stopped
    .length
    === 0) return reinforced;
  /**
   The members the kill went to, or every member the end signal went to in the mode that only reports.
   */
  const killed = ending.mode === 'end'
    ? await signalMembers({
      members: record.stopped,
      signal: 'SIGKILL',
      procRoot,
      ending,
    },)
    : {
      sent: record.stopped,
      refused: [],
    };
  if ((killed.sent
    .length
    === 0) && (killed.refused
      .length
      === 0)) return reinforced;
  /**
   The one line the run gets for the signal that cannot be refused.
   */
  const line = endingLine({
    kind: ending.mode === 'end' ? 'killed' : 'would-kill',
    sessionPid: record.sessionPid,
    run: {
      pid: record.members[0]
        ?.pid
        ?? record.stopped[0]
          ?.pid
        ?? 0,
      startTicks: record.members[0]
        ?.startTicks
        ?? 0,
      program: record.program,
      bytes: 0,
      cpuTicks: 0,
    },
    intervals: record.quiet,
    intervalMs: ending.intervalMs,
    members: killed.sent,
    signal: 'SIGKILL',
    refused: killed.refused,
    ...(record.unjudgedDeadlineMs === undefined ? {} : { unjudgedDeadlineMs: record.unjudgedDeadlineMs, }),
  },);
  if (ending.mode === 'end') l.warn(line,);
  else l.info(line,);
  return reinforced;
}
