// The three numbers that place an event on the wall clock: when the kernel booted, how long it has run,
// and which boot it is.
//
// /proc/stat's `btime` is the boot time in seconds since the epoch; /proc/uptime's first number is the
// seconds since the same moment, to a hundredth; the boot id file changes on every boot. Together they
// answer "when did this machine go down" without trusting a wall clock that a reset may have moved.

import {
  BTIME_FIELD,
  DECIMAL_RADIX,
  MICROSECONDS_PER_MILLISECOND,
  MILLISECONDS_PER_SECOND,
} from './constants.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { TreeReader, } from './read-tree.ts';

/**
 What a start knows about the boot it runs in.
 */
export type BootClock = {
  /**
   Identifier of this boot, as `/proc/sys/kernel/random/boot_id` reports it.
   */
  readonly bootId: string;
  /**
   Unix seconds the kernel booted.
   */
  readonly bootTimeSeconds: number;
  /**
   Seconds since the boot.
   */
  readonly uptimeSeconds: number;
};

/**
 Reads the boot time out of `/proc/stat`.
 
 @param text - the file's whole text
 
 @returns the seconds since the epoch, or the absence when the file holds no `btime` line

 @example
 ```ts
 readBootTime('cpu 1 2 3\nbtime 1795947535\n',); // { found: true, value: 1795947535 }
 ```
 */
export function readBootTime(text: string,): Found<number> {
  for (const line of text.split('\n',)) {
    /**
     The line's first field and the value beside it, which a `btime` line pairs.
     */
    const [name, value,] = line.trim()
      .split(' ',);
    if ((name !== BTIME_FIELD) || (value === undefined)) continue;
    /**
     The boot time the line holds, when it holds a number.
     */
    const seconds = Number.parseInt(
      value,
      DECIMAL_RADIX,
    );
    return Number.isFinite(seconds,) ? found(seconds,) : NOT_FOUND;
  }
  return NOT_FOUND;
}

/**
 Reads the seconds since boot out of `/proc/uptime`.
 
 @param text - the file's whole text
 
 @returns the first number, or zero when the file holds none

 @example
 ```ts
 readUptime('2562.16 70941.80\n',); // 2562.16
 ```
 */
export function readUptime(text: string,): number {
  /**
   The file's first field, as seconds since boot.
   */
  const value = Number(text.trim()
    .split(' ',)[0],);
  return Number.isFinite(value,) ? value : 0;
}

/**
 Reads the boot clock through a host reader.
 
 @param tree - the host being read
 
 @param files - the three paths to read, overridable so a test can point at a recorded host
 
 @returns the boot id, boot time and uptime; the boot time is zero when `/proc/stat` could not be read

 @example
 ```ts
 await readBootClock({ tree: liveTree(), files: { bootId, stat, uptime, }, },);
 ```
 */
export async function readBootClock({
  tree,
  files,
}: Readonly<{
  tree: TreeReader;
  files: Readonly<{
    bootId: string;
    stat: string;
    uptime: string;
  }>;
}>): Promise<BootClock> {
  /**
   The boot id's text, or the absence when the file cannot be read.
   */
  const bootIdFile = await tree.read(files.bootId,);
  /**
   `/proc/stat`'s text, or the absence when it cannot be read.
   */
  const statFile = await tree.read(files.stat,);
  /**
   `/proc/uptime`'s text, or the absence when it cannot be read.
   */
  const uptimeFile = await tree.read(files.uptime,);
  /**
   The kernel's boot time, or the absence when the file holds no line for it.
   */
  const bootTime = statFile.found ? readBootTime(statFile.value,) : NOT_FOUND;
  return {
    bootId: bootIdFile.found ? bootIdFile.value
      .trim() : '',
    bootTimeSeconds: bootTime.found ? bootTime.value : 0,
    uptimeSeconds: uptimeFile.found ? readUptime(uptimeFile.value,) : 0,
  };
}

/**
 Names the wall-clock time of a moment the kernel stamped in microseconds since boot.
 
 The kernel stamps a line of its ring buffer with the time on the clock `printk` counts from boot
 (`local_clock()`, in `kernel/printk/printk.c`), which is not the wall clock; `/proc/stat`'s `btime` is the
 wall-clock second that clock started at. `btime` is whole seconds, so the answer names the right second and
 can be up to a second earlier than the moment itself.
 
 @param bootTimeSeconds - the boot's start, in seconds since the epoch
 
 @param sinceBootUsec - the kernel's stamp, in microseconds since that clock's zero
 
 @returns the ISO 8601 time, or an empty string when the boot time is unknown

 @example
 ```ts
 bootInstantIso({ bootTimeSeconds: 1795947535, sinceBootUsec: 2550381148, },); // '2026-11-29T11:01:25.381Z'
 ```
 */
export function bootInstantIso({
  bootTimeSeconds,
  sinceBootUsec,
}: Readonly<{
  bootTimeSeconds: number;
  sinceBootUsec: number;
}>): string {
  if (bootTimeSeconds === 0) return '';
  return new Date(
    (bootTimeSeconds * MILLISECONDS_PER_SECOND)
      + Math.floor(sinceBootUsec / MICROSECONDS_PER_MILLISECOND),
  ).toISOString();
}

/**
 Names the wall-clock time of a boot's start as an ISO 8601 string.
 
 @param bootTimeSeconds - seconds since the epoch, as `/proc/stat` reports
 
 @returns the start time, or an empty string when the boot time is unknown

 @example
 ```ts
 bootStartIso(1795947535,); // '2026-11-29T10:18:55.000Z'
 ```
 */
export function bootStartIso(bootTimeSeconds: number,): string {
  return bootTimeSeconds === 0
    ? ''
    : new Date(bootTimeSeconds * MILLISECONDS_PER_SECOND,).toISOString();
}
