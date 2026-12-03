/**
 What one pass reads of a Claude Code session, and how each of its kinds stands against its limit.

 A hook run is told from a build or a test the session started by two properties together, both measured on this host at
 2026-12-02T22:59 to 23:03 over four sessions:

 - it is a direct child of the session, and it is not in the tool cgroup, where Claude Code runs every command a session
   starts and caps what it may hold; and
 - it started 60 seconds or more after the session did, because the two standing servers a session starts with appear within
   3 seconds of it.

 What cannot be told is left out of the age test and never alerts by age: a child whose `cgroup` line cannot be read, or any
 child at all on a host whose tool cgroup directory does not exist, which is a host where a tool command would look like a hook
 run. A standing server that starts late reads as a hook run, which is the known false positive of this test.

 @module
 */

import {
  ABSENT,
  CLOCK_TICKS_PER_SECOND,
  HOOK_RUN_START_OFFSET_SECONDS,
} from './constants.ts';
import {
  ageSecondsOf,
  descendantsOf,
  mibOf,
  type ProcessDetails,
  type ProcessEntry,
  type ProcessTable,
} from './process-table.ts';
import type { SessionKind, } from './session-kinds.ts';
import type {
  SessionLimits,
  SessionReading,
} from './types.ts';

//region Naming one session's streak

/**
 Names the streak of one session and one kind: the process id and start ticks tell one session from a later one that reuses
 the process id, so a restarted session is a new episode with alerts of its own.

 @param pid - the session's process id

 @param startTicks - the session's start time in clock ticks since boot

 @param kind - what the limit is about

 @returns the key its streak is kept under

 @example
 ```ts
 sessionKey({ pid: 4242, startTicks: 918_273, kind: 'processes', },); // '4242:918273:processes'
 ```
 */
export function sessionKey({
  pid,
  startTicks,
  kind,
}: Readonly<{
  pid: number;
  startTicks: number;
  kind: SessionKind;
}>,): string {
  return `${String(pid,)}:${String(startTicks,)}:${kind}`;
}

//endregion Naming one session's streak

//region Reading one session

/**
 Tells whether one process is outside the tool cgroup, the part of a session with no memory limit of Claude Code's over it.

 The whole cgroup path is compared, by component, not its last: a process in a cgroup nested below the tool cgroup is still
 capped by it, and a scope a tool command started with `systemd-run --scope` sits beside it, which is outside.

 @param details - what the pass read of the process

 @param toolCgroupLeaf - last component of the tool cgroup's path, `claude-code-bash` on this host

 @returns whether the process is outside that cgroup

 @example
 ```ts
 isOutsideToolCgroup({ details: { residentKb: 4_096, cgroupPath: '/user.slice/.../claude-code-bash', program: 'bash', }, toolCgroupLeaf: 'claude-code-bash', },); // false
 ```
 */
export function isOutsideToolCgroup({
  details,
  toolCgroupLeaf,
}: Readonly<{
  details: ProcessDetails;
  toolCgroupLeaf: string;
}>,): boolean {
  if (details.cgroupPath === ABSENT) return true;
  return !details.cgroupPath
    .split('/',)
    .includes(toolCgroupLeaf,);
}

/**
 Tells whether a direct child of a session can be judged a hook run: outside the tool cgroup, its `cgroup` line readable, and
 started after the session by the offset a standing server is not.

 @param entry - the child, as its `stat` line reported it

 @param details - what the pass read of the child

 @param session - the Claude Code process it belongs to

 @param toolCgroupLeaf - last component of the tool cgroup's path

 @param canTellHookRuns - whether this host has the tool cgroup at all

 @returns whether the child is judged by its age

 @example
 ```ts
 isHookRun({ entry: child, details, session, toolCgroupLeaf: 'claude-code-bash', canTellHookRuns: true, },); // true for a hook run 300 s into a session
 ```
 */
export function isHookRun({
  entry,
  details,
  session,
  toolCgroupLeaf,
  canTellHookRuns,
}: Readonly<{
  entry: ProcessEntry;
  details: ProcessDetails;
  session: ProcessEntry;
  toolCgroupLeaf: string;
  canTellHookRuns: boolean;
}>,): boolean {
  if (!canTellHookRuns) return false;
  // A cgroup line that could not be read says nothing about the process, so its age is never judged.
  if (details.cgroupPath === ABSENT) return false;
  if (!isOutsideToolCgroup({
    details,
    toolCgroupLeaf,
  },)) return false;
  return ((entry.startTicks - session.startTicks) / CLOCK_TICKS_PER_SECOND) >= HOOK_RUN_START_OFFSET_SECONDS;
}

/**
 Sums the resident memory of some processes.

 @param details - what the pass read of them, by process id

 @param pids - the processes to sum

 @returns their summed resident memory in MiB

 @example
 ```ts
 residentOf({ details, pids: [4243, 4244,], },); // 66.7
 ```
 */
export function residentOf({
  details,
  pids,
}: Readonly<{
  details: ReadonlyMap<number, ProcessDetails>;
  pids: readonly number[];
}>,): number {
  return mibOf(pids.reduce(
    function sumResident(
      sum,
      pid,
    ): number {
      return sum + (details.get(pid,)
        ?.residentKb
        ?? 0);
    },
    0,
  ),);
}

/**
 One direct child of a session the age test judges a hook run, with what the pass read of it.
 */
