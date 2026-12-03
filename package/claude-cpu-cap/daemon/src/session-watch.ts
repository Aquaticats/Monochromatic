/**
 The session watch of one pass: how many processes each Claude Code session holds, how much memory they hold, whether one of
 them is a hook run that should have ended, and how much of the host's memory is left.

 The incident behind it is `doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`:
 164 runs of one hook stood under four sessions and held 101 GiB of memory and swap between them, and every run of them was
 outside the `claude-code-bash` cgroup that Claude Code caps a session's tool commands in.

 A pass groups the descendants of every Claude Code process and alerts when one session's descendants pass a limit in number,
 in summed resident memory, or in the age of a hook run; and when the host's memory is short. Each alert is one line in the
 journal, and one desktop notification goes out for each episode, so a person who is not reading the journal learns of it.

 Nothing here ends, signals or steers a process: this round sees and tells.

 @module
 */

import { basename, dirname, } from 'node:path';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  ABSENT,
  CLOCK_TICKS_PER_SECOND,
  HOOK_RUN_START_OFFSET_SECONDS,
} from './constants.ts';
import { pathExists, } from './files.ts';
import {
  gibText,
  readMemoryTaken,
} from './memory-taken.ts';
import {
  ageSecondsOf,
  descendantsOf,
  isClaudeSession,
  mibOf,
  type ProcessEntry,
  type ProcessTable,
  readProcessTable,
} from './process-table.ts';
import {
  advanceStreak,
  QUIET,
} from './streak.ts';
import type {
  MemoryReading,
  NotifyDesktop,
  Paths,
  SessionLimits,
  SessionReading,
  SessionWatchState,
  Streak,
} from './types.ts';

//region Kinds

/**
 What one session can pass a limit in.
 */
export const SESSION_KINDS = [
  'processes',
  'resident-memory',
  'hook-run-age',
] as const;

/**
 One thing a session can pass a limit in.
 */
export type SessionKind = (typeof SESSION_KINDS)[number];

/**
 Name each kind carries in an alert line, in the shape the package's other metrics are named.
 */
const METRIC_OF_KIND: Readonly<Record<SessionKind, string>> = {
  processes: 'session-processes',
  'resident-memory': 'session-resident-mib',
  'hook-run-age': 'session-hook-run-age-s',
};

/**
 Metric name of the host's memory taken percent.
 */
export const MEMORY_TAKEN_METRIC = 'memory-taken-percent';

/**
 Session watch state before the first pass: no session seen, the host's memory quiet, nothing said yet about a host that
 cannot tell a hook run from a tool command.
 */
export const INITIAL_SESSION_WATCH: SessionWatchState = {
  sessions: {},
  memory: QUIET,
  toldCannotTell: false,
};

//endregion Kinds

//region Reading one session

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

/**
 Tells whether one process of the table is outside the tool cgroup, the part of a session with no memory limit of Claude
 Code's over it. A process whose `cgroup` line could not be read counts as outside, because nothing says it is capped.

 @param entry - one process of the table

 @param toolCgroupLeaf - last component of the tool cgroup's path

 @returns whether the process is outside that cgroup

 @example
 ```ts
 isOutsideToolCgroup({ pid: 4243, cgroupLeaf: 'claude-code-bash', ...rest, }, 'claude-code-bash',); // false
 ```
 */
export function isOutsideToolCgroup(entry: ProcessEntry, toolCgroupLeaf: string,): boolean {
  return entry.cgroupLeaf !== toolCgroupLeaf;
}

/**
 Tells whether a direct child of a session can be judged a hook run: outside the tool cgroup, its `cgroup` line readable, and
 started after the session by the offset a standing server is not.

 @param entry - the child

 @param session - the Claude Code process it belongs to

 @param toolCgroupLeaf - last component of the tool cgroup's path

 @param canTellHookRuns - whether this host has the tool cgroup at all

 @returns whether the child is judged by its age

 @example
 ```ts
 isHookRun({ entry: child, session, toolCgroupLeaf: 'claude-code-bash', canTellHookRuns: true, },); // true for a hook run 300 s into a session
 ```
 */
