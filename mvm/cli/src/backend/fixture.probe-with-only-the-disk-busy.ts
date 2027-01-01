/**
 A stand-in computer whose one drive is busy, for the run-commit backend test.

 The probe goes through this package’s `probeLocalResources`, with the sources
 the computer-load fixture builds.

 @module
 */

import {
  probeLocalResources,
  type LocalResourceProbe,
} from '../../dist/final/node/index.mjs';
import {
  diskstatsText,
  mountLine,
  standInSources,
} from '@monochromatic-dev/computer-load-core/ts/stand-in-computer.ts';

/**
 Percent in a whole.
 */
const PERCENT = 100;

/**
 Kibibytes per gibibyte, the unit `/proc/meminfo` counts in.
 */
const KIBIBYTES_PER_GIBIBYTE = 1_048_576;

/**
 Milliseconds between the two reads of the counters in
 {@link probeWithOnlyTheDiskBusy}: a whole number of them for each percent.
 */
const PROBE_ELAPSED_MS = PERCENT * 10;

/**
 What the probe answers on a computer whose processor and memory are idle, whose
 file systems are empty, and whose one drive, below both folders, is busy for the
 given share of the time.

 It has a processor and a gibibyte of memory for each percent, so that no job of
 the usual size comes near the line for what a job asks: the drive alone decides.

 @param busyPercent - share of the time the drive had work to do

 @returns the probe's answer

 @example
 ```ts
 const probe = await probeWithOnlyTheDiskBusy(LXO_THRESHOLD_PERCENT,);
 ```
 */
export async function probeWithOnlyTheDiskBusy(busyPercent: number,): Promise<LocalResourceProbe> {
  /**
   The drive, its pool and the counters of its two reads.
   */
  const sources = standInSources({
    computer: {
      devices: [
        {
          name: 'nvme0n1',
          number: '259:0',
        },
        {
          name: 'nvme0n1p2',
          number: '259:2',
          partitionOf: 'nvme0n1',
          pool: 'tank',
        },
      ],
      mounts: [mountLine({
        fileSystem: 'zfs',
        mountPoint: '/',
        source: 'tank/root',
      },),],
    },
    counters: [
      diskstatsText({ nvme0n1: 0, },),
      diskstatsText({ nvme0n1: (PROBE_ELAPSED_MS / PERCENT) * busyPercent, },),
    ],
    elapsedMs: PROBE_ELAPSED_MS,
  },);
  /**
   How often `/proc/stat` was read.
   */
  const processor = { reads: 0, };
  return await probeLocalResources({
    ...sources,
    cpuSampleIntervalMs: 1,
    dataDir: '/home/a/.local/share/mvm',
    readText: async function read(path: string,): Promise<string> {
      if (path === '/proc/stat') {
        processor.reads += 1;
        // Only idle time passes between the two reads.
        return `cpu  0 0 0 ${String(PERCENT * processor.reads,)} 0 0 0 0 0 0\n${
          Array.from(
            { length: PERCENT, },
            function oneProcessor(
              _nothing,
              index,
            ) {
              return `cpu${String(index,)} 0 0 0 0 0 0 0 0 0 0\n`;
            },
          )
            .join('',)
        }`;
      }
      if (path === '/proc/meminfo') {
        /**
         All of the memory, all of it available.
         */
        const total = PERCENT * KIBIBYTES_PER_GIBIBYTE;
        return `MemTotal: ${String(total,)} kB\nMemAvailable: ${String(total,)} kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n`;
      }
      return await sources.readText(path,);
    },
    statfs: function emptyFileSystem() {
      return Promise.resolve({
        bavail: PERCENT,
        bfree: PERCENT,
        blocks: PERCENT,
        bsize: 4_096,
      },);
    },
    worktreeDir: '/home/a/work',
  },);
}
