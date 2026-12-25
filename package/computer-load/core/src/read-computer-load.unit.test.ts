/**
 Controls for the local resource probe and toolchain check: the `LXO` threshold
 on every resource just below, at and just above it, the line for what a job
 asks, zero swap, missing and
 unparseable readings, a failing nvidia-smi, and the local toolchain check.

 Every case uses fixture texts and numbers handed to the probe: no case reads
 this host's `/proc`, starts `nvidia-smi`, or generates synthetic load, and the
 CPU sample interval resolves immediately through the injected wait.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CPU_SAMPLE_INTERVAL_MS,
  describeResourceReading,
  jobPassingTheLine,
  LXO_JOB_THRESHOLD_PERCENT,
  LXO_THRESHOLD_PERCENT,
  probeLocalResources,
  type GpuProbeAnswer,
  type LocalResourceSources,
} from '../dist/final/node/index.mjs';
import {
  diskstatsText,
  mountLine,
  standInSources,
} from './stand-in-computer.ts';

//region Fixtures

/**
 A missing-file error shaped as the operating system reports one.
 */
function missingError(): Error & { code: string; } {
  return Object.assign(
    new Error('ENOENT: no such file',),
    { code: 'ENOENT', },
  );
}

/**
 One `/proc/stat` text with the aggregate cpu line holding the given busy
 percentage of a 100-jiffy interval after a baseline of 100 idle jiffies.

 Linux writes two spaces after `cpu`, and counts a virtual machine's time in `user` as well as in `guest`.

 @param busy - busy percentage of the interval

 @param guest - part of the busy percentage that virtual machines used

 @returns fixture text

 @example
 ```ts
 cpuStatText({ busy: LXO_THRESHOLD_PERCENT, guest: 0 });
 ```
 */
function cpuStatText({
  busy,
  guest,
}: {
  readonly busy: number;
  readonly guest: number;
},): string {
  return `cpu  ${String(busy,)} 0 0 ${String(100 + (100 - busy),)} 0 0 0 0 ${String(guest,)} 0\n`;
}

/**
 The first CPU sample every fixture starts from: 100 idle jiffies.

 @returns fixture text

 @example
 ```ts
 firstCpuStatText();
 ```
 */
function firstCpuStatText(): string {
  return 'cpu  0 0 0 100 0 0 0 0 0 0\n';
}

/**
 One `/proc/meminfo` fixture with the given memory and swap percentages.

 @param memoryUsed - memory used percentage

 @param swapUsed - swap used percentage, or zero total swap when `zeroSwap`

 @param zeroSwap - whether the fixture reports no swap at all

 @returns fixture text

 @example
 ```ts
 meminfoText({ memoryUsed: LXO_THRESHOLD_PERCENT, swapUsed: 0 });
 ```
 */
function meminfoText({
  memoryUsed,
  swapUsed = 0,
  zeroSwap = false,
}: {
  readonly memoryUsed: number;
  readonly swapUsed?: number;
  readonly zeroSwap?: boolean;
},): string {
  if (zeroSwap) {
    return `MemTotal: 100 kB\nMemAvailable: ${String(100 - memoryUsed,)} kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n`;
  }
  return `MemTotal: 100 kB\nMemAvailable: ${String(100 - memoryUsed,)} kB\nSwapTotal: 100 kB\nSwapFree: ${
    String(100 - swapUsed,)
  } kB\n`;
}

/**
 Builds fixture sources for one probe.

 @param options - readings the fixture supplies

 @returns fixture sources

 @example
 ```ts
 const probe = await probeLocalResources(fixtureSources({ memoryUsed: LXO_THRESHOLD_PERCENT }));
 ```
 */
