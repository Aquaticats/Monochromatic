/**
 Tests for running a command, with programs every Linux has.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  run,
  runHoldingEventLoop,
} from './shell.ts';
import { pathExists, } from './whether-path-exists.ts';

await describe({
  name: '',
  children: [
    it({
      name: 'gives what a command printed, awaited or holding the event loop',
      fn: async ({ expect, }) => {
        expect(await run({ command: 'printf', args: ['a',], },),).toBe('a',);
        expect(runHoldingEventLoop({ command: 'printf', args: ['b',], },),).toBe('b',);
      },
    },),
    it({
      name: 'ends the input of a command that reads, and fails when the command fails',
      fn: async ({ expect, }) => {
        expect(await run({ command: 'cat', args: [], },),).toBe('',);
        /**
         What came of a failing command.
         */
        const [failed,] = await Promise.allSettled([run({ command: 'false', args: [], },),],);
        expect(failed?.status,).toBe('rejected',);
      },
    },),
    it({
      name: 'tells a path that is there from one that is not',
      fn: async ({ expect, }) => {
        expect(await pathExists(import.meta.filename,),).toBe(true,);
        expect(await pathExists(`${import.meta.filename}/nothing`,),).toBe(false,);
      },
    },),
  ],
},);
