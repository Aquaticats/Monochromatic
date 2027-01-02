/**
 Controls for the one PowerShell quoting the Windows dev-tools recipe writes its
 words through: the curly single quotation marks PowerShell 7 also ends a
 quoted text at are doubled, and a word holding a NUL byte is refused.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { startStepLineOf, } from '../dist/final/node/index.mjs';

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'doubles every PowerShell single quote, including the curly ones',
      fn: async () => {
        expect(startStepLineOf('it\u2019s',),)
          .toContain(`'mvm dev tools: step start it\u2019\u2019s'`,);
      },
    },),
    it({
      name: 'refuses a word holding a NUL byte',
      fn: async () => {
        /**
         The refusal, or `undefined` when the call answered instead.
         */
        let caught: unknown;
        try {
          startStepLineOf('a\0b',);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('NUL',);
      },
    },),
  ],
},);
