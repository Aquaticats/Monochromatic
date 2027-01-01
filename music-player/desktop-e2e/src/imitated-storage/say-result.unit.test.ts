/**
 Tests for printing the guest's result: a program that ends itself right after printing must leave the whole result in
 the pipe its caller reads, which takes only a part at once.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { sayResult, } from './say-result.ts';

/* oxlint-disable typescript/strict-void-return -- node:util.promisify accepts execFile although execFile also returns a ChildProcess; only the promise is used */
/**
 {@link execFile} giving a promise.
 */
const execFileAsync = promisify(execFile,);
/* oxlint-enable typescript/strict-void-return */

/**
 Far more than a pipe holds, as a result with long click timelines is.
 */
const RESULT_LENGTH = 1_048_576;

/**
 What the guest's program does at its end. It is given the module that prints.
 */
const END_OF_RUN = `
const [module, length] = process.argv.slice(1);
const { sayResult } = await import(module);
await sayResult('x'.repeat(Number(length)));
process.exit(0);
`;

await describe({
  name: '',
  children: [
    describe({
      name: sayResult.name,
      children: [
        it({
          name: 'leaves the whole result to the reader of a program that ends itself right after',
          fn: async ({ expect, }) => {
            const { stdout, } = await execFileAsync(
              process.execPath,
              [
                '--input-type=module',
                '--eval',
                END_OF_RUN,
                new URL(
                  'say-result.ts',
                  import.meta.url,
                ).href,
                String(RESULT_LENGTH,),
              ],
              { maxBuffer: RESULT_LENGTH * 2, },
            );
            expect(stdout.length,).toBe(RESULT_LENGTH,);
          },
        },),
      ],
    },),
  ],
},);
