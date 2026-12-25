/**
 How fast `mvm --backend aws sizes` answers from the kept offers file, against a
 first listing that asks Amazon every kind of answer, timed in turns.

 The stand-in `aws` is the only program asked; no account is reached.

 @module
 */

import { rm, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  expectWithinTimesOfControl,
} from '@monochromatic-dev/test-harness-core/ts';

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

/**
 One region with a priced type and a spot price.
 */
const WORLD: AwsWorld = {
  regions: {
    'us-east-1': {
      onDemand: { 'm7i.xlarge': '0.2016000000', },
      quotas: { 'L-1216C47A': 32, 'L-34B43A08': 32, },
      spot: [{ type: 'm7i.xlarge', usd: '0.0800', zone: 'us-east-1a', },],
      types: [{ memoryMiB: 16_384, name: 'm7i.xlarge', vcpus: 4, },],
    },
  },
};

/**
 Most the kept-answer listing may take, as a multiple of a first listing that
 starts every `aws` call. Measured on 2026-12-25 on the rented machine beside
 the machine's log; raised to one and a half times the highest ratio seen.
 */
const MOST_TIMES_FIRST_CALL = 0.75;

await describe({
  name: 'how fast AWS sizes reads kept offers',
  concurrency: 1,
  children: [
    it({
      name: `answers a kept listing within ${String(MOST_TIMES_FIRST_CALL,)} times a first listing`,
      fn: async () => {
        /**
         Disposable home and stand-ins.
         */
        const sandbox = await createSandbox({},);
        try {
          /**
           State of the stand-ins.
           */
          const state = await prepareAwsWorld({
            sandbox,
            world: WORLD,
          },);
          /**
           Environment every call gets.
           */
          const env = awsEnv({ state, },);
          /**
           The AWS data folder holding the kept offers.
           */
          const data = join(
            sandbox.home,
            '.local',
            'share',
            'mvm',
            'aws',
          );
          /**
           Runs one listing and answers its wall time.
           */
          async function listing(): Promise<number> {
            /**
             When the listing started.
             */
            const started = Date.now();
            /**
             What it printed.
             */
            const result = await runCli({
              args: ['sizes',],
              backendWords: ['--backend', 'aws',],
              env,
              sandbox,
            },);
            expect(result.exitCode,).toBe(0,);
            return Date.now() - started;
          }
          // One warm listing so the first timed kept turn sees the file.
          await listing();
          /**
           What was measured.
           */
          const measured = await expectWithinTimesOfControl({
            what: 'the AWS size listing read from the kept offers',
            mostTimes: MOST_TIMES_FIRST_CALL,
            subject: listing,
            control: async function firstListing() {
              await rm(
                data,
                {
                  force: true,
                  recursive: true,
                },
              );
              return await listing();
            },
          },);
          expect(measured.ratio,).toBeLessThanOrEqual(MOST_TIMES_FIRST_CALL,);
        }
        finally {
          await sandbox[Symbol.asyncDispose]();
        }
      },
      timeout: 300_000,
    },),
  ],
},);
