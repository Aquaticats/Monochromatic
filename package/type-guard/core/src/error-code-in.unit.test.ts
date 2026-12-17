/**
 `errorCodeIn` accepts a real error whose string errno code is in the caller's set.

 A set names every code one decision treats as the same answer while a code
 outside it stays a failure. The body requires a real error and a string code,
 so an errno-shaped plain object and an error with a non-string code are both
 rejected.
 */
import { runInNewContext, } from 'node:vm';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { errorCodeIn, } from '../dist/final/neutral/index.mjs';

//region Fixtures

/**
 Code Node reports for a path that does not exist.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Code Node reports when a path component is a file rather than a directory.
 */
const NOT_A_DIRECTORY_CODE = 'ENOTDIR';

/**
 Code Node reports when this process may not search a path component.
 */
const PERMISSION_CODE = 'EACCES';

/**
 Codes a path-absence decision treats as the same answer.
 */
const ABSENT_PATH_CODES: ReadonlySet<string> = new Set([
  MISSING_PATH_CODE,
  NOT_A_DIRECTORY_CODE,
]);

/**
 Error carrying one errno code, as Node's filesystem functions throw.
 
 @param code - errno code the error carries

 @returns error whose `code` names the given condition
 */
function errorWithCode(code: string,): NodeJS.ErrnoException {
  /**
   The error as Node throws it.
   */
  const error: NodeJS.ErrnoException = new Error(
    `${code}: no such file or directory, open '/run/example/state.json'`,
  );
  error.code = code;
  return error;
}

//endregion Fixtures

await describe({
  name: errorCodeIn.name,
  children: [
    //region Accepted values

    it({
      name: 'accepts an error whose code is in the set',
      fn: async () => {
        expect(errorCodeIn({
          error: errorWithCode(MISSING_PATH_CODE,),
          codes: ABSENT_PATH_CODES,
        },),).toBe(true,);
      },
    },),
    it({
      name: 'accepts a second code the caller names in the same set',
      fn: async () => {
        expect(errorCodeIn({
          error: errorWithCode(NOT_A_DIRECTORY_CODE,),
          codes: ABSENT_PATH_CODES,
        },),).toBe(true,);
      },
    },),
    it({
      name: 'accepts a genuine error from another realm carrying a code in the set',
      fn: async () => {
        /**
         Error built in another realm, which `instanceof Error` refuses.
         */
        const foreign: unknown = runInNewContext(
          `Object.assign(new Error('missing'), { code: '${MISSING_PATH_CODE}' })`,
        );
        expect(errorCodeIn({
          error: foreign,
          codes: ABSENT_PATH_CODES,
        },),).toBe(true,);
      },
    },),

    //endregion Accepted values

    //region Rejected values

    it({
      name: 'rejects an error carrying a code outside the set',
      fn: async () => {
        expect(errorCodeIn({
          error: errorWithCode(PERMISSION_CODE,),
          codes: ABSENT_PATH_CODES,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'rejects an error whose code is not text even when the set is not empty',
      fn: async () => {
        /**
         Error carrying a numeric value where the code belongs.
         */
        const error = Object.assign(new Error('odd failure',), { code: 2, },);
        expect(errorCodeIn({
          error,
          codes: ABSENT_PATH_CODES,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'rejects an error with no code, which names no errno condition',
      fn: async () => {
        expect(errorCodeIn({
          error: new Error('plain failure',),
          codes: ABSENT_PATH_CODES,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'rejects an errno-shaped value that is not an error',
      fn: async () => {
        expect(errorCodeIn({
          error: { code: MISSING_PATH_CODE, },
          codes: ABSENT_PATH_CODES,
        },),).toBe(false,);
      },
    },),
    ...([
      { name: 'undefined', value: undefined, },
      { name: 'null', value: null, },
      { name: 'a string', value: MISSING_PATH_CODE, },
      { name: 'a number', value: 0, },
      { name: 'a boolean', value: true, },
    ] as const).map(function primitiveCase(fixture,) {
      return it({
        name: `rejects ${fixture.name}, which is no error at all`,
        fn: async () => {
          expect(errorCodeIn({
            error: fixture.value,
            codes: ABSENT_PATH_CODES,
          },),).toBe(false,);
        },
      },);
    },),

    //endregion Rejected values
  ],
},);
