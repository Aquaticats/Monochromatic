/**
 The session watch of one pass: how many processes each Claude Code session holds, how much memory they hold, whether one of
 them is a hook run that should have ended, and how much of the host's memory is left.

 The incident behind it is `doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`:
 164 runs of one hook stood under four sessions and held 101 GiB of memory and swap between them, and every run of them was
 outside the `claude-code-bash` cgroup that Claude Code caps a session's tool commands in.

 A pass groups the descendants of every Claude Code process and alerts when one session's descendants pass a limit in number,
 in summed resident memory, or in the age of a hook run; and when the host's memory is short. Each alert is one line in the
 journal, and one desktop notification goes out for each episode, so a person who is not reading the journal learns of it.

 A Claude session's processes are only read and told about here; the Pants daemon watch in this pass also ends an idle
 `pantsd` after ten minutes (`src/pantsd-idle-stop.ts`).

 @module
 */

import {
  basename,
  dirname,
} from 'node:path';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  HOST_MEMORY_CHANNEL,
  SESSION_LIMITS_CHANNEL,
} from './constants.ts';
import { pathExists, } from './files.ts';
import { watchHookRuns, } from './hook-run-watch.ts';
import { readMemoryTaken, } from './memory-taken.ts';
import { stopIdlePantsDaemons, } from './pantsd-idle-stop.ts';
import {
  descendantsOf,
  isClaudeSession,
  readProcessDetails,
  readProcessTable,
} from './process-table.ts';
import {
  clauseOf,
  MEMORY_TAKEN_METRIC,
  memoryAlertLine,
  notificationTitleOf,
  sessionAlertLine,
} from './session-alert-text.ts';
import { SESSION_KINDS, } from './session-kinds.ts';
import {
  type Judgement,
  limitOfKind,
  readingOf,
  sessionKey,
  valueOfKind,
} from './session-reading.ts';
import {
  advanceStreak,
  QUIET,
} from './streak.ts';
import type {
  HookRunEnding,
  NotifyDesktop,
  Paths,
  SessionLimits,
  SessionReading,
  SessionWatchState,
  Streak,
} from './types.ts';

/**
 Session watch state before the first pass: no session seen, the host's memory quiet, nothing said yet about a host that
 cannot tell a hook run from a tool command.
 */
export const INITIAL_SESSION_WATCH: SessionWatchState = {
  sessions: {},
  memory: QUIET,
  toldCannotTell: false,
  hookRuns: {},
  pantsdIdle: {},
};

/**
 Builds the clear lines of the sessions that ended while one of their kinds was alerting.

 A key that disappeared is a session that ended, and its streak is dropped, so a session that starts again with the same
 process id is a new episode.

 @param before - the streaks of the previous pass

 @param after - the streaks of this pass

 @returns one line per session that ended while alerting

 @example
 ```ts
 endedAlertingLines({ before: state.sessions, after: sessions, },); // ['CLEAR session 4242 ended while alerting: processes']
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
     The three fields the key holds: process id, start ticks and kind.
     */
    const [pidText, , kind,] = key.split(':',);
    /**
     The process id that key names.
     */
    const pid = Number(pidText,);
    /**
     The kinds already collected for that process.
     */
    const kinds = ended.get(pid,) ?? [];
    kinds.push(kind ?? key,);
    ended.set(
      pid,
      kinds,
    );
  }
  return [...ended.entries(),].map(function line(entry: readonly [
    number,
    readonly string[]
  ],): string {
    /**
     The process id and kinds one line names.
     */
    const [pid, kinds,] = entry;
    return `CLEAR session ${String(pid,)} ended while alerting: ${kinds.join(', ',)}`;
  },);
}

/**
 Runs the session watch of one pass: reads the process table and the host's memory, advances a streak per session and kind,
 logs what newly passed a limit and what cleared, and tells the desktop once for each episode.

 @param state - the session watch state of the previous pass

 @param paths - paths this pass reads, overridable for a fixture

 @param limits - the four limits of the session watch

 @param ending - the signal boundary and the mode this pass runs the hook-run watch in

 @param l - logger of the pass

 @param notify - channel the desktop is told through; a pass never waits for it

 @param now - current time in milliseconds, used to time idle Pants daemons

 @returns the state for the next pass

 @throws Error when the process table or `meminfo` cannot be read; the caller logs that and keeps the cap, the weights and the
 sample row of the pass

 @example
 ```ts
 state.sessionWatch = await watchSessionsAndMemory({ state: state.sessionWatch, paths, limits, ending, l, notify, now, },);
 ```
 */
