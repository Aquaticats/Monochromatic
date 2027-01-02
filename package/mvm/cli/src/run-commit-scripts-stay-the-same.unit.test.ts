/**
 The three guest scripts the `run-commit` builders make today, byte for byte:
 the one-shot script, the setup phase script and the command phase script.

 The checkout block they share moves into one function for the kept-machine
 refresh script, and this case holds every one of the three to the text it
 had before that move, so the move changes no script a machine runs today.
 The golden texts stand beside this case under
 `fixture.scripts-of-the-run-commit-builders/` and were written by the
 builders before the move.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  runCommitCommandScriptOf,
  runCommitScriptOf,
  runCommitSetupScriptOf,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 The made-up commit and remote every golden text was built from.
 */
const SOURCE = {
  commit: 'a'.repeat(40,),
  remoteUrl: 'https://example.invalid/owner/repo.git',
};

/**
 Reads one golden script text.

 @param name - file name under the fixture folder

 @returns its text

 @example
 ```ts
 await goldenOf('one-shot.sh.txt');
 ```
 */
async function goldenOf(name: string,): Promise<string> {
  return await readFile(
    new URL(`fixture.scripts-of-the-run-commit-builders/${name}`, import.meta.url,),
    'utf8',
  );
}

await describe({
  name: '',
  children: [
    it({
      name: 'the one-shot script is the text it was before the checkout block moved',
      fn: async () => {
        expect(runCommitScriptOf({
          source: SOURCE,
          words: ['true',],
        },),).toBe(await goldenOf('one-shot.sh.txt',),);
      },
    },),
    it({
      name: 'the setup script is the text it was before the checkout block moved',
      fn: async () => {
        expect(runCommitSetupScriptOf({
          preparation: [],
          source: SOURCE,
        },),).toBe(await goldenOf('setup.sh.txt',),);
      },
    },),
    it({
      name: 'the command script is the text it was before the checkout block moved',
      fn: async () => {
        expect(runCommitCommandScriptOf({
          words: ['true',],
        },),).toBe(await goldenOf('command.sh.txt',),);
      },
    },),
  ],
},);
