/**
 A refusal by Amazon drops the kept answer it contradicts, shown against
 `fixture.aws-cli-stand-in.ts` through the fleet call: no account is asked
 anything.

 @module
 */

import { join, } from 'node:path';

import { MS_PER_HOUR, } from '@monochromatic-dev/const-core/ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AWS_OWN_PROFILE,
  createFleetOfOne,
  KEPT_QUOTAS_MAX_AGE_MS,
  KEPT_SPOT_PRICES_MAX_AGE_MS,
  keptOffersPath,
  readKeptOffers,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  it,
} from '../../fixture.test-limits.ts';
import {
  awsEnv,
  prepareAwsWorld,
  type AwsWorld,
} from './fixture.aws-world.ts';

//region World

/**
 One region with a priced type and a spot price.
 */
const REGION = {
  onDemand: { 'm7i.xlarge': '0.2016000000', },
  quotas: { 'L-1216C47A': 32, 'L-34B43A08': 32, },
  spot: [{ type: 'm7i.xlarge', usd: '0.0800', zone: 'us-east-1a', },],
  types: [{ memoryMiB: 16_384, name: 'm7i.xlarge', vcpus: 4, },],
} as const;

//endregion World

/**
 Sets variables of this process for the duration of a using block and restores
 them after.

 @param values - variables to set, the profile variable left unset

 @returns a cleanup that puts back every variable the case reads

 @example
 ```ts
 await using restored = await withProcessEnvironment({ MVM_AWS_DATA_DIR: dir });
 ```
 */
async function withProcessEnvironment(values: Readonly<Record<string, string>>,): Promise<{
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Values as they stood before.
   */
  const saved = Object.fromEntries(Object.keys(values,)
    .map(function savedValue(name,) {
      return [
        name,
        process.env[name],
      ] as const;
    },),);
  for (const [name, value,] of Object.entries(values,))
    process.env[name] = value;
  delete process.env.MVM_AWS_PROFILE;
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      if (saved.MVM_AWS_COMMAND === undefined)
        delete process.env.MVM_AWS_COMMAND;
      else
        process.env.MVM_AWS_COMMAND = saved.MVM_AWS_COMMAND;
      if (saved.MVM_AWS_DATA_DIR === undefined)
        delete process.env.MVM_AWS_DATA_DIR;
      else
        process.env.MVM_AWS_DATA_DIR = saved.MVM_AWS_DATA_DIR;
      if (saved.MVM_FAKE_AWS_DIR === undefined)
        delete process.env.MVM_FAKE_AWS_DIR;
      else
        process.env.MVM_FAKE_AWS_DIR = saved.MVM_FAKE_AWS_DIR;
      delete process.env.MVM_AWS_PROFILE;
    },
  };
}

/**
 A refusal of Amazon's and the section of the kept file it must drop.

 @param code - Amazon's refusal code

 @returns the case's words
 */
function cases(): readonly {
  readonly code: string;
  readonly keptAfter: (offers: Awaited<ReturnType<typeof readKeptOffers>>,) => unknown;
}[] {
  return [
    {
      code: 'InvalidInstanceType',
      keptAfter: function typesGone(offers,) {
        return offers.instanceTypes;
      },
    },
    {
      code: 'VcpuLimitExceeded',
      keptAfter: function quotaGone(offers,) {
        return offers.quotas?.['us-east-1'];
      },
    },
    {
      code: 'SpotMaxPriceTooLow',
      keptAfter: function spotGone(offers,) {
        return offers.spotPrices?.['us-east-1'];
      },
    },
  ];
}

await describe({
  name: 'AWS kept offers and refusals',
  concurrency: 1,
  children: [
    it({
      name: 'keeps spot prices and quotas for minutes, never for hours',
      fn: async () => {
        expect(KEPT_SPOT_PRICES_MAX_AGE_MS,).toBeLessThan(MS_PER_HOUR,);
        expect(KEPT_QUOTAS_MAX_AGE_MS,).toBeLessThan(MS_PER_HOUR,);
      },
    },),
    ...cases()
      .map(function refusalCase({
        code,
        keptAfter,
      },) {
        return it({
          name: `drops the kept answer a ${code} refusal contradicts`,
          fn: async () => {
            /**
             Disposable home and stand-ins.
             */
            await using sandbox = await createSandbox({},);
            /**
             The AWS data folder of this case.
             */
            const data = join(
              sandbox.home,
              '.local',
              'share',
              'mvm',
              'aws',
            );
            /**
             The case's world, refusing the fleet with this code.
             */
            const world: AwsWorld = {
              machines: { fleet: { 'us-east-1 spot': code, }, },
              regions: { 'us-east-1': REGION, },
            };
            /**
             State of the stand-ins.
             */
            const state = await prepareAwsWorld({
              sandbox,
              world,
            },);
            /**
             Environment every call of this case gets.
             */
            const env: Readonly<Record<string, string>> = {
              ...awsEnv({ state, },),
              MVM_AWS_DATA_DIR: data,
            };
            /**
             First listing, which keeps every kind of answer.
             */
            const seed = await runCli({
              args: ['sizes',],
              backendWords: ['--backend', 'aws',],
              env,
              sandbox,
            },);
            expect(seed.exitCode,).toBe(0,);
            /**
             The kept offers file.
             */
            const path = keptOffersPath({
              dir: data,
              profile: AWS_OWN_PROFILE,
            },);
            /**
             Kept answers before the refusal.
             */
            const before = await readKeptOffers(path,);
            expect(before.instanceTypes,).toBeDefined();
            expect(before.quotas?.['us-east-1'],).toBeDefined();
            expect(before.spotPrices?.['us-east-1'],).toBeDefined();
            await using _profile = await withProcessEnvironment({
              MVM_AWS_COMMAND: env.MVM_AWS_COMMAND ?? '',
              MVM_AWS_DATA_DIR: data,
              MVM_FAKE_AWS_DIR: state,
            },);
            /**
             What the fleet answered.
             */
            const outcome = await createFleetOfOne({
              instanceTypes: ['m7i.xlarge',],
              market: 'spot',
              region: 'us-east-1',
              templateId: 'lt-0',
            },);
            expect(outcome.instanceId,).toBe('',);
            expect(outcome.refusals.map(function codeOf(refusal,) {
              return refusal.code;
            },),).toContain(code,);
            /**
             Kept answers after the refusal.
             */
            const after = await readKeptOffers(path,);
            expect(keptAfter(after,),).toBeUndefined();
            // The other kinds of answer stand.
            expect(Object.keys(after,).length,).toBeGreaterThan(0,);
          },
        },);
      },),
  ],
},);
