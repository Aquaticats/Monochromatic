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
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { tookOverTheRentedRun, } from '../dist/final/node/ci-rented-machine-testing.mjs';

/**
 Runs one case with the rented variables and a runner output file of its own.

 @param variables - the values to give `RENTED`, `RENTED_RESULT` and `RENTED_RECORD_STATE`

 @param body - what reads the result and the output file

 @example
 ```ts
 await withRentedVariables({ RENTED: 'true', RENTED_RESULT: 'success', RENTED_RECORD_STATE: 'state=0' }, async ({ output }) => {});
 ```
 */
async function withRentedVariables({
  RENTED,
  RENTED_RESULT,
  RENTED_RECORD_STATE,
}: {
  readonly RENTED: string;
  readonly RENTED_RESULT: string;
  readonly RENTED_RECORD_STATE: string;
}, body: (request: {
  readonly output: string;
},) => Promise<void>,): Promise<void> {
  /**
   A disposable folder for the runner's output file.
   */
  const folder = await mkdtemp(join(
    tmpdir(),
    'ci-rented-taken-over-',
  ),);
  /**
   Where the step appends its output.
   */
  const output = join(
    folder,
    'GITHUB_OUTPUT',
  );
  /**
   The variables' values before this case.
   */
  const before = {
    RENTED: process.env.RENTED,
    RENTED_RESULT: process.env.RENTED_RESULT,
    RENTED_RECORD_STATE: process.env.RENTED_RECORD_STATE,
    GITHUB_OUTPUT: process.env.GITHUB_OUTPUT,
  };
  process.env.RENTED = RENTED;
  process.env.RENTED_RESULT = RENTED_RESULT;
  process.env.RENTED_RECORD_STATE = RENTED_RECORD_STATE;
  process.env.GITHUB_OUTPUT = output;
  try {
    await body({ output, },);
  }
  finally {
    for (const [name, value,] of Object.entries(before,)) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
    await rm(
      folder,
      {
        recursive: true,
        force: true,
      },
    );
  }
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
            await withRentedVariables({
              RENTED: 'false',
              RENTED_RESULT: 'success',
              RENTED_RECORD_STATE: 'state=0',
            }, async ({ output, },) => {
              expect(await tookOverTheRentedRun('The closure rule check',),).toBe(false,);
              let caught: unknown;
              try {
                await readFile(
                  output,
                  'utf8',
                );
              }
              catch (error) {
                caught = error;
              }
              expect((caught as NodeJS.ErrnoException).code,).toBe('ENOENT',);
            },);
          },
        },),
        it({
          name: 'writes the rented run\'s record state and returns true when it passed',
          fn: async () => {
            await withRentedVariables({
              RENTED: 'true',
              RENTED_RESULT: 'success',
              RENTED_RECORD_STATE: 'state=0 1/1',
            }, async ({ output, },) => {
              expect(await tookOverTheRentedRun('The closure rule check',),).toBe(true,);
              expect(await readFile(
                output,
                'utf8',
              ),).toBe('record-state=state=0 1/1\n',);
            },);
          },
        },),
        it({
          name: 'writes the rented run\'s record state and ends red with status 1 when it failed',
          fn: async () => {
            await withRentedVariables({
              RENTED: 'true',
              RENTED_RESULT: 'failure',
              RENTED_RECORD_STATE: 'state=1:package/a/b 1/1',
            }, async ({ output, },) => {
              let caught: unknown;
              try {
                await tookOverTheRentedRun('The closure rule check',);
              }
              catch (error) {
                caught = error;
              }
              expect((caught as { readonly status?: number; }).status,).toBe(1,);
              expect(await readFile(
                output,
                'utf8',
              ),).toBe('record-state=state=1:package/a/b 1/1\n',);
            },);
          },
        },),
      ],
    },),
  ],
},);
