/**
 The name a machine of mvm carries at Google Cloud.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';

/**
 Full Google Cloud name of one unprefixed name.

 @param name - unprefixed machine name

 @returns the full machine name

 @example
 ```ts
 fullNameOf('dev'); // 'mvm-dev'
 ```
 */
export function fullNameOf(name: string,): string {
  return `${VM_PREFIX}${name}`;
}