function fixtureSources({
  cpuBusy,
  cpuGuest,
  diskUsed,
  gpu,
  memoryUsed,
  processors = 0,
  statfsError,
  swapUsed,
  unparseable,
  waits,
  zeroSwap,
}: {
  readonly cpuBusy?: number;
  readonly cpuGuest?: number;
  readonly diskUsed?: number;
  readonly gpu?: GpuProbeAnswer;
  readonly memoryUsed?: number;
  readonly processors?: number;
  readonly statfsError?: Error;
  readonly swapUsed?: number;
  readonly unparseable?: boolean;
  readonly waits?: number[];
  readonly zeroSwap?: boolean;
} = {},): LocalResourceSources {
  /**
   CPU sample count, which chooses the baseline or the measured sample.
   */
  const cpuState = { reads: 0, };
  return {
    cpuSampleIntervalMs: 1,
    dataDir: '/fixture/data',
    gpu: async function gpuAnswer(): Promise<GpuProbeAnswer> {
      return gpu ?? {
        kind: 'measured',
        text: '0, 100, 0\n',
      };
    },
    readText: async function read(path: string,): Promise<string> {
      if (unparseable === true) {
        return 'not parseable at all\n';
      }
      if (path === '/proc/stat') {
        cpuState.reads += 1;
        return (cpuState.reads === 1)
          ? firstCpuStatText()
          : `${cpuStatText({
            busy: cpuBusy ?? 0,
            guest: cpuGuest ?? 0,
          },)}${
            Array.from(
              { length: processors, },
              function oneProcessor(_nothing, index,) {
                return `cpu${String(index,)} 0 0 0 0 0 0 0 0 0 0\n`;
              },
            )
              .join('',)
          }intr 1\n`;
      }
      if (path === '/proc/meminfo') {
        return meminfoText({
          memoryUsed: memoryUsed ?? 0,
          ...(swapUsed === undefined ? {} : { swapUsed, }),
          ...(zeroSwap === undefined ? {} : { zeroSwap, }),
        });
      }
      throw missingError();
    },
    statfs: async function stat() {
      if (statfsError !== undefined) {
        throw statfsError;
      }
      /**
       Used percentage of the fixture filesystem.
       */
      const used = diskUsed ?? 0;
      return {
        bavail: 100 - used,
        bfree: 100 - used,
        blocks: 100,
        bsize: 4_096,
      };
    },
    listDirectory: async function list(): Promise<readonly string[]> {
      throw missingError();
    },
    now: function still(): number {
      return 0;
    },
    resolvePath: async function same(path: string,): Promise<string> {
      return path;
    },
    wait: async function waitMs(milliseconds: number,): Promise<void> {
      waits?.push(milliseconds,);
    },
    worktreeDir: '/fixture/work',
  };
}

/**
 One reading by resource name, failing when the probe did not produce it.

 @param readings - probe readings

 @param resource - resource name to find

 @returns the reading

 @example
 ```ts
 readingOf({ readings, resource: 'memory' });
 ```
 */
function readingOf({
  readings,
  resource,
}: {
  readonly readings: Awaited<ReturnType<typeof probeLocalResources>>['readings'];
  readonly resource: string;
},) {
  /**
   The matching reading.
   */
  const found = readings.find(function sameName(reading,) {
    return reading.resource === resource;
  },);
  if (found === undefined)
    throw new Error(`the probe produced no reading named ${resource}`,);
  return found;
}

/**
 Whole, the base of a percentage.
 */
const PERCENT = 100;

/**
 Kibibytes per mebibyte, the step between `/proc/meminfo`'s unit and a job's.
 */
const KIBIBYTES_PER_MEBIBYTE = 1_024;

/**
 Processors of the stand-in computer: one for each percent, so that a number of
 them is its own percentage.
 */
const PROCESSORS = PERCENT;

/**
 Memory of the meminfo fixture, in mebibytes: its total is `PERCENT` KiB.
 */
const MEBIBYTES_OF_ONE_PERCENT = 1 / KIBIBYTES_PER_MEBIBYTE;

//endregion Fixtures

