/**
 The watcher's watch over the hook runs of every Claude Code session: what each run is made of, whether anything of it moved
 across two of the watcher's own intervals, and the two signals that end the run which did not.

 The test is the session's determination of 2026-12-04, and it owns no threshold: a run makes no progress when, across two of
 the watcher's own intervals in a row, no counter moved of the run or of any descendant of it alive at the reading
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "A hook run makes no progress when nothing of it moved across two of the watcher's own intervals"). The count of two cites the
 measurement of real hook runs on this host (`doc/measurement-of-the-progress-real-hook-runs-make-2026-12-04.md`): with one
 interval one run of the 1,011 would have been ended, with two none.

 How a run is ended: the ordinary end signal to every member of the set on the pass that judged it, and on the watcher's next
 pass the signal that cannot be refused to each member that is still the same process. There is no wait of the watcher's own
 and no number of seconds: the watcher's interval is the only clock.

 Nothing here resolves a process number to a process. Every signal is sent through the ending the caller hands in, and only
 after the member's start time has been read again and found to be the one the run was judged by, so a number the kernel gave
 to another process in between is never signalled. What that leaves open is stated where the check is made.

 @module
 */

import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import { HOOK_RUN_QUIET_INTERVALS, } from './constants.ts';
import {
  type HookRunMember,
  membersText,
  movedSince,
  quietText,
  readHookRunMembers,
  stillTheSameProcess,
} from './hook-run-counters.ts';
import type {
  ProcessEntry,
  ProcessTable,
} from './process-table.ts';
import type {
  HookRunEnding,
  HookRunQuiet,
  HookRunWatch,
  SessionReading,
} from './types.ts';

/**
 Names the streak of one run: its process id and start time, so a run that ends and a later run the same number is given to
 are two records and never one.

 @param pid - the run's process id
 
 @param startTicks - the run's start time in clock ticks since boot

 @returns the key the run's record is kept under

 @example
 ```ts
 runKey({ pid: 4010, startTicks: 918_273, },); // '4010:918273'
 ```
 */
export function runKey({
  pid,
  startTicks,
}: Readonly<{
  pid: number;
  startTicks: number;
}>,): string {
  return `${String(pid,)}:${String(startTicks,)}`;
}

/**
 Builds the one line a run that made no progress gets, so a person reading the journal learns which session, which process and
 why.

 @param kind - whether the run was ended or would be, and whether this is the ordinary end signal or the one that cannot be
 refused
 
 @param sessionPid - the Claude Code session the run belongs to
 
 @param run - the run as a member: its process id and its program
 
 @param intervals - how many of the watcher's intervals in a row nothing moved
 
 @param intervalMs - milliseconds between two passes
 
 @param members - the processes that were signalled, or would be
 
 @param signal - the signal, as node names it

 @returns the line

 @example
 ```ts
 endingLine({ kind: 'would-end', sessionPid: 4000, run: node, intervals: 2, intervalMs: 2_000, members: [node], signal: 'SIGTERM', },);
 // 'HOOK-RUN-WOULD-END session 4000 run 4010 (node) made no progress for 2 intervals of 2000 ms; would send SIGTERM to 1 process: 4010 (node)'
 ```
 */
export function endingLine({
  kind,
  sessionPid,
  run,
  intervals,
  intervalMs,
  members,
  signal,
}: Readonly<{
  kind: 'ended' | 'would-end' | 'killed' | 'would-kill';
  sessionPid: number;
  run: HookRunMember;
  intervals: number;
  intervalMs: number;
  members: readonly HookRunMember[];
  signal: NodeJS.Signals;
}>,): string {
  /**
   The event name the line starts with, which is the mode's own word.
   */
  const event = `HOOK-RUN-${kind.toUpperCase()}`;
  /**
   What the run did or would do with the signal.
   */
  const action = (kind === 'ended') || (kind === 'killed') ? 'sent' : 'would send';
  /**
   How many processes the signal went to, in the words the count needs.
   */
  const counted = `${String(members.length,)} ${members.length === 1 ? 'process' : 'processes'}`;
  /**
   The why: a run that moved nothing across the intervals, or one that stood through the end signal.
   */
  const why = (kind === 'ended') || (kind === 'would-end')
    ? `made no progress for ${quietText({
      intervals,
      intervalMs,
    },)}`
    : 'was still the same process one interval after SIGTERM';
  return `${event} session ${String(sessionPid,)} run ${String(run.pid,)} (${run.program}) ${why}; `
    + `${action} ${signal} to ${counted}: ${membersText(members,)}`;
}

/**
 Builds the line of a run the watcher cannot tell anything about, which it never ends.

 @param sessionPid - the Claude Code session the run belongs to
 
 @param run - the run as a member: its process id and its program
 
 @param reason - the file that refused and the system error it gave

 @returns the line

 @example
 ```ts
 cannotTellLine({ sessionPid: 4000, run: node, reason: 'process 4012: EACCES', },);
 // 'HOOK-RUN-CANNOT-TELL session 4000 run 4010 (node): process 4012: EACCES; its progress cannot be told, so it is not ended'
 ```
 */
