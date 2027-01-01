/**
 What one pass reads of a Claude Code session, and how each of its kinds stands against its limit.

 A hook run is a direct child of the session that Claude Code started the way it starts a command hook, and that is told by
 three things a `stat` line and the `cgroup` file answer, over four sessions of this host on 2026-12-04:

 - it leads a POSIX session of its own, so `stat` field 6 equals its own process id, and it has no controlling terminal, so
   field 7 is 0: the hooks reference says "command hooks run in their own session without a controlling terminal", and every
   hook run measured on this host had that shape;
 - it is outside the tool cgroup, where Claude Code runs every command a session's tools start and caps what it may hold; and
 - that `cgroup` line can be read at all, because a child whose cgroup line is unreadable could be either.

 A standing server and a tool command inherit the session's own session, so neither reads as a hook run at any age: the age
 test this replaced ("60 seconds or more after the session") took a server that starts late for a hook run, which is the
 false positive the owner recorded. A hook run that Claude Code ever starts without a session of its own is not told, and is
 left alone.

 What cannot be told is left out and never alerts: a child whose `cgroup` line cannot be read, or any child at all on a host
 whose tool cgroup directory does not exist, which is a host where a tool command would look like a hook run.

 A session with no judged hook run keeps which of those states it is in, so its alert line can tell that none is open from
 that none could be told. Children whose `cgroup` line could not be read are named there only when no run was judged; beside a
 judged run the line names the oldest one and says nothing of them.

 @module
 */

import {
  ABSENT,
  NO_CONTROLLING_TERMINAL,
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
  HookRunReading,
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
 Why one direct child of a session is not judged a hook run, or that it is.

 The conditions are tested in the order a child fails them first, so a pass can say what left a child out and an alert line can
 say why a session has no hook run at all. A child that inherits its session's own session is told so whatever its `cgroup`
 line says, because a server spawned inside the session is not a hook run at any cgroup.
 */
export type HookRunVerdict =
  | 'hook-run'
    | 'host-cannot-tell'
    | 'inherited-session'
    | 'controlling-terminal'
    | 'cgroup-line-unreadable'
    | 'inside-tool-cgroup';

/**
 Reads why one direct child of a session is not judged a hook run, or that it is.

 @param entry - the child, as its `stat` line reported it

 @param details - what the pass read of the child

 @param toolCgroupLeaf - last component of the tool cgroup's path

 @param canTellHookRuns - whether this host has the tool cgroup at all

 @returns the first condition the child fails, or that it meets every one

 @example
 ```ts
 hookRunVerdict({ entry: child, details, toolCgroupLeaf: 'claude-code-bash', canTellHookRuns: true, },); // 'hook-run'
 ```
 */
export function hookRunVerdict({
  entry,
  details,
  toolCgroupLeaf,
  canTellHookRuns,
}: Readonly<{
  entry: ProcessEntry;
  details: ProcessDetails;
  toolCgroupLeaf: string;
  canTellHookRuns: boolean;
}>,): HookRunVerdict {
  if (!canTellHookRuns) return 'host-cannot-tell';
  if (entry.sessionPid !== entry.pid) return 'inherited-session';
  if (entry.controllingTerminal !== NO_CONTROLLING_TERMINAL) return 'controlling-terminal';
  // A cgroup line that could not be read says nothing about the process, so it is never judged a hook run.
  if (details.cgroupPath === ABSENT) return 'cgroup-line-unreadable';
  if (!isOutsideToolCgroup({
    details,
    toolCgroupLeaf,
  },)) return 'inside-tool-cgroup';
  return 'hook-run';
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
 One direct child of a session the hook-run test judges a run, with what the pass read of it.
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
   The children the hook-run test judges runs, each with what the pass read of it and how long it has lived.
   */
  const hookRuns: HookCandidate[] = [];
  /**
   The children that have the shape of a hook run and whose `cgroup` line could not be read, so none of them was judged.
   */
  let notClassified = 0;
  for (const child of children) {
    /**
     What the pass read of that child.
     */
    const detail = details.get(child.pid,);
    if (detail === undefined) continue;
    /**
     The first condition that child fails, or that it meets every one.
     */
    const verdict = hookRunVerdict({
      entry: child,
      details: detail,
      toolCgroupLeaf,
      canTellHookRuns,
    },);
    if (verdict === 'cgroup-line-unreadable') {
      notClassified += 1;
      continue;
    }
    if (verdict !== 'hook-run') continue;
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
   The oldest hook run, or nothing when none was judged.
   */
  const [oldest,] = hookRuns.toSorted(function oldestFirst(
    left: HookCandidate,
    right: HookCandidate,
  ): number {
    return right.ageSeconds - left.ageSeconds;
  },);
  /**
   What the pass saw of the session.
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
    hookRun: oldest === undefined
      ? noHookRunOf({
        canTellHookRuns,
        toolCgroupLeaf,
        notClassified,
      },)
      : oldestHookRunOf(oldest,),
    judgedRuns: hookRuns.map(function entryOf(candidate,): ProcessEntry {
      return candidate.entry;
    },),
  };
  return reading;
}

/**
 Names the state of a session whose pass judged no hook run: none open, a host that cannot tell, or children never judged.

 @param canTellHookRuns - whether this host has the tool cgroup at all

 @param toolCgroupLeaf - last component of the tool cgroup's path

 @param notClassified - children that have the shape of a hook run and whose `cgroup` line could not be read

 @returns the state that left the session without a hook run

 @example
 ```ts
 noHookRunOf({ canTellHookRuns: true, toolCgroupLeaf: 'claude-code-bash', notClassified: 0, },); // { state: 'none-open' }
 ```
 */
function noHookRunOf({
  canTellHookRuns,
  toolCgroupLeaf,
  notClassified,
}: Readonly<{
  canTellHookRuns: boolean;
  toolCgroupLeaf: string;
  notClassified: number;
}>,): HookRunReading {
  if (!canTellHookRuns) {
    return {
      state: 'host-cannot-tell',
      toolCgroupLeaf,
    };
  }
  if (notClassified > 0) {
    return {
      state: 'children-not-classified',
      children: notClassified,
    };
  }
  return { state: 'none-open', };
}

/**
 Reads what a pass saw of the oldest hook run it judged.

 @param entry - the run, as its `stat` line reported it

 @param details - what the pass read of the run

 @param ageSeconds - how long the run has lived, in seconds

 @returns the state of the session's hook runs, naming that run

 @example
 ```ts
 oldestHookRunOf({ entry: child, details, ageSeconds: 300, },); // { state: 'oldest', pid: 4243, program: 'node', ageSeconds: 300 }
 ```
 */
function oldestHookRunOf({
  entry,
  details,
  ageSeconds,
}: HookCandidate,): HookRunReading {
  /**
   The program the run is, by its executable's base name, which is empty when the link could not be read.
   */
  const { program, } = details;
  return {
    state: 'oldest',
    pid: entry.pid,
    program: program === ABSENT
      ? entry.comm
      : program,
    ageSeconds,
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
  /**
   What the pass saw of the session's hook runs.
   */
  const { hookRun, } = reading;
  // A session with no judged hook run reads 0, below every limit but a limit of 0: the positive control fires on it, and the
  // alert line says which state left the session without a run, so the 0 is never read as a measurement of nothing.
  if (hookRun.state !== 'oldest') return 0;
  return hookRun.ageSeconds;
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
