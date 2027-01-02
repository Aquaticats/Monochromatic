/**
 Controls for the memory a rented machine gets when the caller names processors
 and no memory, for that ratio living in one place, and for the plain line that
 says a command was killed for memory.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  beamAllocation,
  beamContainerAllocation,
  chooseGcloudCreatePlan,
  cloudRunJobAllocation,
  floorsInEffect,
  memoryGiBForProcessors,
  memoryKillLineIfAny,
  NO_MEMORY_KILL_LINE,
  parseGuestMetrics,
  type ProviderName,
  planCloudOffers,
  runOneShotGuestScript,
  runUsageFromGuestMetrics,
} from '../../dist/final/node/index.mjs';
import { installGuestSyncStandIn, } from '../fixture.guest-sync-stand-in.ts';
import {
  it,
} from '../fixture.test-limits.ts';
import {
  createSandbox,
  runCli,
} from '../fixture.cli-harness.ts';
import {
  awsEnv,
  prepareAwsWorld,
} from './aws/fixture.aws-world.ts';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
} from './price-lists/fixture.price-lists.ts';

//region Fixtures

/**
 Eight processors a rented request names with no memory.
 */
const EIGHT_VCPUS = 8;

/**
 Memory the ratio gives eight processors, in gibibytes.
 */
const EIGHT_PROCESSORS_MEMORY_GIB = 16;

/**
 A stand-in project record a Google Cloud plan reads.
 */
const GCLOUD_PROJECT = {
  id: 'stand-in-project',
  projectArgs: [],
  shortForm: 'st...',
} as const;

/**
 A Google Cloud type with one gibibyte per processor, cheaper than the standard
 type and too small once the ratio sets the floor.
 */
const GCLOUD_HIGHCPU_TYPE = {
  accelerators: [],
  memoryGiB: 8,
  name: 'n4-highcpu-8',
  region: 'us-central1',
  vcpus: EIGHT_VCPUS,
  zone: 'us-central1-a',
};

/**
 A Google Cloud type meeting eight processors and sixteen gibibytes.
 */
const GCLOUD_STANDARD_TYPE = {
  accelerators: [],
  memoryGiB: 32,
  name: 'n4-standard-8',
  region: 'us-central1',
  vcpus: EIGHT_VCPUS,
  zone: 'us-central1-a',
};

/**
 Amazon types in one region: a cheaper one-gibibyte-per-processor type and one
 meeting the ratio, with both markets priced.
 */
const AWS_WORLD = {
  regions: {
    'us-east-1': {
      onDemand: {
        'c7i.8-lowmem': '0.1000000000',
        'm7i.2xlarge': '0.4000000000',
      },
      quotas: {
        'L-1216C47A': 32,
        'L-34B43A08': 32,
      },
      spot: [
        { type: 'c7i.8-lowmem', usd: '0.0100', zone: 'us-east-1a', },
        { type: 'm7i.2xlarge', usd: '0.1600', zone: 'us-east-1a', },
      ],
      types: [
        { memoryMiB: 8_192, name: 'c7i.8-lowmem', vcpus: EIGHT_VCPUS, },
        { memoryMiB: 32_768, name: 'm7i.2xlarge', vcpus: EIGHT_VCPUS, },
      ],
    },
  },
};

//endregion Fixtures

//region Helpers

/**
 Runs one wrapped guest shell command with the fake proc and cgroup roots and
 reads the metrics file it wrote.

 @param options - folders, command and fake guest roots

 @returns parsed guest metrics
 */
