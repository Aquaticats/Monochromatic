/**
 The check catalogue, and the step names the workflow must spell for its records.

 The checks themselves are data, held in `ci-push-checks-catalogue.data.ts` beside this module: this file is what the rest
 of the program imports, so a check's name and its record step's name can never drift apart.

 @module
 */

import type { PushCheck, } from './ci-push-checks-types.ts';

export {
  CHECK_CATALOGUE,
  SHARED_INPUT_PATTERNS,
} from './ci-push-checks-catalogue.data.ts';

//region The record step's own name

/**
 The name of the step that writes one check's record, which the workflow must spell exactly.

 @param check - the check whose record step is named

 @returns the step name, as `record <id> <marker>`

 @example
 ```ts
 recordStepNameOf({ check: CHECK_CATALOGUE[0] }); // 'record build-forbidden-strings-cli ci-push-checks-task-v1'
 ```
 */
export function recordStepNameOf({ check, }: {
  readonly check: PushCheck;
},): string {
  return `record ${check.id} ${check.marker}`;
}

//endregion The record step's own name