export function cannotTellLine({
  sessionPid,
  run,
  reason,
}: Readonly<{
  sessionPid: number;
  run: HookRunMember;
  reason: string;
}>,): string {
  return `HOOK-RUN-CANNOT-TELL session ${String(sessionPid,)} run ${String(run.pid,)} (${run.program}): ${reason}; `
    + 'its progress cannot be told, so it is not ended';
}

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

 @returns the members still the same process, which are the ones the signal went to

 @example
 ```ts
 await signalMembers({ members, signal: 'SIGTERM', procRoot: '/proc', ending, },);
 ```
 */
export function signalMembers({
  members,
  signal,
  procRoot,
  ending,
}: Readonly<{
  members: readonly HookRunMember[];
  signal: NodeJS.Signals;
  procRoot: string;
  ending: HookRunEnding;
}>,): Promise<readonly HookRunMember[]> {
  return members.reduce(
    async function next(
      previous: Promise<readonly HookRunMember[]>,
      member: HookRunMember,
    ): Promise<readonly HookRunMember[]> {
    /**
     The members signalled so far.
     */
      const same = await previous;
    // Each signal follows the read of its own member's start time, so this is one at a time by nature and not in parallel.
      if (!(await stillTheSameProcess({
        procRoot,
        member,
      },))) return same;
      ending.send({
        pid: member.pid,
        signal,
      },);
      return [
        ...same,
        member,
      ];
    },
    Promise.resolve<readonly HookRunMember[]>([],),
  );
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

 @returns the run's record for the next pass

 @example
 ```ts
 await advanceRun({ previous, members, sessionPid: 4000, ending, procRoot: '/proc', l, },);
 ```
 */
async function advanceRun({
  previous,
  members,
  sessionPid,
  ending,
  procRoot,
  l,
}: Readonly<{
  previous: HookRunQuiet;
  members: readonly HookRunMember[];
  sessionPid: number;
  ending: HookRunEnding;
  procRoot: string;
  l: Logger;
}>,): Promise<HookRunQuiet> {
  /**
   The first member, which names the run in a line; every set holds at least the run's own process.
   */
  const [run,] = members;
  if (run === undefined) throw new Error('a hook run was read with no process of its own',);
  // The end signal has gone out, or would have in the report mode: the next pass is the one that cannot be refused.
  if (previous.phase === 'stopping') {
    return reinforce({
      previous,
      members,
      sessionPid,
      run,
      ending,
      procRoot,
      l,
    },);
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
  /**
   The members the end signal went to, or every member of the set in the mode that only reports.
   */
  const signalled = ending.mode === 'end'
    ? await signalMembers({
      members,
      signal: 'SIGTERM',
      procRoot,
      ending,
    },)
    : members;
  /**
   The one line the run gets: what was sent, or what would have been.
   */
  const line = endingLine({
    kind: ending.mode === 'end' ? 'ended' : 'would-end',
    sessionPid,
    run,
    intervals: quiet,
    intervalMs: ending.intervalMs,
    members: signalled,
    signal: 'SIGTERM',
  },);
  if (ending.mode === 'end') l.warn(line,);
  else l.info(line,);
  return {
    phase: 'stopping',
    members,
    quiet,
    stopped: signalled,
    reinforced: false,
    told: '',
  };
}

/**
 Sends the signal that cannot be refused to every member of a run that was signalled on an earlier pass and is still the same
 process, once, and says so in one line.

 @param previous - the run's record, whose `stopped` names the set the end signal was sent to
 
 @param members - the set this pass read
 
 @param sessionPid - the session the run belongs to
 
 @param run - the run's own process, which names it in the line
 
 @param ending - the signal boundary and the mode this pass runs in
 
 @param procRoot - directory of the proc filesystem
 
 @param l - logger of the watch

 @returns the run's record for the next pass

 @example
 ```ts
 await reinforce({ previous, members, sessionPid: 4000, run, ending, procRoot: '/proc', l, },);
 ```
 */
async function reinforce({
  previous,
  members,
  sessionPid,
  run,
  ending,
  procRoot,
  l,
}: Readonly<{
  previous: Extract<HookRunQuiet, { phase: 'stopping' }>;
  members: readonly HookRunMember[];
  sessionPid: number;
  run: HookRunMember;
  ending: HookRunEnding;
  procRoot: string;
  l: Logger;
}>,): Promise<HookRunQuiet> {
  /**
   The record this pass leaves, which is the previous one with this pass's set and the reinforcement marked.
   */
  const record: HookRunQuiet = {
    ...previous,
    members,
    reinforced: true,
  };
  // One line per run: a member that stood through the kill is left to the age alert and is not told of again here.
  if (previous.reinforced) return record;
  /**
   The members the end signal went to that are still the same process now.
   */
  const survivors = previous.stopped
    .filter(function stillThere(member,): boolean {
      return members.some(function sameProcess(current,): boolean {
        return (current.pid === member.pid) && (current.startTicks === member.startTicks);
      },);
    },);
  if (survivors.length === 0) return record;
  /**
   The members the kill went to, or every survivor in the mode that only reports.
   */
  const killed = ending.mode === 'end'
    ? await signalMembers({
      members: survivors,
      signal: 'SIGKILL',
      procRoot,
      ending,
    },)
    : survivors;
  if (killed.length === 0) return record;
  /**
   The one line the run gets for the signal that cannot be refused.
   */
  const line = endingLine({
    kind: ending.mode === 'end' ? 'killed' : 'would-kill',
    sessionPid,
    run,
    intervals: previous.quiet,
    intervalMs: ending.intervalMs,
    members: killed,
    signal: 'SIGKILL',
  },);
  if (ending.mode === 'end') l.warn(line,);
  else l.info(line,);
  return record;
}

/**
 Watches every hook run this pass judged, and ends the ones that made no progress across two of the watcher's own intervals.

 @param state - the records of the runs an earlier pass judged
 
 @param readings - what this pass saw of every session, which names the runs it judged
 
 @param table - the process table this pass read, which names each run's descendants
 
 @param procRoot - directory of the proc filesystem
 
 @param ending - the signal boundary and the mode this pass runs in
 
 @param l - logger of the pass

 @returns the records for the next pass, keyed by process id and start time, holding no run this pass did not judge

 @example
 ```ts
 state.hookRuns = await watchHookRuns({ state: state.hookRuns, readings, table, procRoot, ending, l, },);
 ```
 */
export async function watchHookRuns({
  state,
  readings,
  table,
  procRoot,
  ending,
  l,
}: Readonly<{
  state: HookRunWatch;
  readings: readonly SessionReading[];
  table: ProcessTable;
  procRoot: string;
  ending: HookRunEnding;
  l: Logger;
}>,): Promise<HookRunWatch> {
  /**
   Logger tagged with this function.
   */
  const hl = tagged({
    tag: watchHookRuns.name,
    l,
  },);
  /**
   Every run this pass judged, each with the session it belongs to.
   */
  const judged = readings.flatMap(function runsOf(reading,): readonly JudgedRun[] {
    return reading.judgedRuns
      .map(function withSession(run,): JudgedRun {
        return {
          sessionPid: reading.pid,
          run,
        };
      },);
  },);
  /**
   The record of every one of them, read and judged in parallel because no run's reading depends on another's.
   */
  const records = await Promise.all(judged.map(function watchOne(one,): Promise<readonly [
    string,
    HookRunQuiet
  ]> {
    return watchOneRun({
      judged: one,
      state,
      table,
      procRoot,
      ending,
      l: hl,
    },);
  },),);
  return Object.fromEntries(records,);
}

/**
 One hook run this pass judged, with the session it belongs to.
 */
type JudgedRun = Readonly<{
  /**
   Process id of the session that started the run.
   */
  sessionPid: number;
  /**
   The run, as the process table named it.
   */
  run: ProcessEntry;
}>;

/**
 Watches one hook run of this pass: reads its set, records what moved since the last pass, and ends it when the test says so.

 @param judged - the run and the session it belongs to
 
 @param state - the records of the runs an earlier pass judged
 
 @param table - the process table this pass read
 
 @param procRoot - directory of the proc filesystem
 
 @param ending - the signal boundary and the mode this pass runs in
 
 @param l - logger of the watch

 @returns the run's key and the record for the next pass

 @example
 ```ts
 await watchOneRun({ judged: { sessionPid: 4000, run, }, state, table, procRoot: '/proc', ending, l, },);
 ```
 */
async function watchOneRun({
  judged,
  state,
  table,
  procRoot,
  ending,
  l,
}: Readonly<{
  judged: JudgedRun;
  state: HookRunWatch;
  table: ProcessTable;
  procRoot: string;
  ending: HookRunEnding;
  l: Logger;
}>,): Promise<readonly [
  string,
  HookRunQuiet
]> {
  /**
   Key this run's record is kept under.
   */
  const key = runKey({
    pid: judged.run
      .pid,
    startTicks: judged.run
      .startTicks,
  },);
  /**
   The run's record from an earlier pass, absent the first time the run is seen.
   */
  const previous = state[key];
  /**
   What this pass read of the run's set.
   */
  const read = await readHookRunMembers({
    procRoot,
    table,
    run: judged.run,
  },);
  if (read.state === 'unreadable') {
    // Nothing is judged of a run one of whose processes cannot be read, so it is named once and left alone.
    if (previous?.told !== read.reason) {
      l.warn(cannotTellLine({
        sessionPid: judged.sessionPid,
        run: {
          pid: judged.run
            .pid,
          startTicks: judged.run
            .startTicks,
          program: judged.run
            .comm,
          bytes: 0,
          cpuTicks: 0,
        },
        reason: read.reason,
      },),);
    }
    return [
      key,
      {
        phase: 'watching',
        members: [],
        quiet: 0,
        told: read.reason,
      },
    ];
  }
  if (previous === undefined) return [
    key,
    beginRun({ members: read.members, },),
  ];
  return [
    key,
    await advanceRun({
      previous,
      members: read.members,
      sessionPid: judged.sessionPid,
      ending,
      procRoot,
      l,
    },),
  ];
}