await describe({
  name: 'local resource probe under the LXO threshold',
  children: [
    ...([
      'cpu',
      'memory',
      'swap',
      'disk-data-dir',
      'gpu-memory',
      'gpu-utilization',
    ]).flatMap(function buildBoundaryCases(resource,) {
      return [
        {
          atOrAbove: false,
          share: LXO_THRESHOLD_PERCENT - 1,
        },
        {
          atOrAbove: true,
          share: LXO_THRESHOLD_PERCENT,
        },
        {
          atOrAbove: true,
          share: LXO_THRESHOLD_PERCENT + 1,
        },
      ].map(function buildCase({ atOrAbove, share, },): ReturnType<typeof it> {
        return it({
          name: `${resource} at ${String(share,)}% ${atOrAbove ? 'reaches' : 'stays below'} the LXO threshold`,
          fn: async () => {
            /**
             Probe answer for this fixture.
             */
            const probe = await probeLocalResources(fixtureSources({
              cpuBusy: share,
              diskUsed: share,
              gpu: {
                kind: 'measured',
                text: (resource === 'gpu-utilization')
                  ? `0, 100, ${String(share,)}\n`
                  : `${String(share,)}, 100, 0\n`,
              },
              memoryUsed: share,
              swapUsed: share,
            },),);
            /**
             The reading this case tests.
             */
            const reading = readingOf({
              readings: probe.readings,
              resource,
            },);
            expect(reading.status,).toBe('measured',);
            expect(reading.fraction,).toBeCloseTo(share / PERCENT, 4,);
            expect(reading.atOrAboveThreshold,).toBe(atOrAbove,);
            expect(probe.atOrAboveThreshold,).toBe(atOrAbove,);
          },
        },);
      },);
    },),
    it({
      name: 'skips swap when the machine has none, without sending work away',
      fn: async () => {
        /**
         Probe answer with zero total swap.
         */
        const probe = await probeLocalResources(fixtureSources({
          zeroSwap: true,
        },),);
        /**
         The swap reading.
         */
        const swap = readingOf({
          readings: probe.readings,
          resource: 'swap',
        },);
        expect(swap.status,).toBe('skipped',);
        expect(swap.atOrAboveThreshold,).toBe(false,);
        expect(probe.atOrAboveThreshold,).toBe(false,);
      },
    },),
    it({
      name: 'records missing files and an absent nvidia-smi as not available, not as pressure',
      fn: async () => {
        /**
         Probe answer with every file missing and no GPU.
         */
        const probe = await probeLocalResources({
          cpuSampleIntervalMs: 1,
          dataDir: '/fixture/data',
          gpu: async function absent(): Promise<GpuProbeAnswer> {
            return { kind: 'absent', };
          },
          readText: async function missing(): Promise<string> {
            throw missingError();
          },
          statfs: async function missingStat() {
            throw missingError();
          },
          listDirectory: async function missingList(): Promise<readonly string[]> {
            throw missingError();
          },
          now: function still(): number {
            return 0;
          },
          resolvePath: async function missingPath(): Promise<string> {
            throw missingError();
          },
          wait: async function noWait(): Promise<void> {},
          worktreeDir: '/fixture/work',
        },);
        expect(probe.atOrAboveThreshold,).toBe(false,);
        for (const reading of probe.readings) {
          expect(reading.status,).not.toBe('measured',);
          expect(reading.atOrAboveThreshold,).toBe(false,);
        }
        expect(readingOf({
          readings: probe.readings,
          resource: 'memory',
        },).status,).toBe('absent',);
        expect(readingOf({
          readings: probe.readings,
          resource: 'gpu',
        },).status,).toBe('absent',);
      },
    },),
    it({
      name: 'records unparseable files and a failing nvidia-smi as unknown, without sending work away',
      fn: async () => {
        /**
         Probe answer with unparseable files and a failed GPU query.
         */
        const probe = await probeLocalResources(fixtureSources({
          gpu: {
            kind: 'failed',
            reason: 'nvidia-smi exited 9',
          },
          statfsError: Object.assign(
            new Error('EACCES: permission denied',),
            { code: 'EACCES', },
          ),
          unparseable: true,
        },),);
        expect(probe.atOrAboveThreshold,).toBe(false,);
        for (const resource of [
          'cpu',
          'memory',
          'swap',
          'disk-data-dir',
          'gpu',
        ]) {
          expect(readingOf({
            readings: probe.readings,
            resource,
          },).status,).toBe('unknown',);
        }
      },
    },),
    it({
      name: 'waits the 250 ms sample interval between the two CPU reads',
      fn: async () => {
        /**
         Waits the probe asked for.
         */
        const waits: number[] = [];
        /**
         Fixture sources without an interval override.
         */
        const sources = fixtureSources({ waits, },);
        delete (sources as { cpuSampleIntervalMs?: number; }).cpuSampleIntervalMs;
        await probeLocalResources(sources,);
        expect(waits,).toEqual([CPU_SAMPLE_INTERVAL_MS,],);
      },
    },),
    it({
      name: 'counts the time of virtual machines once, although Linux writes it in two columns',
      fn: async () => {
        /**
         Probe answer for a half busy processor whose whole work is virtual machines.
         */
        const probe = await probeLocalResources(fixtureSources({
          cpuBusy: 50,
          cpuGuest: 50,
        },),);
        expect(readingOf({
          readings: probe.readings,
          resource: 'cpu',
        },).fraction,).toBeCloseTo(0.5, 4,);
      },
    },),
    it({
      name: 'describes a reading with its resource, fraction and source',
      fn: async () => {
        /**
         Probe answer at the threshold for memory.
         */
        const probe = await probeLocalResources(fixtureSources({ memoryUsed: LXO_THRESHOLD_PERCENT, },),);
        /**
         The memory reading's sentence.
         */
        const sentence = describeResourceReading(readingOf({
          readings: probe.readings,
          resource: 'memory',
        },),);
        expect(sentence,).toContain('memory',);
        expect(sentence,).toContain('/proc/meminfo',);
        expect(sentence,).toContain('at or above',);
      },
    },),
  ],
},);

