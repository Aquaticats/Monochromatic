/**
 The digest of some rows of `chromapm.lock.json`, for a cache key that has to change with those tools and with no other.

 The lock holds one row for each tool and changes nearly every day, so a key made of the whole file would throw away what
 a job stored whenever any tool moves.

 @module
 */

import { createHash, } from 'node:crypto';

import { toolRowsOf, } from './ci-push-checks-tool-lock-rows.ts';

/**
 The SHA-256 digest of the named rows of the tool lock.

 @param lockText - the text of `chromapm.lock.json`

 @param names - the rows the key depends on

 @param keyOwner - what the key is for, which the error names

 @returns the lowercase hexadecimal digest

 @throws {@link Error} When the text is no tool lock

 @example
 ```ts
 toolLockRowsDigestOf({ lockText, names: ['rust'], keyOwner: 'closure rule tools' }).length; // 64
 ```
 */
export function toolLockRowsDigestOf({
  lockText,
  names,
  keyOwner,
}: {
  readonly lockText: string;
  readonly names: readonly string[];
  readonly keyOwner: string;
},): string {
  /**
   The rows read out of the lock, as one text.
   */
  const rows = toolRowsOf({
    text: lockText,
    names,
  },);
  if (rows === '')
    throw new Error(`chromapm.lock.json is no tool lock, so the ${keyOwner} cache key cannot name its rows`,);
  return createHash('sha256',)
    .update(rows,)
    .digest('hex',);
}
