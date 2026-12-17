/**
 Checks a caught value against a caller-named set of errno codes.

 @module
 */

import { isErrnoException, } from './is-errno-exception.ts';

/**
 Returns whether a thrown value is an error whose string `code` is in the set.

 A set lets one decision name every code it treats as the same answer, such as
 `ENOENT` and `ENOTDIR` for an absent path, while a code outside the set stays
 a failure the caller rethrows. The set is the caller's argument, so two
 subsystems that disagree keep their difference visible at the call site.

 @param error - caught value, usually a `catch` binding

 @param codes - errno codes the caller treats as the same answer

 @returns whether the value is an error carrying one of those codes

 @example
 ```ts
 const absentCodes: ReadonlySet<string> = new Set(['ENOENT', 'ENOTDIR']);
 const error: NodeJS.ErrnoException = Object.assign(new Error('missing'), { code: 'ENOENT' });
 errorCodeIn({ error, codes: absentCodes }); // true
 ```
 */
export function errorCodeIn({
  error,
  codes,
}: {
  readonly error: unknown;
  readonly codes: ReadonlySet<string>;
},): boolean {
  return isErrnoException(error,)
    && ((typeof error.code) === 'string')
    && codes.has(error.code,);
}
