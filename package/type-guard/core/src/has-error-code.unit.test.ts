/**
 `hasErrorCode` accepts a real error carrying exactly the named errno code.

 The code is the caller's argument, while the requirement that the thrown value
 be a real `Error` comes from `isErrnoException`. An error with another code, an
 error without a code, and an errno-shaped plain object are all rejected. A
 genuine error from another realm carrying the named code is accepted.
 */
import { runInNewContext, } from 'node:vm';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { hasErrorCode, } from '../dist/final/neutral/index.mjs';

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
  name: hasErrorCode.name,
  children: [
    //region Accepted values

    it({
      name: 'accepts the error Node throws for a path it cannot open',
      fn: async () => {
        expect(hasErrorCode({
          error: errorWithCode(MISSING_PATH_CODE,),
          code: MISSING_PATH_CODE,
        },),).toBe(true,);
      },
    },),
    it({
      name: 'accepts a genuine error from another realm carrying the named code',
      fn: async () => {
        /**
         Error built in another realm, which `instanceof Error` refuses.
         */
        const foreign: unknown = runInNewContext(
          `Object.assign(new Error('missing'), { code: '${MISSING_PATH_CODE}' })`,
        );
        expect(hasErrorCode({
          error: foreign,
          code: MISSING_PATH_CODE,
        },),).toBe(true,);
      },
    },),

    //endregion Accepted values

    //region Rejected values

    it({
      name: 'rejects an error carrying another code',
      fn: async () => {
        expect(hasErrorCode({
          error: errorWithCode(NOT_A_DIRECTORY_CODE,),
          code: MISSING_PATH_CODE,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'rejects an error with no code, which names no errno condition',
      fn: async () => {
        expect(hasErrorCode({
          error: new Error('plain failure',),
          code: MISSING_PATH_CODE,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'rejects an errno-shaped value that is not an error',
      fn: async () => {
        expect(hasErrorCode({
          error: { code: MISSING_PATH_CODE, },
          code: MISSING_PATH_CODE,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'rejects an object built from Error.prototype without error data',
      fn: async () => {
        /**
         Prototype-only impostor carrying the named code.
         */
        const impostor: unknown = Object.assign(
          Object.create(Error.prototype,),
          { code: MISSING_PATH_CODE, },
        );
        expect(hasErrorCode({
          error: impostor,
          code: MISSING_PATH_CODE,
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
          expect(hasErrorCode({
            error: fixture.value,
            code: MISSING_PATH_CODE,
          },),).toBe(false,);
        },
      },);
    },),

    //endregion Rejected values
  ],
},);
