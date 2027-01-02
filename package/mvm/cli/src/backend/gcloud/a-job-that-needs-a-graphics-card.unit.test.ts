/**
 Controls for a job that needs a graphics card at Google Cloud: which machine
 and card mvm chooses, the refusal when the account's one card is held by
 another mvm machine, a provider whose backend has not built cards, and the
 price line.

 The `gcloud` program, machine types and prices here are stand-ins; no provider
 is reached. The account's one-card limit is the project's decision of
 2026-12-25.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  chooseGcloudCreatePlan,
  describeGcloudCreate,
  GCLOUD_DATA_DIR_ENV,
  gcloudCreateArgs,
  gcloudGraphicsCardHourUsd,
  gcloudPriceEntriesFromSkus,
  providersWithoutTheNeed,
  refuseANeedTheProviderLacks,
  runCommitInstanceArgs,
  type GcloudCreatePlan,
  type GcloudMachineType,
  type GcloudPriceListRead,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it as itWithLimits, } from '../../fixture.test-limits.ts';
import {
  REAL_GRAPHICS_CARD_SKU_ROWS,
  REAL_L4_ON_DEMAND_USD,
  REAL_L4_SPOT_USD,
  REAL_T4_ON_DEMAND_USD,
  REAL_T4_SPOT_USD,
} from '../price-lists/fixture.a-graphics-card-price-list.ts';
import { FIXTURE_PRICE_READ_ON, } from '../price-lists/fixture.price-lists.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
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
 The card type the N1 series attaches.
 */
const T4 = 'nvidia-tesla-t4';

/**
 The card type the G2 series attaches.
 */
const L4 = 'nvidia-l4';

/**
 A stand-in rate for one n1 vCPU-hour on spot: an invented boundary value for
 the choice test, no claim about Google's list.
 */
const N1_CPU_SPOT = 0.01;

/**
 A stand-in rate for one GiB of n1 memory per hour on spot: an invented boundary
 value for the choice test.
 */
const N1_RAM_SPOT = 0.001;

/**
 A stand-in rate for one n1 vCPU-hour on demand: an invented boundary value for
 the choice test.
 */
const N1_CPU_STANDARD = 0.04;

/**
 A stand-in rate for one GiB of n1 memory per hour on demand: an invented
 boundary value for the choice test.
 */
const N1_RAM_STANDARD = 0.004;

/**
 A stand-in rate for one g2 vCPU-hour on spot: an invented boundary value for
 the choice test, chosen so G2 costs more than N1 there.
 */
const G2_CPU_SPOT = 0.02;

/**
 A stand-in rate for one GiB of g2 memory per hour on spot: an invented boundary
 value for the choice test.
 */
const G2_RAM_SPOT = 0.002;

/**
 A stand-in rate for one g2 vCPU-hour on demand: an invented boundary value for
 the choice test.
 */
const G2_CPU_STANDARD = 0.05;

/**
 A stand-in rate for one GiB of g2 memory per hour on demand: an invented
 boundary value for the choice test.
 */
const G2_RAM_STANDARD = 0.005;

/**
 The T4 spot price in us-central1 from the report of
 `~/temp/agent/resume-codex-session-01a295da-2026-12-22/keep/two-android-emulators-on-one-google-graphics-card-report-2026-12-25.md`,
 section 1.
 */
const T4_SPOT_USD = 0.1986;

/**
 The T4 on-demand price in us-central1 from section 1 of the same report.
 */
const T4_STANDARD_USD = 0.42;

/**
 A stand-in L4 spot price: an invented value chosen above the T4's so the
 cheapest card is the T4.
 */
const L4_SPOT_USD = 0.3;

/**
 A stand-in L4 on-demand price: an invented value above the T4's.
 */
const L4_STANDARD_USD = 0.6;

/**
 Stand-in rates for both families and both cards in the one zone.
 */
