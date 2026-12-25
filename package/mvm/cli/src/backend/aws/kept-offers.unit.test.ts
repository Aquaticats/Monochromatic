/**
 A refusal by Amazon drops the kept answer it contradicts, shown against
 `fixture.aws-cli-stand-in.ts` through the fleet call: no account is asked
 anything.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AWS_OWN_PROFILE,
  createFleetOfOne,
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
            const sandbox = await createSandbox({},);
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
            try {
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
              /**
               Environment as it stood before this case.
               */
              const saved = {
                command: process.env.MVM_AWS_COMMAND,
                data: process.env.MVM_AWS_DATA_DIR,
                fake: process.env.MVM_FAKE_AWS_DIR,
                profile: process.env.MVM_AWS_PROFILE,
              };
              process.env.MVM_AWS_COMMAND = env.MVM_AWS_COMMAND;
              process.env.MVM_AWS_DATA_DIR = data;
              process.env.MVM_FAKE_AWS_DIR = state;
              delete process.env.MVM_AWS_PROFILE;
              try {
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
              }
              finally {
                if (saved.command === undefined)
                  delete process.env.MVM_AWS_COMMAND;
                else
                  process.env.MVM_AWS_COMMAND = saved.command;
                if (saved.data === undefined)
                  delete process.env.MVM_AWS_DATA_DIR;
                else
                  process.env.MVM_AWS_DATA_DIR = saved.data;
                if (saved.fake === undefined)
                  delete process.env.MVM_FAKE_AWS_DIR;
                else
                  process.env.MVM_FAKE_AWS_DIR = saved.fake;
                if (saved.profile === undefined)
                  delete process.env.MVM_AWS_PROFILE;
                else
                  process.env.MVM_AWS_PROFILE = saved.profile;
              }
              /**
               Kept answers after the refusal.
               */
              const after = await readKeptOffers(path,);
              expect(keptAfter(after,),).toBeUndefined();
              // The other kinds of answer stand.
              expect(Object.keys(after,).length,).toBeGreaterThan(0,);
            }
            finally {
              await sandbox[Symbol.asyncDispose]();
            }
          },
        },);
      },),
  ],
},);
