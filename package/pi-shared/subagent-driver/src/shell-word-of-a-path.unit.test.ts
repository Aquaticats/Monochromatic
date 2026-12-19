/**
 One path as one POSIX shell word: what a shell reads back from the words the launcher's line gives a person, and the characters a path
 that is not quoted would be read apart at.

 The words here stand for no program's output: they are the paths a run's name can make, and what this module writes.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { shellWordOf, } from '../dist/final/node/index.mjs';

await describe({
  name: shellWordOf.name,
  children: [
    it({
      name: 'puts a plain path into single quotes, which read back as the same path',
      fn: async () => {
        expect(shellWordOf({ word: '/fixture/homedir/temp/agent/copy-route-scratch', },),).toBe(
          '\'/fixture/homedir/temp/agent/copy-route-scratch\'',
        );
      },
    },),
    it({
      name: 'keeps a space, a dollar sign and a glob inside the word they belong to',
      fn: async () => {
        expect(shellWordOf({ word: '/fixture/homedir/a run $HOME *.txt', },),).toBe('\'/fixture/homedir/a run $HOME *.txt\'',);
      },
    },),
    it({
      name: 'closes the word at each quote in the path and escapes it outside, so a quote cannot end the word early',
      fn: async () => {
        /**
         The word that reads back the path `~/it's`, which is a path a run's name can make.
         */
        const onePiece = String.raw`'/fixture/homedir/it'\''s'`;
        expect(shellWordOf({ word: String.raw`/fixture/homedir/it's`, },),).toBe(onePiece,);
        /**
         The word that reads back two quotes with nothing between them.
         */
        const twoPieces = String.raw`'a'\'''\''b'`;
        expect(shellWordOf({ word: String.raw`a''b`, },),).toBe(twoPieces,);
      },
    },),
    it({
      name: 'keeps a newline and a backslash inside the word',
      fn: async () => {
        expect(shellWordOf({ word: 'a\nb\\c', },),).toBe('\'a\nb\\c\'',);
      },
    },),
    it({
      name: 'reads the empty path as an empty word, which is no path at all',
      fn: async () => {
        expect(shellWordOf({ word: '', },),).toBe('\'\'',);
      },
    },),
  ],
},);