const PRICES: GcloudPriceListRead = {
  entries: [
    {
      family: 'n1',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'Preemptible',
      usdPerHour: N1_CPU_SPOT,
    },
    {
      family: 'n1',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'Preemptible',
      usdPerHour: N1_RAM_SPOT,
    },
    {
      family: 'n1',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'OnDemand',
      usdPerHour: N1_CPU_STANDARD,
    },
    {
      family: 'n1',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'OnDemand',
      usdPerHour: N1_RAM_STANDARD,
    },
    {
      family: 'g2',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'Preemptible',
      usdPerHour: G2_CPU_SPOT,
    },
    {
      family: 'g2',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'Preemptible',
      usdPerHour: G2_RAM_SPOT,
    },
    {
      family: 'g2',
      region: 'us-central1',
      resource: 'CPU',
      usage: 'OnDemand',
      usdPerHour: G2_CPU_STANDARD,
    },
    {
      family: 'g2',
      region: 'us-central1',
      resource: 'RAM',
      usage: 'OnDemand',
      usdPerHour: G2_RAM_STANDARD,
    },
    {
      family: T4,
      region: 'us-central1',
      resource: 'GPU',
      usage: 'Preemptible',
      usdPerHour: T4_SPOT_USD,
    },
    {
      family: T4,
      region: 'us-central1',
      resource: 'GPU',
      usage: 'OnDemand',
      usdPerHour: T4_STANDARD_USD,
    },
    {
      family: L4,
      region: 'us-central1',
      resource: 'GPU',
      usage: 'Preemptible',
      usdPerHour: L4_SPOT_USD,
    },
    {
      family: L4,
      region: 'us-central1',
      resource: 'GPU',
      usage: 'OnDemand',
      usdPerHour: L4_STANDARD_USD,
    },
  ],
  readOn: FIXTURE_PRICE_READ_ON,
  source: 'dated-copy',
  status: 'current',
};

/**
 Offered stand-in types: one with no card, and one each from the two series
 that attach one.
 */
