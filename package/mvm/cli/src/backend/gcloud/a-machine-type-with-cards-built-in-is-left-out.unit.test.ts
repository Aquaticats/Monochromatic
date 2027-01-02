/**
 Controls for machine types that carry graphics cards built into the machine
 itself: Google Cloud's record names them under `accelerators`, and mvm never
 chooses, lists by `sizes` or prices one unless a card is asked for.

 The `gcloud` program, machine types and prices here are stand-ins; the record
 fields are those of a real `gcloud compute machine-types list` of
 `2027-01-02` with `--format=json(name,zone,guestCpus,memoryMb,architecture,accelerators)`.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdtemp,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  chooseGcloudCreatePlan,
  GcloudZoneFailureError,
  gcloudMachineTypes,
  machineTypeOfRecord,
  type GcloudMachineType,
  type GcloudPriceEntries,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import { fixtureGcloudPriceListRead, } from '../price-lists/fixture.price-lists.ts';
import {
  gcloudEnv,
  prepareGcloudWorld,
} from './fixture.gcloud-world.ts';

/**
 Zone every stand-in type is offered in.
 */
const ZONE = 'us-central1-a';

/**
 A stand-in project record the plan reads.
 */
const PROJECT = {
  id: 'stand-in-project',
  projectArgs: [],
  shortForm: 'st...',
} as const;

/**
 The card type built into `a3-highgpu-4g`, as the real record names it.
 */
const H100 = 'nvidia-h100-80gb';

/**
 The card type an N1 machine attaches when one is asked for.
 */
const T4 = 'nvidia-tesla-t4';

/**
 Stand-in rates where `a3` is cheaper than `e2`, so only the exclusion keeps
 `a3-highgpu-4g` out of the choice. Invented boundary values, no claim about
 Google's list.
 */
const PRICES = fixtureGcloudPriceListRead({
  entries: [
    {
      family: 'a3',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'Preemptible',
      usdPerHour: 0.000_001,
    },
    {
      family: 'a3',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'Preemptible',
      usdPerHour: 0.000_000_1,
    },
    {
      family: 'a3',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'OnDemand',
      usdPerHour: 0.000_002,
    },
    {
      family: 'a3',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'OnDemand',
      usdPerHour: 0.000_000_2,
    },
    {
      family: 'e2',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'Preemptible',
      usdPerHour: 0.01,
    },
    {
      family: 'e2',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'Preemptible',
      usdPerHour: 0.001,
    },
    {
      family: 'e2',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'OnDemand',
      usdPerHour: 0.04,
    },
    {
      family: 'e2',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'OnDemand',
      usdPerHour: 0.004,
    },
    {
      family: 'n1',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'Preemptible',
      usdPerHour: 0.01,
    },
    {
      family: 'n1',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'Preemptible',
      usdPerHour: 0.001,
    },
    {
      family: 'n1',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'OnDemand',
      usdPerHour: 0.04,
    },
    {
      family: 'n1',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'OnDemand',
      usdPerHour: 0.004,
    },
    {
      family: T4,
      region: 'us-central1',
      resource: 'GPU',
      usage: 'Preemptible',
      usdPerHour: 0.2,
    },
    {
      family: T4,
      region: 'us-central1',
      resource: 'GPU',
      usage: 'OnDemand',
      usdPerHour: 0.35,
    },
  ] satisfies GcloudPriceEntries,
},);

/**
 The offered types: `a3-highgpu-4g` with four built-in cards is cheapest by
 the stand-in rates, beside a plain E2 and an N1 that attaches a card.
 */
const TYPES: readonly GcloudMachineType[] = [
  {
    accelerators: [H100,],
    memoryGiB: 936,
    name: 'a3-highgpu-4g',
    region: 'us-central1',
    vcpus: 104,
    zone: ZONE,
  },
  {
    accelerators: [],
    memoryGiB: 8,
    name: 'e2-standard-4',
    region: 'us-central1',
    vcpus: 4,
    zone: ZONE,
  },
  {
    accelerators: [],
    memoryGiB: 15,
    name: 'n1-standard-4',
    region: 'us-central1',
    vcpus: 4,
    zone: ZONE,
  },
];

/**
 Plans one create over the stand-in types.

 @param ask - what the case asks for

 @returns the plan

 @example
 ```ts
 const plan = await planFor({ needs: [] });
 ```
 */
async function planFor({
  needs = [],
  types = TYPES,
}: {
  readonly needs?: readonly 'graphics-card'[];
  readonly types?: readonly GcloudMachineType[];
},) {
  return await chooseGcloudCreatePlan({
    named: '',
    needs,
    overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
    prices: PRICES,
    project: PROJECT,
    request: {},
    types,
    zones: [ZONE,],
  },);
}

