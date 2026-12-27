/**
 The host ssh stand-in takes the shared Windows guest paths from their small
 module and never imports the whole built program: every host command starts a
 fresh stand-in, so importing the built entry costs every command time its
 caller waits for.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Path of the stand-in source file.
 */
const STAND_IN_SOURCE = join(
  import.meta.dirname,
  'fixture.ssh-stand-in.ts',
);

await describe({
  name: 'the host ssh stand-in imports no built program',
  children: [
    it({
      name: 'names the shared guest paths module and no built entry',
      fn: async () => {
        /**
         Source text of the stand-in.
         */
        const source = await readFile(STAND_IN_SOURCE, 'utf8',);
        expect(source.includes('windows-guest-paths.ts',),).toBe(true,);
        expect([...source.matchAll(/dist\/final\/node\/index\.mjs/g,)].length,).toBe(0,);
      },
    },),
  ],
},);
