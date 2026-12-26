/**
 Short random identifier pieces for temporary task names and staging files of
 the Windows Sandbox backend.

 @module
 */

import { randomUUID, } from 'node:crypto';

//region Constants

/**
 Characters kept from a random identifier: enough to keep two calls apart in
 one attempt folder.
 */
const SHORT_RANDOM_ID_CHARACTERS = 8;

//endregion Constants

//region Identifier

/**
 Short random identifier derived from a UUID, used in task names and staging
 file names inside one attempt folder.

 @returns a short random hexadecimal identifier

 @example
 ```ts
 shortRandomId();
 ```
 */
export function shortRandomId(): string {
  return randomUUID()
    .slice(
      0,
      SHORT_RANDOM_ID_CHARACTERS,
    );
}

//endregion Identifier