type HookCandidate = Readonly<{
  /**
   The child, as its `stat` line reported it.
   */
  entry: ProcessEntry;
  /**
   What the pass read of the child.
   */
  details: ProcessDetails;
  /**
   How long it has lived, in seconds.
   */
  ageSeconds: number;
}>;

/**
 Reads what one pass sees of one session: its descendants, their memory, and its oldest hook run.

 @param table - the process table this pass read

 @param details - what this pass read of the descendants, by process id

 @param session - the Claude Code process

 @param toolCgroupLeaf - last component of the tool cgroup's path, `claude-code-bash` on this host

 @param canTellHookRuns - whether this host has the tool cgroup that tells a tool command from a hook run

 @returns what the pass saw of that session

 @example
 ```ts
 readingOf({ table, details, session, toolCgroupLeaf: 'claude-code-bash', canTellHookRuns: true, },);
 ```
 */
export function readingOf({
  table,
  details,
  session,
  toolCgroupLeaf,
  canTellHookRuns,
}: Readonly<{
  table: ProcessTable;
  details: ReadonlyMap<number, ProcessDetails>;
  session: ProcessEntry;
  toolCgroupLeaf: string;
  canTellHookRuns: boolean;
}>,): SessionReading {
  /**
   Every descendant of the session, of every depth.
   */
  const descendants = descendantsOf({
    table,
    pid: session.pid,
  },);
  /**
   The descendants outside the tool cgroup, the ones no memory limit of Claude Code's stands over.
   */
  const outside = descendants.filter(function isOutside(pid,): boolean {
    /**
     What the pass read of that descendant.
     */
    const detail = details.get(pid,);
    if (detail === undefined) return true;
    return isOutsideToolCgroup({
      details: detail,
      toolCgroupLeaf,
    },);
  },);
  /**
   The session's direct children that are in the table.
   */
  const children = (table.childrenOf
    .get(session.pid,)
    ?? [])
    .map(function toEntry(pid,) {
      return table.processes
        .get(pid,);
    },)
    .filter(function isPresent(entry,): entry is ProcessEntry {
      return entry !== undefined;
    },);
  /**
   The children the age test judges hook runs, each with what the pass read of it and how long it has lived.
   */
  const hookRuns: HookCandidate[] = [];
  for (const child of children) {
    /**
     What the pass read of that child.
     */
    const detail = details.get(child.pid,);
    if (detail === undefined) continue;
    if (!isHookRun({
      entry: child,
      details: detail,
      session,
      toolCgroupLeaf,
      canTellHookRuns,
    },)) continue;
    hookRuns.push({
      entry: child,
      details: detail,
      ageSeconds: ageSecondsOf({
        table,
        entry: child,
      },),
    });
  }
  /**
   The oldest hook run, or nothing when none could be told.
   */
  const [oldest,] = hookRuns.toSorted(function oldestFirst(
    left: HookCandidate,
    right: HookCandidate,
  ): number {
    return right.ageSeconds - left.ageSeconds;
  },);
  /**
   What the pass saw, before the hook run of a session that has one is added.
   */
  const reading: SessionReading = {
    pid: session.pid,
    startTicks: session.startTicks,
    processes: descendants.length,
    residentMib: residentOf({
      details,
      pids: descendants,
    },),
    outsideToolProcesses: outside.length,
    outsideToolResidentMib: residentOf({
      details,
      pids: outside,
    },),
  };
  if (oldest === undefined) return reading;
  /**
   The process of the oldest hook run, what the pass read of it, and its age.
   */
  const {
    entry,
    details: hookDetails,
    ageSeconds,
  } = oldest;
  /**
   The program the hook run is, by its executable's base name, or the kernel's own name for it.
   */
  const program = hookDetails?.program ?? ABSENT;
  return {
    ...reading,
    oldestHookRun: {
      pid: entry.pid,
      program: program === ABSENT ? entry.comm : program,
      ageSeconds,
    },
  };
}

//endregion Reading one session

//region Judging a reading

/**
 How one kind of one session stands against its limit.
 */
export type Judgement = Readonly<{
  /**
   The session's reading.
   */
  reading: SessionReading;
  /**
   What the limit is about.
   */
  kind: SessionKind;
  /**
   What this pass measured for that kind.
   */
  value: number;
  /**
   The limit that value is compared against.
   */
  limit: number;
}>;

/**
 Reads the value of one kind out of a session's reading.

 @param reading - what the pass saw of the session

 @param kind - what the limit is about

 @returns the measured value, in the limit's own unit

 @example
 ```ts
 valueOfKind({ reading, kind: 'resident-memory', },); // 34816
 ```
 */
export function valueOfKind({
  reading,
  kind,
}: Readonly<{
  reading: SessionReading;
  kind: SessionKind;
}>,): number {
  if (kind === 'processes') return reading.processes;
  if (kind === 'resident-memory') return reading.residentMib;
  return reading.oldestHookRun
    ?.ageSeconds
    ?? 0;
}

/**
 Reads the limit of one kind.

 @param limits - the four limits of this pass

 @param kind - what the limit is about

 @returns the limit, in the limit's own unit

 @example
 ```ts
 limitOfKind({ limits, kind: 'hook-run-age', },); // 30
 ```
 */
export function limitOfKind({
  limits,
  kind,
}: Readonly<{
  limits: SessionLimits;
  kind: SessionKind;
}>,): number {
  if (kind === 'processes') return limits.processes;
  if (kind === 'resident-memory') return limits.residentMib;
  return limits.hookRunAgeSeconds;
}

//endregion Judging a reading
