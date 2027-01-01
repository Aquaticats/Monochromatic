/**
 The path of the claim one held file is claimed by, a dotted name in the waiting folder beside it.

 `a-claim-on-a-held-file.ts` uses it to make and release the claim.

 @module
 */

import { join, } from 'node:path';

/**
 The character a claim's name begins with, which no pass reads as a held file.
 */
const DOTTED = '.';

/**
 What a claim's name ends with, after the held file's own name.
 */
const CLAIM_SUFFIX = '.claim';

/**
 The file one held file is claimed by: a dotted name in the waiting folder, which a pass reading the queue skips.

 @param folder - the waiting folder

 @param file - the held file's name in it

 @returns the claim's path

 @example
 ```ts
 const path = claimFileOfHeldFile({ folder: '/w', file: '98-a-round' },);
 ```
 */
export function claimFileOfHeldFile({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
}): string {
  return join(
    folder,
    `${DOTTED}${file}${CLAIM_SUFFIX}`,
  );
}