async function runMeasured({
  command,
  cgroup,
  home,
  proc,
}: {
  readonly command: string;
  readonly cgroup: string;
  readonly home: string;
  readonly proc: string;
},) {
  /**
   Stand-in `sync` under the disposable home.
   */
  const standIn = await installGuestSyncStandIn({ home, });
  /**
   Completed process of the wrapper.
   */
  const result = spawnSync(
    'sh',
    ['-c', runOneShotGuestScript(command,),],
    {
      encoding: 'utf8',
      env: {
        HOME: home,
        MVM_RUN_METRICS_CGROUP: cgroup,
        MVM_RUN_METRICS_PROC: proc,
        PATH: `${standIn.directory}:${process.env.PATH ?? ''}`,
      },
      timeout: 30_000,
    },
  );
  expect(result.status,).toBe(0,);
  /**
   Metrics text the wrapper wrote.
   */
  const text = await readFile(
    join(
      home,
      '.mvm-run-metrics',
    ),
    'utf8',
  );
  /**
   Parsed reading of that text.
   */
  const reading = parseGuestMetrics(text,);
  if ((typeof reading) === 'symbol')
    throw new Error('expected a version-one guest metrics reading',);
  return reading;
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: memoryGiBForProcessors.name,
      children: [
        it({
          name: 'gives each requested processor two gibibytes and keeps a caller memory number',
          fn: async () => {
            expect(memoryGiBForProcessors({ vcpus: EIGHT_VCPUS, },),).toBe(EIGHT_PROCESSORS_MEMORY_GIB,);
            expect(memoryGiBForProcessors({
              memoryGiB: 4,
              vcpus: EIGHT_VCPUS,
            },),).toBe(4,);
          },
        },),
        it({
          name: 'is used in one TypeScript source place only',
          fn: async () => {
            /**
             Source root of the package under test.
             */
            const sourceRoot = join(
              import.meta.dirname,
              '..',
            );
            /**
             Files under the source root, recursively.
             */
            const names = await readdir(
              sourceRoot,
              { recursive: true, },
            );
            /**
             Non-test source files under the source root.
             */
            const sourceNames = names.filter(function sourceFile(name,) {
              return name.endsWith('.ts',) && (!name.endsWith('.unit.test.ts',));
            },);
            /**
             Whether each source file names the ratio constant.
             */
            const namesIt = await Promise.all(sourceNames.map(async function namesTheConstant(name,) {
              /**
               Source text of one file.
               */
              const text = await readFile(
                join(
                  sourceRoot,
                  name,
                ),
                'utf8',
              );
              return text.includes('MEMORY_GIB_PER_VCPU',);
            },),);
            /**
             Non-test source files naming the ratio constant.
             */
            const naming = sourceNames.filter(function namesConstant(_name, index,) {
              return namesIt[index] === true;
            },);
            expect(naming,).toEqual(['backend/memory-for-a-rented-machine.ts',],);
          },
        },),
      ],
    },),
    describe({
      name: 'each rented place asks for the ratio memory when the caller names processors only',
      children: [
        it({
          name: 'Beam asks for sixteen gibibytes at eight processors and keeps the default machine',
          fn: async () => {
            expect(beamAllocation({ request: { vcpus: EIGHT_VCPUS, }, },),).toEqual({
              memoryGiB: EIGHT_PROCESSORS_MEMORY_GIB,
              vcpus: EIGHT_VCPUS,
            },);
            expect(beamAllocation({ request: {}, },),).toEqual({
              memoryGiB: 8,
              vcpus: 4,
            },);
            expect(beamAllocation({ request: { memoryGiB: 2, vcpus: EIGHT_VCPUS, }, },),).toEqual({
              memoryGiB: 2,
              vcpus: EIGHT_VCPUS,
            },);
          },
        },),
        it({
          name: 'Beam container asks for sixteen gibibytes at eight processors and keeps the default machine',
          fn: async () => {
            expect(beamContainerAllocation({ vcpus: EIGHT_VCPUS, },),).toEqual({
              memoryMiB: EIGHT_PROCESSORS_MEMORY_GIB * 1_024,
              vcpus: EIGHT_VCPUS,
            },);
            expect(beamContainerAllocation({},),).toEqual({
              memoryMiB: 8 * 1_024,
              vcpus: 4,
            },);
            expect(beamContainerAllocation({ memoryGiB: 2, vcpus: EIGHT_VCPUS, },),).toEqual({
              memoryMiB: 2 * 1_024,
              vcpus: EIGHT_VCPUS,
            },);
          },
        },),
        it({
          name: 'Google Cloud leaves the one-gibibyte type out and takes the standard type',
          fn: async () => {
            /**
             Plan for eight processors with no memory named.
             */
            const plan = await chooseGcloudCreatePlan({
              named: '',
              overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
              prices: fixtureGcloudPriceListRead(),
              project: GCLOUD_PROJECT,
              request: { vcpus: EIGHT_VCPUS, },
              types: [GCLOUD_HIGHCPU_TYPE, GCLOUD_STANDARD_TYPE,],
              zones: ['us-central1-a',],
            },);
            expect(plan.options.length,).toBeGreaterThan(0,);
            expect(plan.options.every(function standard(option,) {
              return option.attempt.machineType === GCLOUD_STANDARD_TYPE.name;
            },),).toBe(true,);
            expect(floorsInEffect({
              named: false,
              request: { vcpus: EIGHT_VCPUS, },
            },),).toEqual({
              fromDefault: false,
              request: {
                memoryGiB: EIGHT_PROCESSORS_MEMORY_GIB,
                vcpus: EIGHT_VCPUS,
              },
            },);
          },
        },),
        it({
          name: 'Cloud Run keeps the default and gives each processor the ratio memory',
          fn: async () => {
            expect(cloudRunJobAllocation({ vcpus: 4, },),).toEqual({
              memoryGiB: 8,
              vcpus: 4,
            },);
            expect(cloudRunJobAllocation({ memoryGiB: 1, vcpus: 1, },),).toEqual({
              memoryGiB: 1,
              vcpus: 1,
            },);
          },
        },),
        it({
          name: 'Amazon leaves the one-gibibyte-per-processor type out of its sizes listing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State folder of the stand-in Amazon command.
             */
            const state = await prepareAwsWorld({
              sandbox,
              world: AWS_WORLD,
            },);
            /**
             Answer of the listing for eight processors and no memory named.
             */
            const result = await runCli({
              args: [
                'sizes',
                '--vcpus',
                String(EIGHT_VCPUS,),
                '--location',
                'us-east-1',
              ],
              backendWords: ['--backend', 'aws',],
              env: awsEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toContain('m7i.2xlarge',);
            expect(result.stdout,).not.toContain('c7i.8-lowmem',);
          },
        },),
        it({
          name: 'auto offers Beam and Beam container at sixteen gibibytes for eight processors',
          fn: async () => {
            /**
             Offers the virtual provider plans for eight processors and no memory named.
             */
            const plan = planCloudOffers({
              args: {
                name: 'dev-01',
                vcpus: EIGHT_VCPUS,
              },
              beamPrices: fixtureBeamPriceListRead(),
              cloudRunPrices: fixtureCloudRunPriceListRead(),
              exclusions: new Map<ProviderName, string>(),
              gcloudOffers: [],
              gcloudPrices: fixtureGcloudPriceListRead(),
            },);
            /**
             Offers of the rented providers whose memory the ratio decides.
             */
            const rented = plan.offers.filter(function rentedOffer(offer,) {
              return (offer.provider === 'beam') || (offer.provider === 'beam-container')
                || (offer.provider === 'gcloud-run');
            },);
            expect(rented.length,).toBeGreaterThan(0,);
            expect(rented.every(function ratioMemory(offer,) {
              return (offer.vcpus === EIGHT_VCPUS)
                && (offer.memoryGiB === EIGHT_PROCESSORS_MEMORY_GIB);
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'the plain memory-kill line',
      children: [
        it({
          name: 'is printed when the control group count grew during the command',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'mvm-mem-kill-grown-',),);
            /**
             Fake proc root holding the guest's cgroup membership.
             */
            const proc = join(
              root.path,
              'proc',
            );
            /**
             Fake control group root holding the guest group.
             */
            const cgroup = join(
              root.path,
              'cgroup',
            );
            /**
             Guest control group folder.
             */
            const guestGroup = join(
              cgroup,
              'guest',
            );
            /**
             Home folder the wrapper writes its metrics into.
             */
            const home = join(
              root.path,
              'home',
            );
            await mkdir(
              join(
                proc,
                'self',
              ),
              { recursive: true, },
            );
            await mkdir(
              guestGroup,
              { recursive: true, },
            );
            await mkdir(
              home,
              { recursive: true, },
            );
            await writeFile(
              join(
                proc,
                'self',
                'cgroup',
              ),
              '0::/guest\n',
            );
            /**
             Control group events file the command raises.
             */
            const events = join(
              guestGroup,
              'memory.events',
            );
            await writeFile(
              events,
              'low 0\noom_kill 4\n',
            );
            /**
             Guest reading before the command, after climbing one kill.
             */
            const reading = await runMeasured({
              command: `printf 'low 0\\noom_kill 6\\n' > '${events}'`,
              cgroup,
              home,
              proc,
            },);
            expect(reading.memoryKillCountStart,).toBe(4,);
            expect(reading.memoryKillCountEnd,).toBe(6,);
            /**
             Usage the reading states.
             */
            const usage = runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading,
            },);
            expect(usage.memoryKills,).toBe(2,);
            /**
             Line a caller reads after the run.
             */
            const line = memoryKillLineIfAny({
              memoryGiB: 2,
              memoryKills: usage.memoryKills,
            },);
            expect(line,).toContain('ran out of memory',);
            expect(line,).toContain('2 GiB',);
            expect(line,).toContain('--memory',);
          },
        },),
        it({
          name: 'is absent when the count did not grow or the guest offered no count',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'mvm-mem-kill-same-',),);
            /**
             Fake proc root with a kernel count that does not move.
             */
            const proc = join(
              root.path,
              'proc',
            );
            /**
             Empty fake control group root.
             */
            const cgroup = join(
              root.path,
              'cgroup',
            );
            /**
             Home folder the wrapper writes its metrics into.
             */
            const home = join(
              root.path,
              'home',
            );
            await mkdir(
              proc,
              { recursive: true, },
            );
            await mkdir(
              cgroup,
              { recursive: true, },
            );
            await mkdir(
              home,
              { recursive: true, },
            );
            await writeFile(
              join(
                proc,
                'vmstat',
              ),
              'nr_free_pages 10\noom_kill 9\n',
            );
            /**
             Reading whose kernel count stayed the same.
             */
            const same = await runMeasured({
              command: 'true',
              cgroup,
              home,
              proc,
            },);
            expect(same.memoryKillCountStart,).toBe(9,);
            expect(same.memoryKillCountEnd,).toBe(9,);
            expect(memoryKillLineIfAny({
              memoryGiB: 2,
              memoryKills: runUsageFromGuestMetrics({
                machineCreateSeconds: 0,
                reading: same,
              },).memoryKills,
            },),).toBe(NO_MEMORY_KILL_LINE,);
            await using bare = await mkdtempDisposable(join(scratchRoot(), 'mvm-mem-kill-none-',),);
            /**
             Fake proc root with no vmstat file.
             */
            const bareProc = join(
              bare.path,
              'proc',
            );
            /**
             Fake control group root with no memory.events file.
             */
            const bareCgroup = join(
              bare.path,
              'cgroup',
            );
            /**
             Home folder the bare wrapper writes its metrics into.
             */
            const bareHome = join(
              bare.path,
              'home',
            );
            await mkdir(
              bareProc,
              { recursive: true, },
            );
            await mkdir(
              bareCgroup,
              { recursive: true, },
            );
            await mkdir(
              bareHome,
              { recursive: true, },
            );
            /**
             Reading from a guest that offers no count at all.
             */
            const none = await runMeasured({
              command: 'true',
              cgroup: bareCgroup,
              home: bareHome,
              proc: bareProc,
            },);
            expect(none.memoryKillCountStart,).toBeUndefined();
            expect(none.memoryKillCountEnd,).toBeUndefined();
            expect(memoryKillLineIfAny({
              memoryGiB: 2,
              memoryKills: runUsageFromGuestMetrics({
                machineCreateSeconds: 0,
                reading: none,
              },).memoryKills,
            },),).toBe(NO_MEMORY_KILL_LINE,);
          },
        },),
        it({
          name: 'reads the kernel vmstat count when the control group offers none',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'mvm-mem-kill-vmstat-',),);
            /**
             Fake proc root holding the kernel count.
             */
            const proc = join(
              root.path,
              'proc',
            );
            /**
             Empty fake control group root.
             */
            const cgroup = join(
              root.path,
              'cgroup',
            );
            /**
             Home folder the wrapper writes its metrics into.
             */
            const home = join(
              root.path,
              'home',
            );
            await mkdir(
              proc,
              { recursive: true, },
            );
            await mkdir(
              cgroup,
              { recursive: true, },
            );
            await mkdir(
              home,
              { recursive: true, },
            );
            /**
             Kernel vmstat file the command raises.
             */
            const vmstat = join(
              proc,
              'vmstat',
            );
            await writeFile(
              vmstat,
              'nr_free_pages 10\noom_kill 3\n',
            );
            /**
             Reading after the kernel count climbed by one.
             */
            const reading = await runMeasured({
              command: `printf 'nr_free_pages 10\\noom_kill 4\\n' > '${vmstat}'`,
              cgroup,
              home,
              proc,
            },);
            expect(reading.memoryKillCountStart,).toBe(3,);
            expect(reading.memoryKillCountEnd,).toBe(4,);
            expect(runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading,
            },).memoryKills,).toBe(1,);
          },
        },),
      ],
    },),
  ],
},);
