/**
 Gives a started hook a stand-in computer to read, loaded or idle, so a test needs no load of its own.

 Loaded with `node --import` before the program under test:
 it answers the few files and questions the load probe asks, and everything else stays the computer's own.
 `STAND_IN_MEMORY_USED_PERCENT` sets how much of the memory is in use.

 @module
 */

import { syncBuiltinESMExports, } from 'node:module';
import fs from 'node:fs/promises';

//region Stand-in

/**
 Whole, the base of a percentage.
 */
const PERCENT = 100;

/**
 How much of the memory is in use, in percent.
 */
const memoryUsedPercent = Number(process
  .env
  .STAND_IN_MEMORY_USED_PERCENT,);

/**
 Processor time counted so far; each read finds that all of the time since the last one was idle.
 */
const processor = { idle: 0, };

/**
 The computer's own file reading.
 */
const readFile = fs.readFile
  .bind(fs,);

/**
 Answers for the files the probe reads.
 */
const standIns: ReadonlyMap<string, () => string> = new Map<string, () => string>([
  [
    '/proc/stat',
    function idleProcessor(): string {
      processor.idle += PERCENT;
      /**
       Times of the one processor, idle all along.
       */
      const times = `0 0 0 ${String(processor.idle,)} 0 0 0 0 0 0`;
      return `cpu  ${times}\ncpu0 ${times}\n`;
    },
  ],
  [
    '/proc/meminfo',
    function memory(): string {
      return `MemTotal: ${String(PERCENT,)} kB\nMemAvailable: ${String(PERCENT - memoryUsedPercent,)} kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n`;
    },
  ],
  [
    '/proc/diskstats',
    function noDisk(): string {
      return '';
    },
  ],
],);

/**
 Answers for any folder with an empty file system.

 @returns statistics of a file system with no block in use
 */
async function emptyFileSystem(): Promise<Readonly<Record<string, number>>> {
  return await Promise.resolve({
    bavail: PERCENT,
    bfree: PERCENT,
    blocks: PERCENT,
    bsize: 1,
  },);
}

// Reads a file, or answers for it where the stand-in computer does, with the signature of the function it replaces.
Object.defineProperty(
  fs,
  'readFile',
  {
    value: async function readFileOrStandIn(
      path: Parameters<typeof readFile>[0],
      options?: Parameters<typeof readFile>[1],
    ): Promise<unknown> {
      /**
       Stand-in answer of this path, if it has one.
       */
      const answer = ((typeof path) === 'string') ? standIns.get(path,) : undefined;
      // The call is passed on with whatever it was given, whichever of the many forms of `readFile` it is.
      return (answer === undefined)
        ? await Reflect.apply(
          readFile,
          fs,
          [
            path,
            options,
          ],
        )
        : answer();
    },
  },
);
Object.defineProperty(
  fs,
  'statfs',
  { value: emptyFileSystem, },
);
// Named imports of `node:fs/promises` follow the replaced functions from here on.
syncBuiltinESMExports();

//endregion Stand-in
