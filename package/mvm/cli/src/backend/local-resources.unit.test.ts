/**
 Controls for the local resource probe and toolchain check: the 60% LXO
 threshold on every resource at 59, 60 and 61 percent, zero swap, missing and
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
  checkLocalToolchain,
  CPU_SAMPLE_INTERVAL_MS,
  describeResourceReading,
  LXO_THRESHOLD_PERCENT,
  probeLocalResources,
  type GpuProbeAnswer,
  type LocalResourceSources,
  type LocalToolchainSources,
} from '../../dist/final/node/index.mjs';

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
 cpuStatText({ busy: 60, guest: 0 });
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
 meminfoText({ memoryUsed: 60, swapUsed: 0 });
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
 const probe = await probeLocalResources(fixtureSources({ memoryUsed: 60 }));
 ```
 */
function fixtureSources({
  cpuBusy,
  cpuGuest,
  diskUsed,
  gpu,
  memoryUsed,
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
          : cpuStatText({
            busy: cpuBusy ?? 0,
            guest: cpuGuest ?? 0,
          },);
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

//endregion Fixtures

await describe({
  name: 'local resource probe under the LXO threshold',
  children: [
    it({
      name: 'holds the threshold constant at the 60% LXO rule',
      fn: async () => {
        expect(LXO_THRESHOLD_PERCENT,).toBe(60,);
        expect(CPU_SAMPLE_INTERVAL_MS,).toBe(250,);
      },
    },),
    ...([
      {
        fraction: 59,
        resource: 'cpu',
      },
      {
        fraction: 59,
        resource: 'memory',
      },
      {
        fraction: 59,
        resource: 'swap',
      },
      {
        fraction: 59,
        resource: 'disk-data-dir',
      },
      {
        fraction: 59,
        resource: 'gpu-memory',
      },
      {
        fraction: 59,
        resource: 'gpu-utilization',
      },
    ]).map(function buildBelowCase(testCase,): ReturnType<typeof it> {
      return it({
        name: `${testCase.resource} at 59% stays below the LXO threshold`,
        fn: async () => {
          /**
           Probe answer for this fixture.
           */
          const probe = await probeLocalResources(fixtureSources({
            cpuBusy: 59,
            diskUsed: 59,
            gpu: {
              kind: 'measured',
              text: (testCase.resource === 'gpu-utilization')
                ? '10, 100, 59\n'
                : '59, 100, 10\n',
            },
            memoryUsed: 59,
            swapUsed: 59,
          },),);
          /**
           The reading this case tests.
           */
          const reading = readingOf({
            readings: probe.readings,
            resource: testCase.resource,
          },);
          expect(reading.status,).toBe('measured',);
          expect(reading.atOrAboveThreshold,).toBe(false,);
          expect(reading.fraction,).toBeCloseTo(0.59, 4,);
        },
      },);
    },),
    ...([
      'cpu',
      'memory',
      'swap',
      'disk-data-dir',
      'gpu-memory',
      'gpu-utilization',
    ]).flatMap(function buildBoundaryCases(resource,) {
      return [
        it({
          name: `${resource} at 60% is at the LXO threshold`,
          fn: async () => {
            /**
             Probe answer for this fixture.
             */
            const probe = await probeLocalResources(fixtureSources({
              cpuBusy: 60,
              diskUsed: 60,
              gpu: {
                kind: 'measured',
                text: (resource === 'gpu-utilization')
                  ? '10, 100, 60\n'
                  : '60, 100, 10\n',
              },
              memoryUsed: 60,
              swapUsed: 60,
            },),);
            /**
             The reading this case tests.
             */
            const reading = readingOf({
              readings: probe.readings,
              resource,
            },);
            expect(reading.atOrAboveThreshold,).toBe(true,);
            expect(probe.atOrAboveThreshold,).toBe(true,);
            expect(probe.thresholdResource,).toBeDefined();
          },
        },),
        it({
          name: `${resource} at 61% is above the LXO threshold`,
          fn: async () => {
            /**
             Probe answer for this fixture.
             */
            const probe = await probeLocalResources(fixtureSources({
              cpuBusy: 61,
              diskUsed: 61,
              gpu: {
                kind: 'measured',
                text: (resource === 'gpu-utilization')
                  ? '10, 100, 61\n'
                  : '61, 100, 10\n',
              },
              memoryUsed: 61,
              swapUsed: 61,
            },),);
            /**
             The reading this case tests.
             */
            const reading = readingOf({
              readings: probe.readings,
              resource,
            },);
            expect(reading.atOrAboveThreshold,).toBe(true,);
            expect(probe.atOrAboveThreshold,).toBe(true,);
          },
        },),
      ];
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
         Probe answer at 60% memory.
         */
        const probe = await probeLocalResources(fixtureSources({ memoryUsed: 60, },),);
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
  name: checkLocalToolchain.name,
  children: [
    it({
      name: 'admits Linux with usable KVM and both tools found',
      fn: async () => {
        /**
         Toolchain sources with every piece present.
         */
        const sources: LocalToolchainSources = {
          executableExists: async function exists() {
            return true;
          },
          kvmUsable: async function usable() {
            return true;
          },
          platform: 'linux',
          tools: async function tools() {
            return {
              qemuImg: {
                argv: ['qemu-img',],
                origin: 'path',
              },
              virsh: {
                argv: ['virsh',],
                origin: 'path',
              },
            };
          },
        };
        /**
         What the check answered.
         */
        const check = await checkLocalToolchain(sources,);
        expect(check.usable,).toBe(true,);
        expect(check.reason,).toBe('',);
      },
    },),
    it({
      name: 'refuses a non-Linux platform, missing KVM and missing tools, naming each',
      fn: async () => {
        /**
         Toolchain sources missing every piece.
         */
        const sources: LocalToolchainSources = {
          executableExists: async function missing() {
            return false;
          },
          kvmUsable: async function missing() {
            return false;
          },
          platform: 'darwin',
          tools: async function tools() {
            return {
              qemuImg: {
                argv: ['qemu-img',],
                origin: 'path',
              },
              virsh: {
                argv: ['virsh',],
                origin: 'path',
              },
            };
          },
        };
        /**
         What the check answered.
         */
        const check = await checkLocalToolchain(sources,);
        expect(check.usable,).toBe(false,);
        expect(check.reason,).toContain('darwin',);
        expect(check.reason,).toContain('/dev/kvm',);
        expect(check.reason,).toContain('virsh',);
        expect(check.reason,).toContain('qemu-img',);
      },
    },),
  ],
},);
