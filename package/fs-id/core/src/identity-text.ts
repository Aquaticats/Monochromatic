/**
 Whether stored text is a filesystem identity.
 
 @module
 */

import { rustAccepts, } from './rust-library.ts';
import type { FsId, } from './types.ts';

/**
 Character that would end a text early on its way to the library.
 */
const ZERO_CHARACTER = '\0';

/**
 Checks whether string follows generated filesystem-ID grammar.
 
 @param value - Candidate identifier
 
 @returns Whether value has known source prefix and safe payload
 
 @example
 ```ts
 isFsId('volume-serial_1a2b-3c4d'); // true
 ```
 */
export function isFsId(value: string,): value is FsId {
  return (!value.includes(ZERO_CHARACTER,)) && rustAccepts(value,);
}

/**
 Asserts generated filesystem-ID grammar.
 
 @param value - Candidate identifier
 
 @returns Nothing after narrowing value to generated identity
 
 @throws when value does not have generated shape
 
 @example
 ```ts
 assertFsId('fs-uuid_abcd');
 ```
 */
export function assertFsId(value: string,): asserts value is FsId {
  if (!isFsId(value,))
    throw new TypeError('invalid generated filesystem identity',);
}
