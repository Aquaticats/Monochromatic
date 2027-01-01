/**
 The lines a look prints about one Pi run: where its folder is, what call it holds open, and whether it is stuck or overdue.

 @module
 */

import {
  OPEN_CALL_PERCENTILE,
  OVERDUE_PERCENTILE,
} from './overdue-constants.ts';
import {
  minutesOf,
  percentTextOf,
} from './overdue-line-text.ts';
import type { NO_RUN_FOLDER, } from './run-folder-of-a-unit.ts';
import type { RunningPiUnit, } from './running-pi-units.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';

/**
 A run inside its limit, as a symbol so no line can be mistaken for it.
 */
export const NO_FINDING: unique symbol = Symbol('unit sits inside its limit, so there is nothing to report',);

/**
 Describes a call that is open, with how long it has been open.

 The age is the run's own elapsed time minus the moment the feed recorded for the call's start, so it needs no clock of its
 own.

 @param openCall - the call

 @param elapsedMilliseconds - how long the run has been up

 @returns the tool's name and the call's age

 @example
 ```ts
 const shown = openCallTextOf({ openCall, elapsedMilliseconds: 600_000, },);
 ```
 */
function openCallTextOf({
  openCall,
  elapsedMilliseconds,
}: {
  readonly openCall: OpenToolCall;
  readonly elapsedMilliseconds: number;
},): string {
  return `${openCall.tool} open ${minutesOf(elapsedMilliseconds - openCall.startedMilliseconds,)} min`;
}

/**
 Describes where a run stands, as every line about it ends.

 @param folder - the run's folder, or {@link NO_RUN_FOLDER}

 @param unit - the run going now

 @param runsFolder - folder the driver writes one run folder per run into

 @returns where to read the run, or why there is nowhere to read

 @example
 ```ts
 const shown = whereTextOf({ folder: '/runs/a-1', unit, runsFolder: '/runs', },);
 ```
 */
export function whereTextOf({
  folder,
  unit,
  runsFolder,
}: {
  readonly folder: string | typeof NO_RUN_FOLDER;
  readonly unit: RunningPiUnit;
  readonly runsFolder: string;
},): string {
  return ((typeof folder) === 'symbol')
    ? `no run folder named ${unit.name}-<number> under ${runsFolder}`
    : folder;
}

/**
 Describes a run whose open call has been open for longer than the finished calls say one takes.

 @param unit - the run going now

 @param openCall - the call that is open

 @param limitMilliseconds - how long a call may stay open

 @param where - where the run's folder is, or why it has none

 @param toolCalls - how many finished calls the limit came from

 @returns the line to act on, or {@link NO_FINDING} while the call is within the limit

 @example
 ```ts
 const shown = stuckLineOf({ unit, openCall, limitMilliseconds: 1_200_000, where: '/runs/a-1', toolCalls: 24, },);
 ```
 */
export function stuckLineOf({
  unit,
  openCall,
  limitMilliseconds,
  where,
  toolCalls,
}: {
  readonly unit: RunningPiUnit;
  readonly openCall: OpenToolCall;
  readonly limitMilliseconds: number;
  readonly where: string;
  readonly toolCalls: number;
},): string | typeof NO_FINDING {
  /**
   How long the call has been open.
   */
  const openMilliseconds = unit.elapsedMilliseconds - openCall.startedMilliseconds;
  if (openMilliseconds <= limitMilliseconds) {
    return NO_FINDING;
  }
  /**
   What the call is, and how long it has been that way.
   */
  const call = openCallTextOf({
    openCall,
    elapsedMilliseconds: unit.elapsedMilliseconds,
  },);
  return `STUCK? ${unit.unitName}: ${call}, and ${percentTextOf(OPEN_CALL_PERCENTILE,)} of ${String(toolCalls,)} finished calls ended within ${minutesOf(limitMilliseconds,)} min; ${where}`;
}

/**
 Describes a run that has been up for longer than the finished runs say one takes.

 @param unit - the run going now

 @param limitMilliseconds - how long a run may last

 @param quietMilliseconds - how long the run's feed has been quiet

 @param openCall - the call the run has open, when it has one

 @param where - where the run's folder is, or why it has none

 @param finishedRuns - how many finished runs the limit came from

 @returns the line to act on, or {@link NO_FINDING} while the run is within the limit

 @example
 ```ts
 const shown = overdueLineOf({ unit, limitMilliseconds: 5_100_000, where: '/runs/a-1', finishedRuns: 120, },);
 ```
 */
export function overdueLineOf({
  unit,
  limitMilliseconds,
  quietMilliseconds,
  openCall,
  where,
  finishedRuns,
}: {
  readonly unit: RunningPiUnit;
  readonly limitMilliseconds: number;
  readonly quietMilliseconds?: number;
  readonly openCall?: OpenToolCall;
  readonly where: string;
  readonly finishedRuns: number;
},): string | typeof NO_FINDING {
  if (unit.elapsedMilliseconds <= limitMilliseconds) {
    return NO_FINDING;
  }
  /**
   How long the run has been quiet.
   */
  const quiet = (quietMilliseconds === undefined)
    ? 'no feed yet'
    : `feed quiet ${minutesOf(quietMilliseconds,)} min`;
  /**
   The call the run has open, when it has one.
   */
  const call = (openCall === undefined)
    ? ''
    : `, ${openCallTextOf({
      openCall,
      elapsedMilliseconds: unit.elapsedMilliseconds,
    },)}`;
  return `OVERDUE ${unit.unitName}: up ${minutesOf(unit.elapsedMilliseconds,)} min, and ${percentTextOf(OVERDUE_PERCENTILE,)} of ${String(finishedRuns,)} finished runs were done within ${minutesOf(limitMilliseconds,)} min; ${quiet}${call}; ${where}`;
}