export function isHookRun({
  entry,
  session,
  toolCgroupLeaf,
  canTellHookRuns,
}: Readonly<{
  entry: ProcessEntry;
  session: ProcessEntry;
  toolCgroupLeaf: string;
  canTellHookRuns: boolean;
}>,): boolean {
  if (!canTellHookRuns) return false;
  if (entry.cgroupLeaf === ABSENT) return false;
  if (!isOutsideToolCgroup(
    entry,
    toolCgroupLeaf,
  )) return false;
  return ((entry.startTicks - session.startTicks) / CLOCK_TICKS_PER_SECOND) >= HOOK_RUN_START_OFFSET_SECONDS;
}

/**
 Reads what one pass sees of one session: its descendants, their memory, and its oldest hook run.

 A hook run is told from a build or a test the session started by two properties together, both measured on this host at
 2026-12-02T22:59 to 23:03 over four sessions:

 - it is a direct child of the session, and it is not in the tool cgroup, where Claude Code runs every command a session
   starts and caps what it may hold; and
 - it started {@link HOOK_RUN_START_OFFSET_SECONDS} or more after the session did, because the two standing servers a session
   starts with appear within 3 s of it.

 What cannot be told is left out of the age test and never alerts by age: a child whose `cgroup` line cannot be read, or any
 child at all on a host whose tool cgroup directory does not exist, which is a host where a tool command would look like a hook
 run. A standing server that starts late reads as a hook run, which is the known false positive of this test.

 @param table - the process table this pass read

 @param session - the Claude Code process

 @param toolCgroupLeaf - last component of the tool cgroup's path, `claude-code-bash` on this host

 @param canTellHookRuns - whether this host has the tool cgroup that tells a tool command from a hook run

 @returns what the pass saw of that session

 @example
 ```ts
 readingOf({ table, session, toolCgroupLeaf: 'claude-code-bash', canTellHookRuns: true, },);
 ```
 */
export function readingOf({
  table,
  session,
  toolCgroupLeaf,
  canTellHookRuns,
}: Readonly<{
  table: ProcessTable;
  session: ProcessEntry;
  toolCgroupLeaf: string;
  canTellHookRuns: boolean;
}>,): SessionReading {
  /**
   Every descendant of the session, of every depth.
   */
  const descendants = descendantsOf(
    table,
    session.pid,
  );
  /**
   The descendants outside the tool cgroup, the ones no memory limit of Claude Code's stands over.
   */
  const outside = descendants.filter(function isOutside(pid,): boolean {
    /**
     The descendant itself.
     */
    const entry = table.processes.get(pid,);
    return (entry !== undefined) && isOutsideToolCgroup(
      entry,
      toolCgroupLeaf,
    );
  },);
  /**
   The session's direct children that the age test can judge.
   */
  const hookRuns = (table.childrenOf.get(session.pid,) ?? [])
    .map(function toEntry(pid,): ProcessEntry | undefined {
      return table.processes.get(pid,);
    },)
    .filter(function isJudged(entry,): entry is ProcessEntry {
      return (entry !== undefined) && isHookRun({
        entry,
        session,
        toolCgroupLeaf,
        canTellHookRuns,
      },);
    },);
  /**
   The oldest hook run, or `undefined` when none could be told.
   */
  const oldest = hookRuns.reduce<NonNullable<SessionReading['oldestHookRun']> | undefined>(
    function oldestSoFar(
      current,
      entry,
    ) {
      /**
       This candidate's age in seconds.
       */
      const ageSeconds = ageSecondsOf(
        table,
        entry,
      );
      if ((current !== undefined) && (current.ageSeconds >= ageSeconds)) return current;
      return {
        pid: entry.pid,
        program: entry.program === ABSENT ? entry.comm : entry.program,
        ageSeconds,
      };
    },
    undefined,
  );
  return {
    pid: session.pid,
    startTicks: session.startTicks,
    processes: descendants.length,
    residentMib: residentOf({
      table,
      pids: descendants,
    },),
    outsideToolProcesses: outside.length,
    outsideToolResidentMib: residentOf({
      table,
      pids: outside,
    },),
    oldestHookRun: oldest,
  };
}

/**
 Sums the resident memory of some processes.

 @param table - the process table they came from

 @param pids - the processes to sum

 @returns their summed resident memory in MiB

 @example
 ```ts
 residentOf({ table, pids: [4243, 4244,], },); // 66.7
 ```
 */
