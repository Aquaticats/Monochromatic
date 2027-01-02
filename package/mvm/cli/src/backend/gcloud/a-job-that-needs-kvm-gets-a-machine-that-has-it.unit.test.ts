/**
 Controls for a job that needs KVM at Google Cloud: only machine types whose
 guest has `/dev/kvm` are offered, the machine is asked for nested
 virtualization, and its login account may open the device.

 Machine types, prices and the `gcloud` command are stand-ins; no provider is
 reached. Which series have the device was measured, and is recorded in
 `package/mvm/cli/doc/which-google-machines-can-run-virtual-machines-inside.md`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  chooseGcloudCreatePlan,
  gcloudCreateArgs,
  runCommitInstanceArgs,
  type GcloudCreatePlan,
  type GcloudMachineType,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import { it as itWithLimits, } from '../../fixture.test-limits.ts';
import { fixtureGcloudPriceListRead, } from '../price-lists/fixture.price-lists.ts';
import {
  endedRunOffers,
  prepareEndedRun,
} from './fixture.gcloud-ended-run.ts';
import { gcloudCalls, } from './fixture.gcloud-world.ts';

/**
 Flag that asks Google Cloud for a guest that can run virtual machines.
 */
const NESTED_FLAG = '--enable-nested-virtualization';

/**
 Zone every stand-in type is offered in.
 */
const ZONE = 'northamerica-northeast1-a';

/**
 A stand-in project record the plan reads.
 */
const PROJECT = {
  id: 'stand-in-project',
  projectArgs: [],
  shortForm: 'st...',
} as const;

/**
 Offered types: one whose guest has no `/dev/kvm`, and one whose guest has it.
 */
