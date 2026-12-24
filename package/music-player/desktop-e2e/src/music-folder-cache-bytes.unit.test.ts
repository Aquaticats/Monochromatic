/**
 Tests for the exact forms of what the hidden folder of a music folder holds.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isLibraryMark, } from './music-folder-cache-bytes.ts';

/**
 Hex digits of one mark, as many as the app writes.
 */
const MARK = '0123456789abcdef'.repeat(2,);

await describe(
  {
    name: isLibraryMark.name,
    children: [
      it({
        name: 'takes thirty-two lowercase hex digits',
        fn: async ({ expect, },) => {
          expect(isLibraryMark(MARK,),).toBe(true,);
        },
      },),
      it({
        name: 'refuses a shorter, a longer, an uppercase and a line-ended text',
        fn: async ({ expect, },) => {
          for (const other of [
            MARK.slice(1,),
            `${MARK}0`,
            MARK.toUpperCase(),
            `${MARK}\n`,
          ])
            expect(isLibraryMark(other,),).toBe(false,);
        },
      },),
    ],
  },
);
