/**
 Checks a caught value against one named errno code.

 @module
 */

import { isErrnoException, } from './is-errno-exception.ts';

/**
 Returns whether a thrown value is an error whose `code` equals the named code.

 The code is the caller's argument, so "missing entry" (`ENOENT`), "a path
 component is a file" (`ENOTDIR`) and every other condition stay decisions each
 call site states, while the requirement that the value be a real error lives
 in one body.

 @param error - caught value, usually a `catch` binding

 @param code - exact errno code the caller treats as the answer

 @returns whether the value is an error carrying that code

 @example
 ```ts
 const error: NodeJS.ErrnoException = Object.assign(new Error('missing'), { code: 'ENOENT' });
 hasErrorCode({ error, code: 'ENOENT' }); // true
 hasErrorCode({ error, code: 'ENOTDIR' }); // false
 ```
 */
export function hasErrorCode({
  error,
  code,
}: {
  readonly error: unknown;
  readonly code: string;
},): boolean {
  return isErrnoException(error,)
    && (error.code === code);
}
