/**
 A computer held in memory for the note before heavy work, loaded or idle as a case asks,
 so a case reads nothing of the host, waits for no time and needs no load of its own.

 @module
 */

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
 The one line of the mount table: one `ext4` disk, `sda`, holds every folder.
 */
const ONE_MOUNT = '1 2 8:0 / / rw,noatime shared:1 - ext4 /dev/sda rw';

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
 Where the files of one process are.
 */
const PROCESS_FOLDER = '/proc/';

/**
 End of the path of one process' command line.
 */
const COMMAND_LINE_FILE = '/cmdline';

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
 Tells whether a path stands in the stand-in file system.

 @param path - path

 @returns whether it is one of the stand-in's

 @example
 ```ts
 await stands('/repo/.git'); // true
 ```
 */
async function stands(path: string,): Promise<boolean> {
  return await Promise.resolve(STANDING_PATHS.has(path,),);
}

/**
 Answers for the graphics card without asking it.

 @returns that there is none to read
 */
async function noGraphicsCard(): Promise<{ readonly kind: 'absent'; }> {
  return await Promise.resolve({ kind: 'absent', } as const,);
}

/**
 Follows the one link the disk lookup needs: from the device's number to its folder.

 @param path - path to resolve

 @returns the path it leads to
 */
async function resolveLink(path: string,): Promise<string> {
  return await Promise.resolve((path === '/sys/dev/block/8:0') ? '/sys/devices/sda' : path,);
}

/**
 Passes a pause of the probe without waiting.
 */
async function noWait(): Promise<void> {
  await Promise.resolve();
}

/**
 Builds the sources of a note for one computer.

 @param memory - memory in use, in percent

 @param processor - processor time in use, in percent

 @param diskBusy - share of time the disk had work, in percent

 @param diskSpace - disk space in use, in percent

 @param processes - command lines of running processes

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
   How often the disk's counter and the clock were read.
   */
  const diskReads = {
    counter: 0,
    clock: 0,
  };
  /**
   Text of one file of the stand-in computer.

   @param path - file asked for

   @returns its contents

   @throws Error for a file the stand-in computer does not have
   */
  function fileText(path: string,): string {
    if (path === '/proc/stat') {
      /**
       Time counted by this read: none at the first, a whole interval at the second.
       */
      const passed = processorReads.count * PERCENT;
      /**
       Busy time of it.
       */
      const busy = (passed * processor) / PERCENT;
      /**
       Idle time of it.
       */
      const idle = (PERCENT + passed) - busy;
      processorReads.count += 1;
      return `cpu  ${String(busy,)} 0 0 ${String(idle,)} 0 0 0 0 0 0\n`;
    }
    if (path === '/proc/meminfo')
      return `MemTotal: ${String(PERCENT,)} kB\nMemAvailable: ${String(PERCENT - memory,)} kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n`;
    if (path === '/proc/self/mountinfo')
      return `${ONE_MOUNT}\n`;
    if (path === '/proc/diskstats') {
      /**
       Reads of the counter before this one.
       */
      const { counter, } = diskReads;
      /**
       Milliseconds the disk had worked by this read: none at the first.
       */
      const worked = (counter
        * diskBusy
        * CLOCK_STEP_MS) / PERCENT;
      diskReads.counter += 1;
      return `   8       0 sda 0 0 0 0 0 0 0 0 0 ${String(worked,)} 0\n`;
    }
    if (path.endsWith(COMMAND_LINE_FILE,)) {
      /**
       Process the path names.
       */
      const pid = path.slice(
        PROCESS_FOLDER.length,
        path.length - COMMAND_LINE_FILE.length,
      );
      /**
       Words of it, each ended by a NUL character.
       */
      const words = (processes[pid] ?? []).map(function ended(word,) {
        return `${word}\0`;
      },);
      return words.join('',);
    }
    throw new Error(`the stand-in computer has no ${path}`,);
  }
  return {
    reads,
    sources: {
      deadlineMs: STAND_IN_DEADLINE_MS,
      files: {
        exists: stands,
        home: '/home/me',
      },
      load: {
        platform: 'linux',
        gpu: noGraphicsCard,
        listDirectory: async function list(path: string,): Promise<readonly string[]> {
          reads.push(path,);
          if (path === '/proc')
            return await Promise.resolve(Object.keys(processes,),);
          // The one disk is no partition and lies on no other device.
          return await Promise.resolve(path.endsWith('/slaves',) ? [] : ['dev',],);
        },
        now: function clock(): number {
          diskReads.clock += 1;
          return diskReads.clock * CLOCK_STEP_MS;
        },
        readText: async function read(path: string,): Promise<string> {
          reads.push(path,);
          return await Promise.resolve(fileText(path,),);
        },
        resolvePath: resolveLink,
        statfs: async function space(): Promise<{
          readonly bavail: number;
          readonly bfree: number;
          readonly blocks: number;
          readonly bsize: number;
        }> {
          return await Promise.resolve({
            bavail: PERCENT - diskSpace,
            bfree: PERCENT - diskSpace,
            blocks: PERCENT,
            bsize: 1,
          },);
        },
        wait: noWait,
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
