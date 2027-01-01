/**
 Counting lines of a running session's log and waiting for what the app writes there.

 @packageDocumentation
 */

import { newestSweepHasEnded, } from './imitated-storage/newest-sweep-has-ended.ts';
import { pollUntilDeadline, } from './poll.ts';
import type { Session, } from './session.ts';

/**
 Pause between two reads of the log while waiting, in milliseconds.
 */
const PROBE_POLL_MS = 100;

/**
 Counts the lines of a session's log that contain a text.
 
 @param session - running session
 
 @param text - text a line must contain
 
 @returns how many lines contain it
 
 @example
 ```ts
 await countLogLines({ session, text: 'measured; upsert queued', });
 ```
 */
export async function countLogLines(
  {
    session,
    text,
  }: {
    readonly session: Session;
    readonly text: string;
  },
): Promise<number> {
  return (await session.lines())
    .filter(function contains(line,): boolean {
      return line.includes(text,);
    },)
    .length;
}

/**
 Waits until the log has gained a number of lines with a text.
 
 @param session - running session
 
 @param text - text a line must contain
 
 @param atLeast - total number of lines with the text wanted
 
 @param timeoutMs - how long to wait, in milliseconds
 
 @returns whether the count was reached in time
 
 @example
 ```ts
 await waitForLogLines({ session, text: 'warming sweep finished', atLeast: 1, timeoutMs: 30_000, });
 ```
 */
export async function waitForLogLines(
  {
    session,
    text,
    atLeast,
    timeoutMs,
  }: {
    readonly atLeast: number;
    readonly session: Session;
    readonly text: string;
    readonly timeoutMs: number;
  },
): Promise<boolean> {
  return await pollUntilDeadline({
    timeoutMs,
    intervalMs: PROBE_POLL_MS,
    check: async function reached(): Promise<boolean> {
      return (await countLogLines({
        session,
        text,
      },)) >= atLeast;
    },
  },);
}

/**
 Waits until the app has nothing left to measure: the sweep that started last ended by itself.
 
 @param session - running session
 
 @param timeoutMs - how long to wait, in milliseconds
 
 @returns whether measuring ended in time
 
 @example
 ```ts
 await waitForMeasuringToEnd({ session, timeoutMs: 30_000, });
 ```
 */
export async function waitForMeasuringToEnd(
  {
    session,
    timeoutMs,
  }: {
    readonly session: Session;
    readonly timeoutMs: number;
  },
): Promise<boolean> {
  return await pollUntilDeadline({
    timeoutMs,
    intervalMs: PROBE_POLL_MS,
    check: async function ended(): Promise<boolean> {
      return newestSweepHasEnded(await session.lines(),);
    },
  },);
}