const TYPES: readonly GcloudMachineType[] = [
  {
    accelerators: [],
    memoryGiB: 16,
    name: 'e2-standard-4',
    region: 'northamerica-northeast1',
    vcpus: 4,
    zone: ZONE,
  },
  {
    accelerators: [],
    memoryGiB: 16,
    name: 'n2-standard-4',
    region: 'northamerica-northeast1',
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
 const plan = await planFor({ needs: ['kvm'] });
 ```
 */
async function planFor({
  memoryGiB,
  named = '',
  needs,
}: {
  readonly memoryGiB?: number;
  readonly named?: string;
  readonly needs?: readonly 'kvm'[];
},): Promise<GcloudCreatePlan> {
  return await chooseGcloudCreatePlan({
    named,
    ...((needs === undefined) ? {} : { needs, }),
    overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
    prices: fixtureGcloudPriceListRead(),
    project: PROJECT,
    request: (memoryGiB === undefined) ? {} : { memoryGiB, },
    types: TYPES,
    zones: [ZONE,],
  },);
}

/**
 Series of the machine types a plan tries.

 @param plan - plan to read

 @returns each series once

 @example
 ```ts
 seriesOf(plan); // ['n2']
 ```
 */
function seriesOf(plan: GcloudCreatePlan,): readonly string[] {
  return [
    ...new Set(plan.options
      .map(function seriesName({ attempt, },) {
        return attempt.machineType
          .split('-',)[0] ?? '';
      },),),
  ];
}

/**
 The `gcloud` words that create a plan's first machine.

 @param plan - plan to read

 @returns the words

 @example
 ```ts
 createWordsOf(plan).includes('--enable-nested-virtualization');
 ```
 */
function createWordsOf(plan: GcloudCreatePlan,): readonly string[] {
  /**
   Option tried first.
   */
  const [first,] = plan.options;
  if (first === undefined)
    throw new Error('the plan holds no option',);
  return gcloudCreateArgs({
    attempt: first.attempt,
    fullName: 'mvm-dev-01',
    labels: 'mvm=true',
    model: first.model,
    projectArgs: [],
    publicKey: 'ssh-ed25519 AAAA mvm',
    route: 'iap-nat',
  },);
}

/**
 What a refused plan said.

 @param plan - starts the planning

 @returns the message of what it threw

 @example
 ```ts
 const said = await refusalOf(() => planFor({ named: 'e2-standard-4', needs: ['kvm'] }));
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

await describe({
  name: 'a job that needs KVM at Google Cloud',
  children: [
    it({
      name: 'offers the type without /dev/kvm to a job that does not need it, and asks for nothing special',
      fn: async () => {
        const plan = await planFor({},);
        expect(seriesOf(plan,),).toContain('e2',);
        expect(createWordsOf(plan,),).not.toContain(NESTED_FLAG,);
        expect(createWordsOf(plan,).join('\n',),).not.toContain('kvm',);
      },
    },),
    it({
      name: 'offers only types with /dev/kvm to a job that needs it, and asks for nested virtualization',
      fn: async () => {
        const plan = await planFor({ needs: ['kvm',], },);
        expect(seriesOf(plan,),).toEqual(['n2',],);
        expect(createWordsOf(plan,),).toContain(NESTED_FLAG,);
      },
    },),
    it({
      name: 'opens /dev/kvm to the login account from the first start on',
      fn: async () => {
        const words = createWordsOf(await planFor({ needs: ['kvm',], },),).join('\n',);
        expect(words,).toContain('bootcmd:',);
        expect(words,).toContain('KERNEL=="kvm", MODE="0666"',);
        expect(words,).toContain('hostname: mvm-dev-01',);
      },
    },),
    it({
      name: 'asks for nested virtualization on the machine of a run-commit too',
      fn: async () => {
        const plan = await planFor({ needs: ['kvm',], },);
        const [first,] = plan.options;
        if (first === undefined)
          throw new Error('the plan holds no option',);
        expect(runCommitInstanceArgs({
          attempt: first.attempt,
          deleteAfter: '24h',
          diskName: 'mvm-wt-0123456789ab',
          labels: 'mvm=true',
          model: first.model,
          projectArgs: [],
          publicKey: 'ssh-ed25519 AAAA mvm',
          route: 'iap-nat',
        },),).toContain(NESTED_FLAG,);
      },
    },),
    ...[
      ['create', '--needs-vm', 'kvm', 'dev-01',],
      ['run', '--needs-vm', 'kvm', '--', 'true',],
      ['run-commit', '--needs-vm', 'kvm', '--', 'true',],
    ].map(function throughTheCommand(args,) {
      return itWithLimits({
        name: `carries the need from mvm ${args[0] ?? ''} to the machine Google Cloud is asked for`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          const offers = endedRunOffers();
          const prepared = await prepareEndedRun({
            sandbox,
            world: {
              ...offers,
              machineTypes: (offers.machineTypes ?? []).flatMap(function besideOneWithout(type,) {
                return [
                  {
                    ...type,
                    name: 'e2-standard-4',
                  },
                  type,
                ];
              },),
            },
          },);
          const ran = await runCli({
            args,
            backendWords: ['--backend', 'gcloud',],
            cwd: prepared.work,
            env: prepared.env,
            sandbox,
          },);
          expect(ran.exitCode,).toBe(0,);
          const creates = (await gcloudCalls({ state: prepared.state, },)).filter(function isInstanceCreate(call,) {
            return call.join(' ',)
              .startsWith('compute instances create',);
          },);
          expect(creates,).toHaveLength(1,);
          expect(creates[0],).toContain('--machine-type=n4-highcpu-4',);
          expect(creates[0],).toContain(NESTED_FLAG,);
        },
      },);
    },),
    it({
      name: 'refuses a named type without /dev/kvm before anything is rented',
      fn: async () => {
        const said = await refusalOf(async function planNamed() {
          return await planFor({
            named: 'e2-standard-4',
            needs: ['kvm',],
          },);
        },);
        expect(said,).toContain('nothing was rented',);
        expect(said,).toContain('e2-standard-4 has no /dev/kvm',);
      },
    },),
    it({
      name: 'refuses a size no type with /dev/kvm has, in place of a custom machine without it',
      fn: async () => {
        const said = await refusalOf(async function planLarge() {
          return await planFor({
            memoryGiB: 512,
            needs: ['kvm',],
          },);
        },);
        expect(said,).toContain('no Google Cloud machine type with /dev/kvm has',);
      },
    },),
  ],
},);