export function residentOf({
  table,
  pids,
}: Readonly<{
  table: ProcessTable;
  pids: readonly number[];
}>,): number {
  return mibOf(pids.reduce(function sumResident(sum, pid,): number {
    return sum + (table.processes.get(pid,)
      ?.residentKb ?? 0);
  }, 0,),);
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
 valueOfKind(reading, 'resident-memory',); // 34816
 ```
 */
export function valueOfKind(reading: SessionReading, kind: SessionKind,): number {
  if (kind === 'processes') return reading.processes;
  if (kind === 'resident-memory') return reading.residentMib;
  return reading.oldestHookRun?.ageSeconds ?? 0;
}

/**
 Reads the limit of one kind.

 @param limits - the four limits of this pass

 @param kind - what the limit is about

 @returns the limit, in the limit's own unit

 @example
 ```ts
 limitOfKind(limits, 'hook-run-age',); // 30
 ```
 */
export function limitOfKind(limits: SessionLimits, kind: SessionKind,): number {
  if (kind === 'processes') return limits.processes;
  if (kind === 'resident-memory') return limits.residentMib;
  return limits.hookRunAgeSeconds;
}

/**
 Formats one kind's judgement as an alert line's clause: the metric, its value and its limit.

 @param judgement - one kind of one session against its limit

 @returns the clause, such as `session-processes=812 (limit 600)`

 @example
 ```ts
 clauseOf(judgement,); // 'session-hook-run-age-s=301.2 (limit 30)'
 ```
 */
export function clauseOf({ kind, value, limit, }: Judgement,): string {
  /**
   The measured value in the shape the metric is read in: counts and MiB whole, an age with one decimal.
   */
  const shown = kind === 'hook-run-age' ? value.toFixed(1,) : String(Math.round(value,),);
  return `${METRIC_OF_KIND[kind]}=${shown} (limit ${String(limit,)})`;
}

//endregion Judging a reading

//region Telling the owner

/**
 Words the desktop notification of a session alert carries as its title.
 */
const SESSION_NOTIFICATION_TITLE = 'Claude Code session over its limits';

/**
 Words the desktop notification carries as its title when the host's memory is short too.
 */
const SESSION_AND_MEMORY_NOTIFICATION_TITLE = 'Claude Code session over its limits and host memory short';

/**
 Words the desktop notification carries as its title when only the host's memory is short.
 */
const MEMORY_NOTIFICATION_TITLE = 'Host memory running short';

/**
 Builds the alert line of one session: which kinds newly passed their limits, and the whole reading a person needs to act on it.

 @param alerts - the kinds of one session that newly passed their limits

 @returns the line, without a level prefix

 @example
 ```ts
 sessionAlertLine([judgement,],); // 'ALERT session 4242 session-hook-run-age-s=301.2 (limit 30); 43 descendants, 34816 MiB resident, 43 of them outside the tool cgroup, oldest hook run 301 s (node)'
 ```
 */
export function sessionAlertLine(alerts: readonly Judgement[],): string {
  /**
   The session every clause belongs to.
   */
  const { reading, } = alerts[0] as Judgement;
  /**
   The oldest hook run, in words a person can act on.
   */
  const oldest = reading.oldestHookRun === undefined
    ? 'no hook run could be told'
    : `oldest hook run ${String(Math.round(reading.oldestHookRun.ageSeconds,),)} s (${
      reading.oldestHookRun.program
    })`;
  return `ALERT session ${String(reading.pid,)} ${alerts.map(clauseOf,)
    .join(', ',)}; ${String(reading.processes,)} descendants, ${
    String(Math.round(reading.residentMib,),)
  } MiB resident, ${String(reading.outsideToolProcesses,)} of them outside the tool cgroup, ${oldest}`;
}

/**
 Builds the alert line of the host's memory.

 @param takenPercent - percent of the host's memory not available

 @param limit - the limit that percent passed

 @param memory - the room, total and ARC the line reports

 @returns the line, without a level prefix

 @example
 ```ts
 memoryAlertLine({ takenPercent: 93.2, limit: 85, memory, },); // 'ALERT memory-taken-percent=93.2 (limit 85), 4.2 GiB of room in 61.7 GiB, MemAvailable 3.1 GiB plus 1.1 GiB of ZFS ARC above its minimum'
 ```
 */
export function memoryAlertLine({
  takenPercent,
  limit,
  memory,
}: Readonly<{
  takenPercent: number;
  limit: number;
  memory: MemoryReading;
}>,): string {
  return `ALERT ${MEMORY_TAKEN_METRIC}=${takenPercent.toFixed(1,)} (limit ${String(limit,)}), `
    + `${gibText(memory.roomMib,)} GiB of room in ${gibText(memory.totalMib,)} GiB, `
    + `MemAvailable ${gibText(memory.availableMib,)} GiB plus ${gibText(memory.arcAboveMinMib,)} GiB of ZFS ARC `
    + 'above its minimum';
}

/**
 Chooses the title of the one notification an episode sends.

 @param sessionsAlerting - whether a session newly passed a limit in this pass

 @param memoryAlerting - whether the host's memory newly passed its limit in this pass

 @returns the title of the notification

 @example
 ```ts
 notificationTitleOf({ sessionsAlerting: true, memoryAlerting: false, },); // SESSION_NOTIFICATION_TITLE
 ```
 */
export function notificationTitleOf({
  sessionsAlerting,
  memoryAlerting,
}: Readonly<{
  sessionsAlerting: boolean;
  memoryAlerting: boolean;
}>,): string {
  if (sessionsAlerting && memoryAlerting) return SESSION_AND_MEMORY_NOTIFICATION_TITLE;
  return sessionsAlerting ? SESSION_NOTIFICATION_TITLE : MEMORY_NOTIFICATION_TITLE;
}

//endregion Telling the owner

//region One pass

/**
 Builds the clear lines of the sessions that ended while one of their kinds was alerting.

 The keys of a session that is still running stay in the next state; a key that disappeared is a session that ended, and its
 streak is dropped, so a session that starts again with the same process id is a new episode.

 @param before - the streaks of the previous pass

 @param after - the streaks of this pass

 @returns one line per session that ended while alerting

 @example
 ```ts
 endedAlertingLines({ before: state.sessions, after: next, },); // ['CLEAR session 4242 ended while alerting: processes, hook-run-age']
 ```
 */
export function endedAlertingLines({
  before,
  after,
}: Readonly<{
  before: Readonly<Record<string, Streak>>;
  after: Readonly<Record<string, Streak>>;
}>,): readonly string[] {
  /**
   The kinds that were alerting, grouped by the process id their key names.
   */
  const ended = new Map<number, string[]>();
  for (const [key, streak,] of Object.entries(before,)) {
    if (key in after) continue;
    if (!streak.alerting) continue;
    /**
     The process id and kind the key holds.
     */
    const [pidText, , kind,] = key.split(':',);
    /**
     The process id that key names.
     */
    const pid = Number(pidText,);
    const kinds = ended.get(pid,) ?? [];
    kinds.push(kind ?? key,);
    ended.set(
      pid,
      kinds,
    );
  }
  return [...ended.entries(),].map(function line([pid, kinds,],): string {
    return `CLEAR session ${String(pid,)} ended while alerting: ${kinds.join(', ',)}`;
  },);
}

/**
 Runs the session watch of one pass: reads the process table and the host's memory, advances a streak per session and kind,
 logs what newly passed a limit and what cleared, and tells the desktop once for each episode.

 @param state - the session watch state of the previous pass

 @param paths - paths this pass reads, overridable for a fixture

 @param limits - the four limits of the session watch

 @param l - logger of the pass

 @param notify - channel the desktop is told through; a pass never waits for it

 @returns the state for the next pass

 @throws when the process table or `/proc/meminfo` cannot be read; the caller logs that and keeps the cap, the weights and the
 sample row of the pass

 @example
 ```ts
 state.sessionWatch = await watchSessionsAndMemory({ state: state.sessionWatch, paths, limits, l, notify, },);
 ```
 */
export async function watchSessionsAndMemory({
  state,
  paths,
  limits,
  l,
  notify,
}: Readonly<{
  state: SessionWatchState;
  paths: Paths;
  limits: SessionLimits;
  l: Logger;
  notify: NotifyDesktop;
}>,): Promise<SessionWatchState> {
  // The watch is not built yet: this commit adds the controls, and every one of them fails.
  void paths;
  void limits;
  void l;
  void notify;
  return state;
}

//endregion One pass
