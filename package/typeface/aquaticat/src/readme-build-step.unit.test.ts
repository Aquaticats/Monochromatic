/**
 Guards the README build step's mention of the `opentype.js` identifier.
 
 The identifier stays on one source line and is backticked, so the rendered
 step reads `opentype.js` instead of two broken words.
 
 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fixture path

/**
 Package README whose build step is guarded.
 */
const README_FILE = join(import.meta.dirname, '..', 'README.md',);

//endregion Fixture path

await describe({
  name: 'README build step',
  children: [
    it({
      name: 'keeps the opentype.js identifier whole and backticked',
      fn: async () => {
        /**
         Package README text.
         */
        const readme = await readFile(README_FILE, 'utf8',);
        /**
         Source line naming the identifier.
         */
        const opentypeLine = readme.split('\n',).find(function namesLibrary(line,): boolean {
          return line.includes('opentype.js',);
        },);
        expect(readme,).toContain('via `opentype.js`',);
        expect(readme,).not.toContain('via opentype.js',);
        expect(opentypeLine,).toBeDefined();
        expect(opentypeLine,).toContain('`opentype.js`',);
        expect(readme.split('\n',).some(function splitsToken(line,): boolean {
          return line.trimEnd().endsWith('opentype.',);
        },),).toBe(false,);
      },
    },),
  ],
},);
