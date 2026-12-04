/**
 The words a session-watch alert puts on its one line, and the title of the one notification an episode sends.

 @module
 */

import { gibText, } from './memory-taken.ts';
import { METRIC_OF_KIND, } from './session-kinds.ts';
import type { Judgement, } from './session-reading.ts';
import type {
  HookRunReading,
  MemoryReading,
} from './types.ts';

/**
 Metric name of the host's memory taken percent.
 */
export const MEMORY_TAKEN_METRIC = 'memory-taken-percent';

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
 Formats one kind's judgement as an alert line's clause: the metric, its value and its limit.

 @param kind - what the limit is about

 @param value - what the pass measured for that kind

 @param limit - the limit that value is compared against

 @returns the clause, such as `session-processes=812 (limit 600)`

 @example
 ```ts
 clauseOf(judgement,); // 'session-hook-run-age-s=301.2 (limit 30)'
 ```
 */
export function clauseOf({
  kind,
  value,
  limit,
}: Judgement,): string {
  /**
   The measured value in the shape the metric is read in: counts and MiB whole, an age with one decimal.
   */
  const shown = kind === 'hook-run-age' ? value.toFixed(1,) : String(Math.round(value,),);
  return `${METRIC_OF_KIND[kind]}=${shown} (limit ${String(limit,)})`;
}

/**
 Counts children the way a sentence names them, so one child reads as one child.

 @param count - how many children the clause is about

 @returns the count with its noun

 @example
 ```ts
 childrenText(1,); // '1 child'
 ```
 */
function childrenText(count: number,): string {
  return count === 1 ? '1 child' : `${String(count,)} children`;
}

/**
 Formats the hook-run clause of an alert line: the oldest run a pass judged and its program, or the words naming why it judged
 none.

 The three states a session without a judged run can be in read differently, because a person acts differently on each: none
 is open, this host cannot tell a hook run from a tool command, or a child that started late enough to be one had a `cgroup`
 line that could not be read.

 @param hookRun - what the pass saw of the session's hook runs

 @returns the clause, such as `oldest hook run 301 s (node)`

 @example
 ```ts
 hookRunText({ state: 'none-open', },); // 'no hook run open'
 ```
 */
function hookRunText(hookRun: HookRunReading,): string {
  if (hookRun.state === 'oldest') {
    return `oldest hook run ${String(Math.round(hookRun.ageSeconds,),)} s (${hookRun.program})`;
  }
  if (hookRun.state === 'none-open') return 'no hook run open';
  if (hookRun.state === 'host-cannot-tell') {
    return `no hook run told: this host has no ${hookRun.toolCgroupLeaf} cgroup, `
      + 'so a hook run cannot be told from a tool command';
  }
  return `no hook run told: the cgroup line of ${childrenText(hookRun.children,)} could not be read`;
}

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
   The kinds of one session, whose first carries the reading they all belong to.
   */
  const [first,] = alerts;
  if (first === undefined) return 'ALERT session ?';
  /**
   What the pass saw of the session the clauses belong to.
   */
  const { reading, } = first;
  return `ALERT session ${String(reading.pid,)} ${alerts.map(clauseOf,)
    .join(', ',)}; ${String(reading.processes,)} descendants, ${
    String(Math.round(reading.residentMib,),)
  } MiB resident, ${String(reading.outsideToolProcesses,)} of them outside the tool cgroup, ${
    hookRunText(reading.hookRun,)
  }`;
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
