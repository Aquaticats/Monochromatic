/**
 What the storage calls of one start of the program add up to, beyond the totals by thread.

 @packageDocumentation
 */

import { withoutDeviceId, } from './path-without-device-id.ts';
import type { Call, } from './trace.ts';

/**
 Milliseconds in a day.
 */
const MS_PER_DAY = 86_400_000;

/**
 How many of the longest calls are kept.
 */
const LONGEST_KEPT = 5;

/**
 What a wait overlapped: the main thread's storage calls added up, and the longest calls of every thread.

 @param calls - calls of one start of the program

 @param from - when the wait began, in milliseconds since the epoch

 @param to - when it ended

 @returns the main thread's time and count, and the five longest calls of any thread

 @example
 ```ts
 waitedOn({ calls: [], from: 0, to: 100, },);
 ```
 */
export function waitedOn(
  {
    calls,
    from,
    to,
  }: {
    readonly calls: readonly Call[];
    readonly from: number;
    readonly to: number
  },
): {
  mainThreadMs: number;
  mainThreadCalls: number;
  longest: string[]
} {
  /**
   Start and end as times of day, which the trace uses.
   */
  const [start, end,] = [
    from % MS_PER_DAY,
    to % MS_PER_DAY,
  ];
  /**
   Calls that ran during the wait.
   */
  const during = calls.filter(function overlaps(call,): boolean {
    return (call.atMs < end) && ((call.atMs + call.tookMs) > start);
  },);
  /**
   Those of the thread that draws the window and takes the keys.
   */
  const onMain = during.filter(function isMain(call,): boolean {
    return call.thread === 'main';
  },);
  return {
    mainThreadMs: Math.round(onMain.reduce(
      function add(
        sum,
        call,
      ): number {
        return sum + call.tookMs;
      },
      0,
    ),),
    mainThreadCalls: onMain.length,
    longest: during.toSorted(function longestFirst(
      a,
      b,
    ): number {
      return b.tookMs - a.tookMs;
    },)
      .slice(
      0,
      LONGEST_KEPT,
      )
      .map(function describe(call,): string {
        return `${call.thread} ${call.name} ${call.path} ${call.tookMs
          .toFixed(0,)} ms`;
      },),
  };
}

/**
 Every `fsync` of one start, counted by the file it forced to the disk.

 @param calls - calls of one start of the program

 @returns counts keyed by thread and path

 @example
 ```ts
 forcedFiles([],);
 ```
 */
export function forcedFiles(calls: readonly Call[],): Record<string, number> {
  /**
   Count by thread and path, with the device's long identifier cut out.
   */
  const counts: Record<string, number> = {};
  for (const call of calls) {
    if ((call.name !== 'fsync') && (call.name !== 'fdatasync'))
      continue;
    /**
     Thread and file.
     */
    const key = `${call.thread} ${withoutDeviceId(call.path,)}`;
    counts[key] = (counts[key] ?? 0) + 1;
  }
  return counts;
}

/**
 How often a file of one kind was opened, as the files of a library under test.

 @param calls - calls of one start of the program

 @param ending - what such a file's path ends with, as an extension with its point

 @returns the count of opens

 @example
 ```ts
 opensOfFilesEndingIn({ calls: [], ending: '.wav', },);
 ```
 */
export function opensOfFilesEndingIn(
  {
    calls,
    ending,
  }: {
    readonly calls: readonly Call[];
    readonly ending: string;
  },
): number {
  return calls.filter(function opensOne(call,): boolean {
    return (call.name === 'openat')
      && call.path
        .endsWith(ending,);
  },)
    .length;
}
