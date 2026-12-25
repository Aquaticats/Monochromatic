/**
 Controls for the numbers a container is made with: the default floors one
 constant holds, the two container routes that read it, and the words a create
 and a `sizes` listing print.

 Podman and Beam are stand-ins that record their arguments; no provider is asked
 anything, and the Beam price list is the package's fixture copy.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  beamContainerAllocation,
  beamContainerSizes,
  containerAllocation,
  DEFAULT_CONTAINER_ALLOCATION,
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
  podmanAllocation,
  podmanSizes,
} from '../../../dist/final/node/index.mjs';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
} from './beam/fixture.beam-world.ts';
import {
  writeFixturePriceLists,
} from './price-lists/fixture.price-lists.ts';
import {
  createSandbox,
  runCli,
} from '../fixture.cli-harness.ts';

//region Fixtures

/**
 The memory one gibibyte is, in mebibytes.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 The processors a create that writes no number gives a container.
 */
const DEFAULT_PROCESSORS = DEFAULT_FLOOR_VCPUS;

/**
 The memory a create that writes no number gives a container, in MiB.
 */
const DEFAULT_MEMORY_MIB = DEFAULT_FLOOR_MEMORY_GIB * MEBIBYTES_PER_GIBIBYTE;

/**
 The hourly price a Beam sandbox at the default floors costs at the fixture's
 performance rates (0.05 USD per vCPU-hour and 0.01 USD per GiB-hour).
 */
const BEAM_DEFAULT_HOUR_USD = '0.2800';

/**
 The number from a `--flag value` pair of recorded words.

 @param args - recorded arguments

 @param flag - flag word to find

 @returns the word after the flag, or the empty string
 */