await describe({
  name: '',
  children: [
    it({
      name: 'reads the cards built into a machine type from Google Cloud\'s record',
      fn: async () => {
        /**
         A record shaped as `gcloud compute machine-types list` printed it.
         */
        const builtIn = machineTypeOfRecord({
          value: {
            accelerators: [{
              guestAcceleratorCount: 4,
              guestAcceleratorType: H100,
            },],
            architecture: 'X86_64',
            guestCpus: 104,
            memoryMb: 958_464,
            name: 'a3-highgpu-4g',
            zone: 'australia-southeast2-b',
          },
          what: 'machine-types list',
        },);
        /**
         A record of a type with no cards built in, whose field gcloud omits.
         */
        const plain = machineTypeOfRecord({
          value: {
            guestCpus: 4,
            memoryMb: 8_192,
            name: 'n4-highcpu-4',
            zone: ZONE,
          },
          what: 'machine-types list',
        },);
        expect(builtIn.accelerators,).toEqual([H100,],);
        expect(plain.accelerators,).toEqual([],);
      },
    },),
    it({
      name: 'never chooses or prices a type with cards built in when no card is asked for, and keeps the N1 with its T4 when one is',
      fn: async () => {
        /**
         The plan with no card asked for.
         */
        const plan = await planFor({},);
        expect(plan.options.length,).toBeGreaterThan(0,);
        expect(plan.options.map(function typeOf(option,) {
          return option.attempt.machineType;
        },),).not.toContain('a3-highgpu-4g',);
        expect(plan.options[0]?.attempt.machineType,).toBe('e2-standard-4',);
        expect(plan.options[0]?.priceUsdPerHour,).toBeCloseTo(
          (4 * 0.01) + (8 * 0.001),
        );
        /**
         The plan that asks for a card.
         */
        const cardPlan = await planFor({ needs: ['graphics-card',], },);
        expect(cardPlan.options[0]?.attempt.machineType,).toBe('n1-standard-4',);
        expect(cardPlan.options[0]?.attempt.graphicsCard?.type,).toBe(T4,);
        expect(cardPlan.options.map(function typeOf(option,) {
          return option.attempt.machineType;
        },),).not.toContain('a3-highgpu-4g',);
      },
    },),
    it({
      name: 'leaves a type with cards built in out of the sizes listing and refuses naming one outright',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeFile(
          join(
            sandbox.home,
            '.cache',
            'mvm',
            'price-lists',
            'gcloud-compute.json',
          ),
          `${JSON.stringify({
            entries: PRICES.entries,
            readOn: PRICES.readOn,
            savedAt: new Date().toISOString(),
            source: 'https://example.test/skus',
            version: 1,
          },)}\n`,
        );
        /**
         The stand-in world holding both types, `a3-highgpu-4g` cheapest.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              {
                accelerators: [{
                  guestAcceleratorCount: 4,
                  guestAcceleratorType: H100,
                },],
                guestCpus: 104,
                memoryMb: 958_464,
                name: 'a3-highgpu-4g',
                zone: ZONE,
              },
              {
                guestCpus: 4,
                memoryMb: 8_192,
                name: 'e2-standard-4',
                zone: ZONE,
              },
            ],
            project: PROJECT.id,
            zones: [{
              name: ZONE,
              region: 'us-central1',
            },],
          },
        },);
        /**
         What the sizes command printed.
         */
        const listed = await runCli({
          args: ['sizes',],
          backendWords: ['--backend', 'gcloud',],
          env: gcloudEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(listed.stdout,).toContain('e2-standard-4',);
        expect(listed.stdout,).not.toContain('a3-highgpu-4g',);
        /**
         What naming the type outright answered.
         */
        const named = await runCli({
          args: ['sizes', '--server-type', 'a3-highgpu-4g',],
          backendWords: ['--backend', 'gcloud',],
          env: gcloudEnv({ state, },),
          sandbox,
        },);
        expect(named.exitCode,).not.toBe(0,);
        expect(named.stdout,).not.toContain('a3-highgpu-4g',);
        expect(named.stderr,).toContain('graphics card',);
      },
    },),
    it({
      name: 'reads a kept machine-types file of the old shape as old and asks again',
      fn: async () => {
        /**
         Folder holding the old kept file.
         */
        const dir = await mkdtemp(join(
          scratchRoot(),
          'mvm-kept-types-old-',
        ),);
        try {
          /**
           File name of the old shape, naming the project by digest only.
           */
          const oldName = `${createHash('sha256').update(PROJECT.id).digest('hex',)}.shape-1.json`;
          await writeFile(
            join(dir, oldName,),
            JSON.stringify({
              zones: {
                [ZONE]: {
                  readAt: new Date().toISOString(),
                  types: [{
                    memoryGiB: 8,
                    name: 'e2-standard-4',
                    region: 'us-central1',
                    vcpus: 4,
                    zone: ZONE,
                  },],
                },
              },
            },),
          );
          /**
           Questions the kept read asked.
           */
          const asked: (readonly string[])[] = [];
          const types = await gcloudMachineTypes({
            project: PROJECT,
            wanted: [],
            zones: [ZONE,],
            dir,
            ask: async function ask({ zones, },) {
              asked.push(zones,);
              return {
                failures: [] as GcloudZoneFailureError[],
                types: [{
                  accelerators: [],
                  memoryGiB: 8,
                  name: 'e2-standard-4',
                  region: 'us-central1',
                  vcpus: 4,
                  zone: ZONE,
                },],
              };
            },
          },);
          expect(types,).toHaveLength(1,);
          expect(asked,).toEqual([[ZONE,],],);
          expect((await readdir(dir,)).some(function isNewShape(name,) {
            return name.endsWith('.shape-2.json',);
          },),).toBe(true,);
        }
        finally {
          await rm(
            dir,
            { force: true, recursive: true, },
          );
        }
      },
    },),
  ],
},);
