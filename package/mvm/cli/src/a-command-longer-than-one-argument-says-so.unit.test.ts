/**
 Controls that an `exec` command too long for one process argument is named in
 words a person reads, never as the operating system's `E2BIG` refusal.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { beamExec, } from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Longer than the 131,072 bytes one process argument may hold.
 */
const TOO_LONG_WORD = 'x'.repeat(200_000,);

/**
 Sets one environment variable for one scope, restoring its earlier value then.

 @param name - variable name

 @param value - value the scope gives it

 @returns handle that restores the variable
 */
function withEnvironmentVariable({
  name,
  value,
}: {
  readonly name: string;
  readonly value: string;
},): Disposable {
  /**
   Value the variable held before the scope replaced it.
   */
  const prior = process.env[name];
  process.env[name] = value;
  return {
    [Symbol.dispose](): void {
      if (prior === undefined)
        Reflect.deleteProperty(
          process.env,
          name,
        );
      else
        process.env[name] = prior;
    },
  };
}

await describe({
  name: 'a command longer than one argument says so',
  concurrency: 1,
  children: [
    it({
      name: 'names the length of an exec command rather than E2BIG',
      fn: async () => {
        using _command = withEnvironmentVariable({
          name: 'MVM_BEAM_COMMAND',
          value: JSON.stringify(['/bin/true',],),
        },);
        let caught: unknown;
        try {
          await beamExec({
            name: 'dev-01',
            words: [TOO_LONG_WORD,],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain(
          'the command is longer than one argument may be',
        );
        expect((caught as Error).message,).not.toContain('E2BIG',);
      },
    },),
  ],
},);
