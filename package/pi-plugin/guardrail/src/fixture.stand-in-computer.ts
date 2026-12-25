/**
 A computer held in memory for the note before heavy work, loaded or idle as a case asks,
 so a case reads nothing of the host, waits for no time and needs no load of its own.

 Its disks are those of the stand-in that `mvm`'s disk cases use.

 @module
 */

import {
  diskstatsText,
  mountLine,
  standInSources,
} from '@monochromatic-dev/mvm-cli/ts/backend/fixture.disks-of-a-machine.ts';
import type { NoteSources, } from '../dist/final/node/index.mjs';

//region Constants

/**
 Whole, the base of a percentage.
 */
const PERCENT = 100;

/**
 Milliseconds the stand-in clock moves between the two reads of the disk's counter.
 */
const CLOCK_STEP_MS = 1_000;

/**
 Longest a note of a stand-in computer may take, far above what reading memory takes.
 */
const STAND_IN_DEADLINE_MS = 10_000;

/**
 Paths of the stand-in file system: two checkouts, one holding a Rust crate.
 */
const STANDING_PATHS: ReadonlySet<string> = new Set([
  '/home/me/other/.git',
  '/repo/.git',
  '/repo/package/crate/Cargo.toml',
  '/repo/pants.toml',
],);

//endregion Constants

//region Computer

/**
 What a case sets of the stand-in computer. Everything left out is idle.
 */
type StandInLoad = {
  /**
   Memory in use, in percent.
   */
  readonly memory?: number;
  /**
   Processor time in use between its two reads, in percent.
   */
  readonly processor?: number;
  /**
   Share of time the disk had work, in percent.
   */
  readonly diskBusy?: number;
  /**
   Disk space in use, in percent.
   */
  readonly diskSpace?: number;
  /**
   Command lines of running processes, by process number.
   */
  readonly processes?: Readonly<Record<string, readonly string[]>>;
};

/**
 Sources of a note on a stand-in computer, with the files the probe read.
 */
type StandInNoteComputer = {
  readonly sources: NoteSources;
  /**
   Files the load probe and the process table were asked for, in order.
   */
  readonly reads: readonly string[];
};

/**
 Builds the sources of a note for one computer.

 @param load - what is busy, nothing by default

 @returns sources and the record of what was read

 @example
 ```ts
 const computer = standInComputer({ memory: 90 });
 ```
 */
function standInComputer({
  memory = 0,
  processor = 0,
  diskBusy = 0,
  diskSpace = 0,
  processes = {},
}: StandInLoad = {},): StandInNoteComputer {
  /**
   Files asked for.
   */
  const reads: string[] = [];
  /**
   How often the processor's counters were read.
   */
  const processorReads = { count: 0, };
  /**
   The machine of `mvm`'s disk cases: one disk that holds everything.
   */
  const disks = standInSources({
    computer: {
      mounts: [mountLine({
        device: '8:0',
        fileSystem: 'ext4',
        mountPoint: '/',
        source: '/dev/sda',
      },),],
      devices: [{
        name: 'sda',
        number: '8:0',
      },],
    },
    counters: [
      diskstatsText({ sda: 0, },),
      diskstatsText({ sda: (diskBusy * CLOCK_STEP_MS) / PERCENT, },),
    ],
    elapsedMs: CLOCK_STEP_MS,
  },);
  return {
    reads,
    sources: {
      deadlineMs: STAND_IN_DEADLINE_MS,
      files: {
        exists: async function stands(path: string,) {
          return STANDING_PATHS.has(path,);
        },
        home: '/home/me',
      },
      load: {
        ...disks,
        listDirectory: async function list(path: string,) {
          reads.push(path,);
          return (path === '/proc') ? Object.keys(processes,) : await disks.listDirectory(path,);
        },
        readText: async function read(path: string,) {
          reads.push(path,);
          if (path === '/proc/stat') {
            /**
             Time counted by this read: none at the first, a whole interval at the second.
             */
            const passed = processorReads.count * PERCENT;
            /**
             Busy and idle time of it.
             */
            const busy = (passed * processor) / PERCENT;
            processorReads.count += 1;
            return `cpu  ${String(busy,)} 0 0 ${String(PERCENT + passed - busy,)} 0 0 0 0 0 0\n`;
          }
          if (path === '/proc/meminfo')
            return `MemTotal: ${String(PERCENT,)} kB\nMemAvailable: ${String(PERCENT - memory,)} kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n`;
          if (path.endsWith('/cmdline',)) {
            /**
             Words of the process the path names.
             */
            const words = processes[path.slice(
              '/proc/'.length,
              -'/cmdline'.length,
            )] ?? [];
            return words.map(function ended(word,) {
              return `${word}\0`;
            },)
              .join('',);
          }
          return await disks.readText(path,);
        },
        statfs: async function space() {
          return {
            bavail: PERCENT - diskSpace,
            bfree: PERCENT - diskSpace,
            blocks: PERCENT,
            bsize: 1,
          };
        },
      },
    },
  };
}

//endregion Computer

export { standInComputer, };
export type {
  StandInLoad,
  StandInNoteComputer,
};
