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
const memoryUsedPercent = Number(process.env
  .STAND_IN_MEMORY_USED_PERCENT,);

/**
 Processor time counted so far; each read finds that all of the time since the last one was idle.
 */
const processor = { idle: 0, };

/**
 The computer's own file reading.
 */
const readFile = fs.readFile.bind(fs,);

/**
 Answers for the files the probe reads.
 */
const standIns: Readonly<Record<string, () => string>> = {
  '/proc/stat': function idleProcessor() {
    processor.idle += PERCENT;
    return `cpu  0 0 0 ${String(processor.idle,)} 0 0 0 0 0 0\ncpu0 0 0 0 ${String(processor.idle,)} 0 0 0 0 0 0\n`;
  },
  '/proc/meminfo': function memory() {
    return `MemTotal: ${String(PERCENT,)} kB\nMemAvailable: ${String(PERCENT - memoryUsedPercent,)} kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n`;
  },
  '/proc/diskstats': function noDisk() {
    return '';
  },
};

Object.defineProperty(
  fs,
  'readFile',
  {
    value: async function readFileOrStandIn(
      ...args: Parameters<typeof readFile>
    ): Promise<unknown> {
      /**
       Stand-in answer of this path, if it has one.
       */
      const answer = standIns[String(args[0],)];
      return (answer === undefined) ? await readFile(...args,) : answer();
    },
  },
);
Object.defineProperty(
  fs,
  'statfs',
  {
    // An empty file system, whatever the folder.
    value: async function emptyFileSystem() {
      return {
        bavail: PERCENT,
        bfree: PERCENT,
        blocks: PERCENT,
        bsize: 1,
      };
    },
  },
);
// Named imports of `node:fs/promises` follow the replaced functions from here on.
syncBuiltinESMExports();

//endregion Stand-in
