/**
 Tells whether removing a directory of the shared staging directory may be skipped.

 @module
 */

import { errorCodeIn, } from '@monochromatic-dev/type-guard-core/ts';

/**
 Errno codes that mean a sibling still stages in the directory or already took it.
 */
const DIRECTORY_STAGED_IN_OR_GONE_CODES: ReadonlySet<string> = new Set([
  'ENOTEMPTY',
  'ENOENT',
],);

/**
 Whether a caught value is what a `rmdir` of the shared staging directory reports.

 The directory stays when a sibling config is still staging inside it, and is already gone when a
 sibling took it away first. Neither is this build's failure.

 @param error - Caught value (anything; `try` lifts to `unknown`)

 @returns Whether the directory is left for a sibling or already gone

 @example
 ```ts
 isDirectoryStagedInOrGone({ error: Object.assign(new Error('x'), { code: 'ENOTEMPTY' }) }); // true
 ```
 */
export function isDirectoryStagedInOrGone({ error, }: {
  readonly error: unknown;
},): boolean {
  return errorCodeIn({
    error,
    codes: DIRECTORY_STAGED_IN_OR_GONE_CODES,
  },);
}
