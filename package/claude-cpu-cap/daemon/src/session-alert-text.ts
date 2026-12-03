/**
 The words a session-watch alert puts on its one line, and the title of the one notification an episode sends.

 @module
 */

import { gibText, } from './memory-taken.ts';
import { METRIC_OF_KIND, } from './session-kinds.ts';
import type { Judgement, } from './session-reading.ts';
import type { MemoryReading, } from './types.ts';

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
  /**
   The oldest hook run, in words a person can act on.
   */
  const oldest = reading.oldestHookRun === undefined
    ? 'no hook run could be told'
    : `oldest hook run ${String(Math.round(reading.oldestHookRun
      .ageSeconds,),)} s (${
      reading.oldestHookRun
        .program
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
