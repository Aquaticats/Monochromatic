/**
 The words a caller names an OVHcloud flavor outright with: the flag and
 environment variable a create reads, and the environment variable alone that a
 clone reads.

 `flavors.ts` and `flavors-nearest-and-refusal.ts` use these and `flavors.ts`
 exports them.

 @module
 */

import {
  overrideWords,
  SERVER_TYPE_FLAG,
} from '../size-request.ts';
import { FLAVOR_ENV, } from './config.ts';

//region Selection

/**
 How a caller names a flavor outright, on the command line and in the environment.
 */
export const OVH_OVERRIDE_OPTIONS: string = overrideWords({
  environmentVariable: FLAVOR_ENV,
  flag: SERVER_TYPE_FLAG,
},);

/**
 How a clone names a flavor outright. `create --from` refuses a `--server-type`,
 so the environment variable is the only way a clone can name one, and a refusal
 on that path names only that.
 */
export const OVH_CLONE_OVERRIDE_OPTIONS: string = overrideWords({
  environmentVariable: FLAVOR_ENV,
},);

//endregion Selection
