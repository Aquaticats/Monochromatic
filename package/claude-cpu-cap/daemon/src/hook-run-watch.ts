/**
 The watcher's watch over the hook runs of every Claude Code session: what each run is made of, whether anything of it moved
 across two of the watcher's own intervals, and the two signals that end the run which did not.

 The test is the session's determination of 2026-12-04, and it owns no threshold: a run makes no progress when, across two of
 the watcher's own intervals in a row, no counter moved of the run or of any descendant of it alive at the reading
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "A hook run makes no progress when nothing of it moved across two of the watcher's own intervals"). The count of two cites the
 measurement of real hook runs on this host (`doc/measurement-of-the-progress-real-hook-runs-make-2026-12-04.md`): with one
 interval one run of the 1,011 would have been ended, with two none.

 How a run is ended, and the check that keeps a signal from a process the watcher did not judge, are in
 `hook-run-watch-decisions.ts`; this module walks every run of every session and keeps the record each one's next pass reads.

 One record outlives the reading that made it, on purpose: a run whose end signal went out is escalated from its record alone on
 the next pass, so a member that outlives the run's own process is still sent the signal that cannot be refused. A record is
 kept no longer than that, and one whose run this pass did not judge is dropped, which is what ends an episode.

 @module
 */

import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import { MS_PER_SECOND, } from './constants.ts';
import { readHookRunClaim, } from './hook-run-claim.ts';
import {
  type HookRunMember,
  readHookRunMembers,
} from './hook-run-counters.ts';
import {
  advanceRun,
  beginRun,
  escalateStopping,
} from './hook-run-watch-decisions.ts';
import { cannotTellLine, } from './hook-run-watch-line.ts';
import {
  ageSecondsOf,
  type ProcessEntry,
  type ProcessTable,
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
 Watches every hook run this pass judged, and ends the ones that made no progress across two of the watcher's own intervals.

 @param state - the records a pass before this one left

 @param readings - what this pass saw of every session, which names the runs it judged
 
 @param table - the process table this pass read, which names each run's descendants
 
 @param procRoot - directory of the proc filesystem
 
 @param ending - the signal boundary and the mode this pass runs in
 
 @param l - logger of the pass
 
 @param claimsDir - folder deciding hook runs write their claims to

 @returns the records for the next pass, keyed by process id and start time, holding no run this pass did not judge

 @example
 ```ts
 state.hookRuns = await watchHookRuns({ state: state.hookRuns, readings, table, procRoot, ending, l, claimsDir, },);
 ```
 */
export async function watchHookRuns({
  state,
  readings,
  table,
  procRoot,
  ending,
  l,
  claimsDir,
}: Readonly<{
  state: HookRunWatch;
  readings: readonly SessionReading[];
  table: ProcessTable;
  procRoot: string;
  ending: HookRunEnding;
  l: Logger;
  claimsDir: string;
}>,): Promise<HookRunWatch> {
  /**
   Logger tagged with this function.
   */
  const hl = tagged({
    tag: watchHookRuns.name,
    l,
  },);
  /**
   This pass's records, which start as the ones a pass before it left, with every record waiting for the signal that cannot
   be refused escalated now, before anything this pass reads: a run whose own process is gone still has members whose signal
   cannot be refused.
   */
  const escalated = await Promise.all(Object.keys(state,)
    .map(async function escalateOne(key,): Promise<readonly [
      string,
      HookRunQuiet
    ]> {
      /**
       The record a pass before this one left, which the key names.
       */
      const record = state[key];
      if (record === undefined) throw new Error(`no record is kept under ${key}`,);
      if ((record.phase !== 'stopping') || record.reinforced) return [
        key,
        record,
      ];
      return [
        key,
        await escalateStopping({
          record,
          ending,
          procRoot,
          l: hl,
        },),
      ];
    },),);
  /**
   The records this pass leaves so far.
   */
  const next: Record<string, HookRunQuiet> = Object.fromEntries(escalated,);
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
      records: next,
      table,
      procRoot,
      ending,
      l: hl,
      claimsDir,
    },);
  },),);
  for (const [key, record,] of records) next[key] = record;
  /**
   The runs this pass judged, by key, so a record whose run is no longer judged is told from one that is.
   */
  const judgedKeys = new Set(records.map(function keyOf(record,): string {
    return record[0];
  },),);
  /**
   The records this pass leaves: the ones its runs were judged under, and the ones a pass before it sent the end signal for and
   this pass could not escalate, whose members are still to be killed. Every other record is dropped, which is what ends an
   episode: the run is gone, or it stopped looking like a hook run, and nothing of it is left to watch.
   */
  const kept: Record<string, HookRunQuiet> = {};
  for (const [key, record,] of Object.entries(next,)) {
    /**
     Whether this record is one a pass before this one left waiting for the signal that cannot be refused.
     */
    const awaitingItsKill = (record.phase === 'stopping') && (!record.reinforced);
    if ((!judgedKeys.has(key,)) && (!awaitingItsKill)) continue;
    kept[key] = record;
  }
  return kept;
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
 
 @param records - this pass's records so far, which hold the record of every run a pass before this one left

 @param table - the process table this pass read
 
 @param procRoot - directory of the proc filesystem
 
 @param ending - the signal boundary and the mode this pass runs in
 
 @param l - logger of the watch
 
 @param claimsDir - folder deciding hook runs write their claims to

 @returns the run's key and the record for the next pass

 @example
 ```ts
 await watchOneRun({ judged: { sessionPid: 4000, run, }, records, table, procRoot: '/proc', ending, l, claimsDir, },);
 ```
 */
async function watchOneRun({
  judged,
  records,
  table,
  procRoot,
  ending,
  l,
  claimsDir,
}: Readonly<{
  judged: JudgedRun;
  records: HookRunWatch;
  table: ProcessTable;
  procRoot: string;
  ending: HookRunEnding;
  l: Logger;
  claimsDir: string;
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
  const previous = records[key];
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
    if ((previous === undefined) || (previous.told !== read.reason)) {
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
  /**
   What the run says of itself as one that decides whether a call may run, or that it says nothing.
   */
  const claim = await readHookRunClaim({
    claimsDir,
    pid: judged.run
      .pid,
    startTicks: judged.run
      .startTicks,
  },);
  /**
   How long the run's own process has lived, in milliseconds, which places it against the bound its claim names.
   */
  const runAgeMs = ageSecondsOf({
    table,
    entry: judged.run,
  },) * MS_PER_SECOND;
  return [
    key,
    await advanceRun({
      previous,
      members: read.members,
      sessionPid: judged.sessionPid,
      ending,
      procRoot,
      l,
      claim,
      runAgeMs,
    },),
  ];
}
