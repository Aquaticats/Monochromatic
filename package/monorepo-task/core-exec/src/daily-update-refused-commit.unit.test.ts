/**
 Tests for what a refused commit of the daily update says: the words Git or a hook printed, beside the exit status.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import { errorWithWhatGitPrinted, } from '../dist/final/node/testing.mjs';

/**
 The words the stand-in prints before it ends, as a hook does that refuses a commit.
 */
const REFUSAL = 'the hook refuses: a forbidden string stands in chromapm.lock.json';

/**
 The error a program that prints {@link REFUSAL} and ends with status 1 leaves.

 @returns the error the spawning library throws

 @throws Error when the program ends well

 @example
 ```ts
 const error = await refusedRun();
 ```
 */
async function refusedRun(): Promise<SubprocessError> {
  try {
    await spawn(process.execPath, ['--eval', `console.error(${JSON.stringify(REFUSAL,)}); process.exitCode = 1;`,],);
  }
  catch (error) {
    if (error instanceof SubprocessError) return error;
    throw error;
  }
  throw new Error('the stand-in ended well',);
}

await describe({
  name: errorWithWhatGitPrinted.name,
  children: [
    it({
      name: 'names the exit status and the printed words, and keeps the first error as its cause',
      fn: async () => {
        /**
         What the spawning library threw.
         */
        const error = await refusedRun();
        /**
         What the update's report reads.
         */
        const told = errorWithWhatGitPrinted(error,);
        expect(told.message,).toContain('exit code 1',);
        expect(told.message.split('\n',),).toContain(REFUSAL,);
        expect(told.cause,).toBe(error,);
      },
    },),
  ],
},);