await describe({
  name: jobPassingTheLine.name,
  children: [
    ...(['cpu', 'memory',] as const).flatMap(function buildResource(resource,) {
      return [
        {
          passes: false,
          share: LXO_JOB_THRESHOLD_PERCENT,
        },
        {
          passes: true,
          share: LXO_JOB_THRESHOLD_PERCENT + 1,
        },
      ].map(function buildCase({ passes, share, },): ReturnType<typeof it> {
        return it({
          name: `an idle computer ${passes ? 'passes over' : 'takes'} a job asking for ${String(share,)}% of its ${resource}`,
          fn: async () => {
            /**
             An idle computer.
             */
            const probe = await probeLocalResources(fixtureSources({ processors: PROCESSORS, },),);
            expect(probe.atOrAboveThreshold,).toBe(false,);
            /**
             Why the job is passed over, or empty text.
             */
            const said = jobPassingTheLine({
              ask: {
                memoryMiB: (resource === 'memory') ? share * MEBIBYTES_OF_ONE_PERCENT : 0,
                processors: (resource === 'cpu') ? share : 0,
              },
              readings: probe.readings,
            },);
            expect(said.startsWith(`${resource}: `,),).toBe(passes,);
            expect(said.includes(`${String(LXO_JOB_THRESHOLD_PERCENT,)}% LXO line`,),).toBe(passes,);
          },
        },);
      },);
    },),
    it({
      name: 'adds what is in use to what the job asks, and says both and the line in one sentence',
      fn: async () => {
        /**
         Share in use, below the line for what is in use.
         */
        const inUse = LXO_THRESHOLD_PERCENT - 1;
        /**
         Share the job asks for, one more than the room left below the job line.
         */
        const asked = (LXO_JOB_THRESHOLD_PERCENT - inUse) + 1;
        /**
         A computer with that much in use.
         */
        const probe = await probeLocalResources(fixtureSources({
          cpuBusy: inUse,
          processors: PROCESSORS,
        },),);
        expect(jobPassingTheLine({
          ask: {
            memoryMiB: 0,
            processors: asked,
          },
          readings: probe.readings,
        },),).toBe(
          `cpu: ${inUse.toFixed(2,)} of ${String(PROCESSORS,)} processors are in use and this job asks for ${String(asked,)} more, which would pass the ${String(LXO_JOB_THRESHOLD_PERCENT,)}% LXO line for a job, read from /proc/stat`,
        );
      },
    },),
    it({
      name: 'says nothing about a resource without a reading or a processor count',
      fn: async () => {
        /**
         A computer whose `/proc/stat` has no line per processor and whose memory
         cannot be read.
         */
        const probe = await probeLocalResources(fixtureSources(),);
        expect(jobPassingTheLine({
          ask: {
            memoryMiB: 0,
            processors: PROCESSORS * 2,
          },
          readings: probe.readings,
        },),).toBe('',);
        expect(jobPassingTheLine({
          ask: {
            memoryMiB: PROCESSORS,
            processors: PROCESSORS,
          },
          readings: [],
        },),).toBe('',);
      },
    },),
  ],
},);


await describe({
  name: 'probe timing',
  children: [
    it({
      name: 'reads the disks while the processor is sampled, so that their interval adds no time',
      fn: async () => {
        /**
         Waits under way now, and the most that ever were at once.
         */
        const waits = {
          most: 0,
          now: 0,
        };
        /**
         Sources of a computer with one mount and one disk.
         */
        const diskSources = standInSources({
          computer: {
            devices: [
              { name: 'sda', number: '8:0', },
            ],
            mounts: [
              mountLine({ device: '8:0', fileSystem: 'ext4', mountPoint: '/', source: '/dev/sda', },),
            ],
          },
          counters: [
            diskstatsText({ sda: 0, },),
            diskstatsText({ sda: 10, },),
          ],
          elapsedMs: 10,
        },);
        /**
         The same sources with a processor, memory and waits counted for their overlap.
         */
        const base: LocalResourceSources = {
          ...diskSources,
          readText: async function read(path: string,): Promise<string> {
            if (path === '/proc/stat')
              return 'cpu  0 0 0 1 0 0 0 0 0 0\n';
            if (path === '/proc/meminfo')
              return 'MemTotal: 100 kB\nMemAvailable: 100 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n';
            return await diskSources.readText(path,);
          },
          statfs: async function empty(): Promise<{ readonly bavail: number; readonly bfree: number; readonly blocks: number; readonly bsize: number; }> {
            return { bavail: 100, bfree: 100, blocks: 100, bsize: 1, };
          },
          wait: async function counted(): Promise<void> {
            waits.now += 1;
            waits.most = Math.max(waits.most, waits.now,);
            await new Promise(function nextTurn(resolve) {
              setImmediate(resolve,);
            },);
            waits.now -= 1;
          },
        };
        await probeLocalResources(base,);
        // The processor's interval and the disks', both asked for at once.
        expect(waits.most,).toBe(2,);
      },
    },),
  ],
},);