function valueAfter(args: readonly string[], flag: string,): string {
  const at = args.indexOf(flag,);
  return (at < 0) ? '' : (args[at + 1] ?? '');
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'DEFAULT_CONTAINER_ALLOCATION',
      children: [
        it({
          name: 'is the default floors the README states for a create without numbers',
          fn: async () => {
            expect(DEFAULT_CONTAINER_ALLOCATION,).toEqual({
              memoryGiB: DEFAULT_FLOOR_MEMORY_GIB,
              vcpus: DEFAULT_FLOOR_VCPUS,
            },);
            expect(DEFAULT_CONTAINER_ALLOCATION.vcpus,).toBe(DEFAULT_PROCESSORS,);
            expect(DEFAULT_CONTAINER_ALLOCATION.memoryGiB * MEBIBYTES_PER_GIBIBYTE,).toBe(DEFAULT_MEMORY_MIB,);
          },
        },),
      ],
    },),
    describe({
      name: containerAllocation.name,
      children: [
        it({
          name: 'gives both default numbers when the caller wrote neither',
          fn: async () => {
            expect(containerAllocation({},),).toEqual({
              memoryGiB: DEFAULT_FLOOR_MEMORY_GIB,
              vcpus: DEFAULT_FLOOR_VCPUS,
            },);
          },
        },),
        it({
          name: 'keeps a number the caller wrote and the default for the other',
          fn: async () => {
            expect(containerAllocation({ vcpus: 2, },),).toEqual({
              memoryGiB: DEFAULT_FLOOR_MEMORY_GIB,
              vcpus: 2,
            },);
            expect(containerAllocation({ memoryGiB: 2, },),).toEqual({
              memoryGiB: 2,
              vcpus: DEFAULT_FLOOR_VCPUS,
            },);
          },
        },),
      ],
    },),
    describe({
      name: podmanAllocation.name,
      children: [
        it({
          name: 'asks Podman for the default floors when the caller wrote no number',
          fn: async () => {
            expect(podmanAllocation({},),).toEqual({
              memoryMiB: DEFAULT_MEMORY_MIB,
              processors: DEFAULT_PROCESSORS,
            },);
          },
        },),
        it({
          name: 'fills the missing number from the default floors',
          fn: async () => {
            expect(podmanAllocation({ vcpus: 2, },),).toEqual({
              memoryMiB: DEFAULT_MEMORY_MIB,
              processors: 2,
            },);
            expect(podmanAllocation({ memoryGiB: 2, },),).toEqual({
              memoryMiB: 2 * MEBIBYTES_PER_GIBIBYTE,
              processors: DEFAULT_PROCESSORS,
            },);
          },
        },),
      ],
    },),
    describe({
      name: podmanSizes.name,
      children: [
        it({
          name: 'prints the default floors a create without numbers gives',
          fn: async () => {
            const answer = podmanSizes({},);
            expect(answer.lines.join(' ',),).toContain(`${String(DEFAULT_PROCESSORS,)} vCPUs and ${String(DEFAULT_MEMORY_MIB,)} MiB`,);
          },
        },),
      ],
    },),
    describe({
      name: beamContainerAllocation.name,
      children: [
        it({
          name: 'asks Beam for the default floors when the caller wrote no number',
          fn: async () => {
            expect(beamContainerAllocation({},),).toEqual({
              memoryMiB: DEFAULT_MEMORY_MIB,
              vcpus: DEFAULT_PROCESSORS,
            },);
          },
        },),
        it({
          name: 'fills the missing number from the default floors',
          fn: async () => {
            expect(beamContainerAllocation({ vcpus: 2, },),).toEqual({
              memoryMiB: DEFAULT_MEMORY_MIB,
              vcpus: 2,
            },);
            expect(beamContainerAllocation({ memoryGiB: 2, },),).toEqual({
              memoryMiB: 2 * MEBIBYTES_PER_GIBIBYTE,
              vcpus: DEFAULT_PROCESSORS,
            },);
          },
        },),
      ],
    },),
    describe({
      name: beamContainerSizes.name,
      children: [
        it({
          name: 'prints the default floors and what they cost an hour at Beam',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            await writeFixturePriceLists({
              dir: join(
                sandbox.home,
                '.cache',
                'mvm',
                'price-lists',
              ),
            },);
            const answer = await beamContainerSizes({},);
            const text = answer.lines.join(' ',);
            expect(text,).toContain(`${String(DEFAULT_PROCESSORS,)} vCPUs and ${String(DEFAULT_MEMORY_MIB,)} MiB`,);
            expect(text,).toContain(`${BEAM_DEFAULT_HOUR_USD} USD per hour`,);
          },
        },),
      ],
    },),
    describe({
      name: 'the container routes',
      children: [
        it({
          name: 'a Podman create without numbers asks for the default floors',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             * What the create printed.
             */
            const result = await runCli({
              args: ['create', 'dev-01',],
              backendWords: ['--backend', 'podman',],
              sandbox,
            },);
            expect(result.exitCode,).toBe(0,);
            /**
             * What the Podman stand-in recorded.
             */
            const calls = (await readFile(
              join(
                sandbox.home,
                '.fake-podman',
                'calls.jsonl',
              ),
              'utf8',
            )).split('\n',)
              .filter(function notEmpty(line,) {
                return line !== '';
              },)
              .map(function parseCall(line,) {
                return JSON.parse(line,) as string[];
              },);
            /**
             * The create call.
             */
            const create = calls.find(function creates(args,) {
              return args[0] === 'create';
            },);
            expect(create,).toBeDefined();
            if (create === undefined)
              return;
            expect(valueAfter(create, '--cpus',),).toBe(String(DEFAULT_PROCESSORS,),);
            expect(valueAfter(create, '--memory',),).toBe(`${String(DEFAULT_MEMORY_MIB,)}m`,);
          },
        },),
        it({
          name: 'a Beam container create without numbers asks for the default floors',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            await writeFixturePriceLists({
              dir: join(
                sandbox.home,
                '.cache',
                'mvm',
                'price-lists',
              ),
            },);
            /**
             * State directory of the Beam stand-in.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             * What the create printed.
             */
            const result = await runCli({
              args: ['create', 'dev-01',],
              backendWords: ['--backend', 'beam-container',],
              env: {
                MVM_BEAM_COMMAND: beamEnv({ state, },).MVM_BEAM_COMMAND,
                MVM_FAKE_BEAM_DIR: state,
              },
              sandbox,
            },);
            expect(result.exitCode,).toBe(0,);
            /**
             * The `beam container create` call the stand-in recorded.
             */
            const create = (await beamCalls({ state, },)).find(function creates(args,) {
              return (args[0] === 'container') && (args[1] === 'create');
            },);
            expect(create,).toBeDefined();
            if (create === undefined)
              return;
            expect(valueAfter(create, '--cpu',),).toBe(String(DEFAULT_PROCESSORS,),);
            expect(valueAfter(create, '--memory',),).toBe(String(DEFAULT_MEMORY_MIB,),);
          },
        },),
      ],
    },),
  ],
},);
