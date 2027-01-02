/**
 Tests for the code a caught value carries.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { errorCodeOf, } from '../dist/final/neutral/index.mjs';

await describe({
  name: errorCodeOf.name,
  children: [
    it({
      name: 'reads the code of a failure of the file system',
      fn: async () => {
        try {
          await readFile('/a-folder-nobody-has/a-file-nobody-has',);
          throw new Error('the file was there',);
        }
        catch (error: unknown) {
          expect(errorCodeOf(error,),).toBe('ENOENT',);
        }
      },
    },),
    it({
      name: 'answers empty text for a value without a code in words',
      fn: async () => {
        /**
         Failure that carries words and no code.
         */
        const withoutCode = new Error('offline',);
        expect(errorCodeOf(withoutCode,),).toBe('',);
        expect(errorCodeOf({ code: 404, },),).toBe('',);
        expect(errorCodeOf('plain failure',),).toBe('',);
        expect(errorCodeOf(null,),).toBe('',);
        expect(errorCodeOf(undefined,),).toBe('',);
      },
    },),
  ],
},);