export async function watchSessionsAndMemory({
  state,
  paths,
  limits,
  ending,
  l,
  notify,
  now,
}: Readonly<{
  state: SessionWatchState;
  paths: Paths;
  limits: SessionLimits;
  ending: HookRunEnding;
  l: Logger;
  notify: NotifyDesktop;
  now: number;
}>,): Promise<SessionWatchState> {
  /**
   Logger tagged with this function.
   */
  const sl = tagged({
    tag: watchSessionsAndMemory.name,
    l,
  },);
  /**
   The host's memory this pass read.
   */
  const memory = await readMemoryTaken({ procRoot: paths.procRoot, },);
  /**
   The process table this pass read.
   */
  const table = await readProcessTable({ procRoot: paths.procRoot, },);
  /**
   The Claude Code sessions among those processes.
   */
  const sessionsOfHost = [...table.processes
    .values(),].filter(function isSession(entry,): boolean {
      return isClaudeSession(entry,);
    },);
  /**
   Every descendant of every session, each once: the only processes whose memory, cgroup and executable a pass reads, because
   one read per process is what the table costs and these are a handful.
   */
  const involved = new Set<number>();
  for (const session of sessionsOfHost) {
    for (const pid of descendantsOf({
      table,
      pid: session.pid,
    },)) involved.add(pid,);
  }
  /**
   What this pass read of those descendants.
   */
  const details = await readProcessDetails({
    procRoot: paths.procRoot,
    pids: [...involved,],
  },);
  /**
   Directory of the tool cgroup, where Claude Code runs every command a session starts.
   */
  const toolCgroupDir = dirname(paths.cgroupFile,);
  /**
   Last component of that directory, which is how a process's `cgroup` line names it.
   */
  const toolCgroupLeaf = basename(toolCgroupDir,);
  /**
   Whether this host has that cgroup, without which a tool command cannot be told from a hook run.
   */
  const canTellHookRuns = await pathExists(toolCgroupDir,);
  if ((!canTellHookRuns) && (!state.toldCannotTell)) {
    sl.info(
      `SESSION-WATCH-CANNOT-TELL ${toolCgroupDir} does not exist, so no hook run is judged on this host: `
        + 'every command a session starts runs outside that cgroup, and a tool command reads as a hook run',
    );
  }
  /**
   Streaks of the next pass.
   */
  const sessions: Record<string, Streak> = {};
  /**
   The kinds that newly alerted, per session, so one session gets one alert line.
   */
  const alertsOfSession = new Map<number, Judgement[]>();
  /**
   Lines for a kind that stopped passing its limit.
   */
  const clears: string[] = [];
  /**
   What this pass saw of every session, which is every alert line and the runs the hook-run watch judges.
   */
  const readings: SessionReading[] = [];
  for (const session of sessionsOfHost) {
    /**
     What this pass saw of that session.
     */
    const reading = readingOf({
      table,
      details,
      session,
      toolCgroupLeaf,
      canTellHookRuns,
    },);
    readings.push(reading,);
    for (const kind of SESSION_KINDS) {
      /**
       Key this session and kind's streak is kept under.
       */
      const key = sessionKey({
        pid: reading.pid,
        startTicks: reading.startTicks,
        kind,
      },);
      /**
       One kind of that session against its limit.
       */
      const judgement: Judgement = {
        reading,
        kind,
        value: valueOfKind({
          reading,
          kind,
        },),
        limit: limitOfKind({
          limits,
          kind,
        },),
      };
      /**
       The streak and the event this pass caused.
       */
      const {
        streak,
        event,
      } = advanceStreak({
        streak: state.sessions[key] ?? QUIET,
        isBad: judgement.value >= judgement.limit,
      },);
      sessions[key] = streak;
      if (event === 'alert') {
        /**
         The kinds already collected for this session.
         */
        const collected = alertsOfSession.get(reading.pid,) ?? [];
        collected.push(judgement,);
        alertsOfSession.set(
          reading.pid,
          collected,
        );
      } else if (event === 'clear') {
        clears.push(`CLEAR session ${String(reading.pid,)} ${clauseOf(judgement,)}`,);
      }
    }
  }
  /**
   The memory streak and the event this pass caused.
   */
  const {
    streak: memoryStreak,
    event: memoryEvent,
  } = advanceStreak({
    streak: state.memory,
    isBad: memory.takenPercent >= limits.memoryTakenPercent,
  },);
  /**
   Every line this pass logs at `warn`: one per session that newly passed a limit, and one for the host's memory.
   */
  const alerts = [...alertsOfSession.values(),].map(function line(
    alertsOfOneSession: readonly Judgement[],
  ): string {
    return sessionAlertLine(alertsOfOneSession,);
  },);
  if (memoryEvent === 'alert') {
    alerts.push(memoryAlertLine({
      takenPercent: memory.takenPercent,
      limit: limits.memoryTakenPercent,
      memory,
    },),);
  }
  if (memoryEvent === 'clear') {
    clears.push(
      `CLEAR ${MEMORY_TAKEN_METRIC}=${memory.takenPercent
        .toFixed(1,)} (limit ${String(limits.memoryTakenPercent,)})`,
    );
  }
  clears.push(...endedAlertingLines({
    before: state.sessions,
    after: sessions,
  },),);
  for (const line of clears) sl.info(line,);
  for (const line of alerts) sl.warn(line,);
  if (alerts.length > 0) {
    notify({
      title: notificationTitleOf({
        sessionsAlerting: alertsOfSession.size > 0,
        memoryAlerting: memoryEvent === 'alert',
      },),
      body: alerts.join('\n',),
      // Short host memory concerns the whole computer, so a notification that says it goes on the channel that pops up,
      // also beside a session's.
      channel: memoryEvent === 'alert' ? HOST_MEMORY_CHANNEL : SESSION_LIMITS_CHANNEL,
    },);
  }
  return {
    sessions,
    memory: memoryStreak,
    toldCannotTell: !canTellHookRuns,
    hookRuns: await watchHookRuns({
      state: state.hookRuns,
      readings,
      table,
      procRoot: paths.procRoot,
      ending,
      l: sl,
      claimsDir: paths.hookClaimsDir,
    },),
    pantsdIdle: await stopIdlePantsDaemons({
      table,
      procRoot: paths.procRoot,
      state: state.pantsdIdle,
      now,
      ending,
      l: sl,
    },),
  };
}
