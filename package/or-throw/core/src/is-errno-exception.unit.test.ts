/**
 `isErrnoException` accepts only an error carrying an errno code.
 
 Node's filesystem and process functions throw real `Error` instances whose
 `code` names the condition, so the guard reads the code only from a real
 error. A bare object shaped like an errno comes from another thrower, and
 reading its `code` as a missing path would swallow that failure. An error
 without a code names no errno condition. `Error.isError` also keeps genuine
 errors from another realm, which an `instanceof Error` check would refuse.
 */
import { runInNewContext, } from 'node:vm';

import {
  describe,
  expect,
  expectTypeOf,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isErrnoException, } from '@monochromatic-dev/or-throw-core';

//region Fixtures

/**
 Code Node reports for a path that does not exist.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Error carrying an errno code, as Node's filesystem functions throw.
 
 @returns Error whose `code` names a missing path.
 */
function errnoError(): NodeJS.ErrnoException {
  /**
   The error as Node throws it.
   */
  const error: NodeJS.ErrnoException = new Error(
    `${MISSING_PATH_CODE}: no such file or directory, open '/run/example/state.json'`,
  );
  error.code = MISSING_PATH_CODE;
  return error;
}

//endregion Fixtures

await describe({
  name: isErrnoException.name,
  children: [
    //region Accepted values

    it({
      name: 'accepts the error Node throws for a path it cannot open',
      fn: async () => {
        /**
         Verdict on the error Node throws.
         */
        const verdict = isErrnoException(errnoError(),);
        expect(verdict,).toBe(true,);
      },
    },),
    it({
      name: 'accepts an error subclass once it carries a code',
      fn: async () => {
        /**
         Package error subclass carrying an errno code.
         */
        const error: NodeJS.ErrnoException = new TypeError('config read failed',);
        error.code = MISSING_PATH_CODE;
        expect(isErrnoException(error,),).toBe(true,);
      },
    },),
    it({
      name: 'accepts a genuine error from another realm carrying a code',
      fn: async () => {
        /**
         Error built in another realm, which `instanceof Error` refuses.
         */
        const foreign: unknown = runInNewContext(
          `Object.assign(new Error('missing'), { code: '${MISSING_PATH_CODE}' })`,
        );
        expect(isErrnoException(foreign,),).toBe(true,);
      },
    },),

    //endregion Accepted values

    //region Rejected values

    it({
      name: 'rejects an error with no code, which names no errno condition',
      fn: async () => {
        /**
         Verdict on an error with no code.
         */
        const verdict = isErrnoException(new Error('plain failure',),);
        expect(verdict,).toBe(false,);
      },
    },),
    it({
      name: 'rejects an errno-shaped value that is not an error',
      fn: async () => {
        expect(isErrnoException({ code: MISSING_PATH_CODE, },),).toBe(false,);
      },
    },),
    it({
      name: 'rejects an object built from Error.prototype without error data',
      fn: async () => {
        /**
         Prototype-only impostor carrying a code.
         */
        const impostor: unknown = Object.assign(
          Object.create(Error.prototype,),
          { code: MISSING_PATH_CODE, },
        );
        expect(isErrnoException(impostor,),).toBe(false,);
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
        name: `rejects ${fixture.name}, which carries no code at all`,
        fn: async () => {
          expect(isErrnoException(fixture.value,),).toBe(false,);
        },
      },);
    },),

    //endregion Rejected values

    //region Narrowing

    it({
      name: 'narrows an unknown caught value so its code is readable',
      fn: async () => {
        /**
         Value as a caller holds it in a `catch` clause.
         */
        const value: unknown = errnoError();
        if (!isErrnoException(value,))
          throw new Error('the fixture is an errno exception',);
        expect(value.code,).toBe(MISSING_PATH_CODE,);
        expectTypeOf(value,).toEqualTypeOf<NodeJS.ErrnoException>();
      },
    },),

    //endregion Narrowing
  ],
},);
