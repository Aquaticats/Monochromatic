/**
 The number of `aws` programs a cold `sizes` and a cold `list` start: one for
 the keys, none else, because every read goes over HTTPS.

 The world lives in the stand-in state; the local server answers the direct
 HTTPS reads and the stand-in `aws` counts every program started. No account is
 asked anything.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
} from './fixture.cli-harness.ts';
import {
  startAwsDirectServer,
  writeAwsDirectCommand,
} from './backend/aws/fixture.aws-direct-server.ts';
import {
  prepareAwsWorld,
  type AwsWorld,
  type WorldType,
} from './backend/aws/fixture.aws-world.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Both quota codes at one value.

 @param vcpus - value

 @returns the quotas
 */
function bothQuotas(vcpus: number,): Readonly<Record<string, number>> {
  return {
    'L-1216C47A': vcpus,
    'L-34B43A08': vcpus,
  };
}

/**
 The one type both regions offer.
 */
const PLAIN: WorldType = {
  memoryMiB: 16_384,
  name: 'm7i.xlarge',
  vcpus: 4,
};

/**
 Two regions, each with a limit, a type and both prices.
 */
const WORLD: AwsWorld = {
  regions: {
    'eu-west-1': {
      onDemand: { 'm7i.xlarge': '0.1900000000', },
      quotas: bothQuotas(32,),
      spot: [{ type: 'm7i.xlarge', usd: '0.0700', zone: 'eu-west-1a', },],
      types: [PLAIN,],
    },
    'us-east-1': {
      onDemand: { 'm7i.xlarge': '0.2016000000', },
      quotas: bothQuotas(32,),
      spot: [{ type: 'm7i.xlarge', usd: '0.0800', zone: 'us-east-1a', },],
      types: [PLAIN,],
    },
  },
};

/**
 The one call mvm may start `aws` for: the keys.
 */
const CREDENTIAL_CALL: readonly string[] = [
  'configure',
  'export-credentials',
  '--profile',
  'mvm',
];

await describe({
  name: 'a cold sizes and list start one aws program',
  children: [
    it({
      name: 'sizes starts aws once, for the keys',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State of the stand-in world and the program record.
         */
        const state = await prepareAwsWorld({
          sandbox,
          world: WORLD,
        },);
        await using server = await startAwsDirectServer({ world: WORLD, },);
        /**
         Recorded programs, oldest first.
         */
        const programs = await writeAwsDirectCommand({
          sandbox,
          state,
        },);
        /**
         What the cold listing answered.
         */
        const result = await runCli({
          args: ['sizes',],
          backendWords: ['--backend', 'aws',],
          env: {
            MVM_AWS_API_URL: server.apiUrl,
            MVM_FAKE_AWS_DIR: state,
            MVM_AWS_DATA_DIR: join(
              sandbox.home,
              'aws-data',
            ),
          },
          sandbox,
        },);
        expect(result.stderr,).not.toContain('cannot go over HTTPS',);
        expect(result.exitCode,).toBe(0,);
        expect(await programs(),).toEqual([CREDENTIAL_CALL,],);
        expect(server.requests.length,).toBeGreaterThan(0,);
      },
    },),

    it({
      name: 'list starts aws once, for the keys',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State of the stand-in world and the program record.
         */
        const state = await prepareAwsWorld({
          sandbox,
          world: WORLD,
        },);
        await using server = await startAwsDirectServer({ world: WORLD, },);
        /**
         Recorded programs, oldest first.
         */
        const programs = await writeAwsDirectCommand({
          sandbox,
          state,
        },);
        /**
         What the listing answered.
         */
        const result = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'aws',],
          env: {
            MVM_AWS_API_URL: server.apiUrl,
            MVM_FAKE_AWS_DIR: state,
            MVM_AWS_DATA_DIR: join(
              sandbox.home,
              'aws-data',
            ),
          },
          sandbox,
        },);
        expect(result.stderr,).not.toContain('cannot go over HTTPS',);
        expect(result.exitCode,).toBe(0,);
        expect(await programs(),).toEqual([CREDENTIAL_CALL,],);
        expect(server.requests.length,).toBeGreaterThan(0,);
      },
    },),
  ],
},);
