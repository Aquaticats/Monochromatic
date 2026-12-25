/**
 Tells whether a directory that could not be removed may simply be left.

 @module
 */

import { errorCodeIn, } from '@monochromatic-dev/type-guard-core/ts';

/**
 Errno codes that mean something is still in the directory or something else already removed it.
 */
const DIRECTORY_STILL_USED_OR_GONE_CODES: ReadonlySet<string> = new Set([
  'ENOTEMPTY',
  'ENOENT',
],);

/**
 Whether a caught value is what a `rmdir` of a directory reports when it may be left.

 A build removes the directories of its output directory that hold nothing any more.
 One that holds something stays, and one another build removed first is already gone.
 Neither is this build's failure.

 @param error - Caught value (anything; `try` lifts to `unknown`)

 @returns Whether the directory is left in use or already gone

 @example
 ```ts
 isDirectoryStillUsedOrGone({ error: Object.assign(new Error('x'), { code: 'ENOTEMPTY' }) }); // true
 ```
 */
export function isDirectoryStillUsedOrGone({ error, }: {
  readonly error: unknown;
},): boolean {
  return errorCodeIn({
    error,
    codes: DIRECTORY_STILL_USED_OR_GONE_CODES,
  },);
}
