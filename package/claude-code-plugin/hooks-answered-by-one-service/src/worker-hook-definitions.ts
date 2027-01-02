/**
 The built-in hook definitions workers run.
 
 @module
 */

import {
  BASH_OUTPUT_FILTER_HOOK,
  GUARDRAIL_HOOK,
} from '@monochromatic-dev/claude-code-plugin-source/hook-entry/hook-entries';

import {
  eraseHookDefinition,
  type ErasedHookDefinition,
} from './hook-types.ts';

/**
 The two built-in endpoints workers answer.
 
 @returns endpoint path to its erased hook definition
 
 @example
 ```ts
 const hooks = builtInHookDefinitions();
 ```
 */
function builtInHookDefinitions(): ReadonlyMap<string, ErasedHookDefinition> {
  return new Map<string, ErasedHookDefinition>([
    [
      '/guardrail',
      eraseHookDefinition(GUARDRAIL_HOOK,),
    ],
    [
      '/bash-output-filter',
      eraseHookDefinition(BASH_OUTPUT_FILTER_HOOK,),
    ],
  ],);
}

export { builtInHookDefinitions, };
