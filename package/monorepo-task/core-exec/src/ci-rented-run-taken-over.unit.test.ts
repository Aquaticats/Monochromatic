/**
 The job of a check takes over the state a rented machine left, or does the check itself when this leg stands for no
 rented machine.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { tookOverTheRentedRun, } from '../dist/final/node/ci-rented-machine-testing.mjs';

/**
 The step of one case: where it writes, and its clean-up.
 */
type RentedStep = AsyncDisposable & {
  /**
   Where the step appends its output.
   */
  readonly output: string;
};

/**
 Gives the next case its rented variables and a runner output file of its own.

 Every case sets all four variables, and the cases run one after another in a process of their own, so no value has to be
 put back.

 @param RENTED - whether the leg stands for a rented machine

 @param RENTED_RESULT - how the job on that machine ended

 @param RENTED_RECORD_STATE - what it left for the check's record

 @returns the output file, whose folder goes with the case

 @example
 ```ts
 await using step = await rentedStep({ RENTED: 'true', RENTED_RESULT: 'success', RENTED_RECORD_STATE: 'state=0' });
 ```
 */
async function rentedStep({
  RENTED,
  RENTED_RESULT,
  RENTED_RECORD_STATE,
}: {
  readonly RENTED: string;
  readonly RENTED_RESULT: string;
  readonly RENTED_RECORD_STATE: string;
},): Promise<RentedStep> {
  /**
   The folder of this case's output file.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'ci-rented-taken-over-',
  ),);
  /**
   Where the step appends its output.
   */
  const output = join(
    folder,
    'GITHUB_OUTPUT',
  );
  process.env.RENTED = RENTED;
  process.env.RENTED_RESULT = RENTED_RESULT;
  process.env.RENTED_RECORD_STATE = RENTED_RECORD_STATE;
  process.env.GITHUB_OUTPUT = output;
  return {
    output,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: tookOverTheRentedRun.name,
      children: [
        it({
          name: 'returns false and leaves the check to this job when this leg is no rented run',
          fn: async () => {
            await using step = await rentedStep({
              RENTED: 'false',
              RENTED_RESULT: 'success',
              RENTED_RECORD_STATE: 'state=0',
            },);
            expect(await tookOverTheRentedRun('The closure rule check',),).toBe(false,);
            let caught: unknown;
            try {
              await readFile(
                step.output,
                'utf8',
              );
            }
            catch (error) {
              caught = error;
            }
            expect((caught as NodeJS.ErrnoException).code,).toBe('ENOENT',);
          },
        },),
        it({
          name: 'writes the rented run\'s record state and returns true when it passed',
          fn: async () => {
            await using step = await rentedStep({
              RENTED: 'true',
              RENTED_RESULT: 'success',
              RENTED_RECORD_STATE: 'state=0 1/1',
            },);
            expect(await tookOverTheRentedRun('The closure rule check',),).toBe(true,);
            expect(await readFile(
              step.output,
              'utf8',
            ),).toBe('record-state=state=0 1/1\n',);
          },
        },),
        it({
          name: 'writes the rented run\'s record state and ends red with status 1 when it failed',
          fn: async () => {
            await using step = await rentedStep({
              RENTED: 'true',
              RENTED_RESULT: 'failure',
              RENTED_RECORD_STATE: 'state=1:package/a/b 1/1',
            },);
            let caught: unknown;
            try {
              await tookOverTheRentedRun('The closure rule check',);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as { readonly status?: number; }).status,).toBe(1,);
            expect(await readFile(
              step.output,
              'utf8',
            ),).toBe('record-state=state=1:package/a/b 1/1\n',);
          },
        },),
      ],
    },),
  ],
},);