const TYPES: readonly GcloudMachineType[] = [
  {
    accelerators: [],
    memoryGiB: 16,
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
  {
    accelerators: [],
    memoryGiB: 30,
    name: 'n1-standard-8',
    region: 'us-central1',
    vcpus: 8,
    zone: ZONE,
  },
  {
    accelerators: [],
    memoryGiB: 16,
    name: 'g2-standard-4',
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
 const plan = await planFor({ needs: ['graphics-card'] });
 ```
 */
async function planFor({
  memoryGiB,
  named = '',
  needs,
  vcpus,
}: {
  readonly memoryGiB?: number;
  readonly named?: string;
  readonly needs?: readonly 'graphics-card'[];
  readonly vcpus?: number;
},): Promise<GcloudCreatePlan> {
  return await chooseGcloudCreatePlan({
    named,
    ...((needs === undefined) ? {} : { needs, }),
    overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
    prices: PRICES,
    project: PROJECT,
    request: {
      ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
      ...((vcpus === undefined) ? {} : { vcpus, }),
    },
    types: TYPES,
    zones: [ZONE,],
  },);
}

/**
 What a refused plan said.

 @param plan - starts the planning

 @returns the message of what it threw

 @example
 ```ts
 const said = await refusalOf(async () => await planFor({ named: 'e2-standard-4', needs: ['graphics-card'] }));
 ```
 */
async function refusalOf(plan: () => Promise<GcloudCreatePlan>,): Promise<string> {
  try {
    await plan();
  }
  catch (error: unknown) {
    return String(error,);
  }
  return '';
}

/**
 Writes one dated Google Cloud price list with the stand-in rates into a
 sandbox.

 @param sandbox - sandbox whose cache folder the built command reads

 @example
 ```ts
 await writePriceList({ sandbox });
 ```
 */
async function writePriceList({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<void> {
  /**
   Folder the backend keeps dated price lists in.
   */
  const dir = join(
    sandbox.home,
    '.cache',
    'mvm',
    'price-lists',
  );
  await mkdir(
    dir,
    { recursive: true, },
  );
  await writeFile(
    join(
      dir,
      'gcloud-compute.json',
    ),
    `${JSON.stringify({
      entries: PRICES.entries,
      readOn: FIXTURE_PRICE_READ_ON,
      savedAt: new Date().toISOString(),
      source: 'https://cloudbilling.googleapis.com/v1/services/6F81-5844-456A/skus',
      version: 1,
    },)}\n`,
    'utf8',
  );
}

await describe({
  name: 'a job that needs a graphics card at Google Cloud',
  children: [
    it({
      name: 'takes the cheapest spot offer that meets processors, memory and card, and asks for the card',
      fn: async () => {
        const plan = await planFor({
          memoryGiB: 8,
          needs: ['graphics-card',],
          vcpus: 4,
        },);
        const [first,] = plan.options;
        if (first === undefined)
          throw new Error('the plan holds no option',);
        expect(first.model,).toBe('SPOT',);
        expect(first.attempt.machineType,).toBe('n1-standard-4',);
        expect(first.attempt.graphicsCard?.type,).toBe(T4,);
        expect(first.attempt.graphicsCard?.count,).toBe(1,);
        /**
         Machine and card price of the chosen offer from the stand-in rates.
         */
        const expected = (N1_CPU_SPOT * 4) + (N1_RAM_SPOT * 15) + T4_SPOT_USD;
        expect(first.priceUsdPerHour,).toBeCloseTo(expected, 6,);
        /**
         `gcloud` words the option creates with.
         */
        const words = gcloudCreateArgs({
          attempt: first.attempt,
          fullName: 'mvm-gv-choice',
          labels: 'mvm=true',
          model: first.model,
          projectArgs: [],
          publicKey: 'ssh-ed25519 AAAA mvm',
          route: 'iap-nat',
        },);
        expect(words,).toContain(`--accelerator=type=${T4},count=1`,);
        expect(words,).toContain('--machine-type=n1-standard-4',);
      },
    },),
    it({
      name: 'leaves out a type that cannot attach a card, and refuses a named one before anything is rented',
      fn: async () => {
        const plan = await planFor({
          memoryGiB: 8,
          needs: ['graphics-card',],
          vcpus: 4,
        },);
        expect(plan.options.every(function hasCard(option,) {
          return option.attempt.machineType !== 'e2-standard-4';
        },),).toBe(true,);
        const said = await refusalOf(async function planNamed() {
          return await planFor({
            named: 'e2-standard-4',
            needs: ['graphics-card',],
          },);
        },);
        expect(said,).toContain('nothing was rented',);
        expect(said,).toContain('cannot attach one',);
      },
    },),
    it({
      name: 'prints the card and what an hour of machine and card costs on the price line',
      fn: async () => {
        const plan = await planFor({
          memoryGiB: 8,
          needs: ['graphics-card',],
          vcpus: 4,
        },);
        const [first,] = plan.options;
        if (first === undefined)
          throw new Error('the plan holds no option',);
        /**
         Size and price line the create prints.
         */
        const line = describeGcloudCreate({
          attempt: first.attempt,
          floors: plan.floors,
          fullName: 'mvm-gv-price',
          model: first.model,
        },);
        expect(line,).toContain(T4,);
        expect(line,).toContain(`${String(T4_SPOT_USD,)} USD per hour`,);
        /**
         Machine and card price of the chosen offer from the stand-in rates.
         */
        const total = (N1_CPU_SPOT * 4) + (N1_RAM_SPOT * 15) + T4_SPOT_USD;
        expect(line,).toContain(`${String(total,)} USD per hour for the machine and card together`,);
      },
    },),
    it({
      name: 'leaves out a provider that has not built graphics-card machines and names the ones that can',
      fn: async () => {
        expect(providersWithoutTheNeed({
          needs: ['graphics-card',],
          providers: ['beam', 'aws', 'gcloud',],
        },).get('beam',),).toContain('not built',);
        expect(providersWithoutTheNeed({
          needs: ['graphics-card',],
          providers: ['beam', 'aws', 'gcloud',],
        },).get('aws',),).toContain('not built',);
        expect(() => {
          refuseANeedTheProviderLacks({
            needs: ['graphics-card',],
            provider: 'beam',
          },);
        },).toThrow('--backend gcloud',);
        expect(() => {
          refuseANeedTheProviderLacks({
            needs: ['kvm',],
            provider: 'beam',
          },);
        },).toThrow('--backend aws',);
      },
    },),
    it({
      name: 'reads the real T4 and L4 catalog rows, spot and on demand, into GPU rates',
      fn: async () => {
        /**
         Rates parsed from the real catalog rows kept as this suit's fixture.
         */
        const entries = gcloudPriceEntriesFromSkus(REAL_GRAPHICS_CARD_SKU_ROWS,);
        expect(entries,).toContainEqual({
          family: T4,
          region: 'us-central1',
          resource: 'GPU',
          usage: 'Preemptible',
          usdPerHour: REAL_T4_SPOT_USD,
        },);
        expect(entries,).toContainEqual({
          family: T4,
          region: 'us-central1',
          resource: 'GPU',
          usage: 'OnDemand',
          usdPerHour: REAL_T4_ON_DEMAND_USD,
        },);
        expect(entries,).toContainEqual({
          family: L4,
          region: 'us-central1',
          resource: 'GPU',
          usage: 'Preemptible',
          usdPerHour: REAL_L4_SPOT_USD,
        },);
        expect(entries,).toContainEqual({
          family: L4,
          region: 'us-central1',
          resource: 'GPU',
          usage: 'OnDemand',
          usdPerHour: REAL_L4_ON_DEMAND_USD,
        },);
        /**
         Price list carrying only those real rates.
         */
        const prices: GcloudPriceListRead = {
          entries,
          readOn: FIXTURE_PRICE_READ_ON,
          source: 'dated-copy',
          status: 'current',
        };
        expect(gcloudGraphicsCardHourUsd({
          accelerator: T4,
          prices,
          region: 'us-central1',
          usage: 'Preemptible',
        },),).toBe(REAL_T4_SPOT_USD,);
      },
    },),
    it({
      name: 'asks a standard machine with a card for maintenance policy TERMINATE and leaves spot alone',
      fn: async () => {
        const plan = await planFor({
          memoryGiB: 8,
          needs: ['graphics-card',],
          vcpus: 4,
        },);
        const [first,] = plan.options;
        if (first === undefined)
          throw new Error('the plan holds no option',);
        /**
         Shared create arguments of this attempt.
         */
        const base = {
          attempt: first.attempt,
          fullName: 'mvm-gv-maintenance',
          labels: 'mvm=true',
          projectArgs: [],
          publicKey: 'ssh-ed25519 AAAA mvm',
          route: 'iap-nat' as const,
        };
        expect(gcloudCreateArgs({
          ...base,
          model: 'STANDARD',
        },),).toContain('--maintenance-policy=TERMINATE',);
        expect(gcloudCreateArgs({
          ...base,
          model: 'SPOT',
        },),).not.toContain('--maintenance-policy=TERMINATE',);
        expect(runCommitInstanceArgs({
          ...base,
          deleteAfter: '24h',
          diskName: 'mvm-wt-0123456789ab',
          model: 'STANDARD',
        },),).toContain('--maintenance-policy=TERMINATE',);
        /**
         The same attempt without a card.
         */
        const { graphicsCard: _omittedCard, ...noCard } = first.attempt;
        expect(gcloudCreateArgs({
          ...base,
          attempt: noCard,
          model: 'STANDARD',
        },),).not.toContain('--maintenance-policy=TERMINATE',);
      },
    },),
    itWithLimits({
      name: 'refuses a create when the account\'s one card is held by another mvm machine, names it and leaves nothing behind',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writePriceList({ sandbox, },);
        /**
         Directory holding a stand-in host keypair, so no `ssh-keygen` runs.
         */
        const keys = join(
          sandbox.state,
          'gcloud-host',
        );
        await mkdir(
          keys,
          { recursive: true, },
        );
        await writeFile(
          join(
            keys,
            'id_ed25519',
          ),
          'stand-in private key; no ssh reads it\n',
        );
        await writeFile(
          join(
            keys,
            'id_ed25519.pub',
          ),
          'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in\n',
        );
        /**
         World holding one running mvm machine with the account's one card.
         */
        const holderName = 'mvm-gp-android';
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            acceleratorTypes: [T4,],
            graphicsCardQuotas: [{
              acceleratorType: T4,
              limit: 1,
              region: 'us-central1',
            },],
            instances: [{
              accelerators: [{
                acceleratorCount: 1,
                acceleratorType: T4,
              },],
              machineType: 'n1-standard-8',
              name: holderName,
              status: 'RUNNING',
              zone: ZONE,
            },],
            machineTypes: [{
              guestCpus: 4,
              memoryMb: 15_360,
              name: 'n1-standard-4',
              zone: ZONE,
            },],
            project: 'stand-in-project',
            zones: [{
              name: ZONE,
              region: 'us-central1',
            },],
          },
        },);
        const ran = await runCli({
          args: [
            '--backend',
            'gcloud',
            'create',
            'gv-refusal',
            '--needs-vm',
            'graphics-card',
            '--delete-after',
            '20m',
            '--quota-wait-seconds',
            '0',
          ],
          backendWords: [],
          cwd: sandbox.home,
          env: {
            ...gcloudEnv({ state, },),
            [GCLOUD_DATA_DIR_ENV]: keys,
            HOME: sandbox.home,
          },
          sandbox,
        },);
        expect(ran.exitCode,).not.toBe(0,);
        expect(ran.stderr,).toContain('in use by mvm-gp-android',);
        /**
         What the stand-in's world holds now.
         */
        const after = await readGcloudWorld({ state, },);
        expect((after.instances ?? []).map(function nameOf(instance,) {
          return instance.name;
        },),).toEqual([holderName,],);
        expect(after.disks ?? [],).toEqual([],);
        /**
         Instance create calls the stand-in recorded.
         */
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return call.join(' ',)
            .startsWith('compute instances create',);
        },);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain(`--accelerator=type=${T4},count=1`,);
        expect(ran.stdout,).not.toContain('stand-in-project',);
        expect(ran.stderr,).not.toContain('stand-in-project',);
      },
    },),
  ],
},);
