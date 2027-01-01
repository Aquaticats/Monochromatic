/**
 Runtime validation helpers for pipe step slots.
 
 Split from `run.ts` so the execution module stays under the line-count
 budget while keeping validation named and independently documented.
 
 @module
 */

import {
  PipeStepGapError,
  PipeStepOverflowError,
} from './errors.ts';

/**
 Sentinel returned by `indexOf` when no missing step slot exists.
 */
const NO_STEP_GAP = -1;

/**
 Highest step number the overloads support.
 */
const MAXIMUM_STEP_COUNT = 9;

/**
 Sentinel returned when a property key names no numbered step.
 */
const NOT_A_STEP_KEY: unique symbol = Symbol('key names no numbered pipeline step',);

/**
 Throws when a later step appears after a missing step.
 
 @param steps - Ordered step slots from `fn1` through `fn9`, inspected with array methods only so
 no `noUncheckedIndexedAccess` guard is needed per element.
 
 @throws {@link PipeStepGapError} when step keys are not contiguous.
 
 @example
 ```ts
 assertContiguousSteps([(input) => input, undefined]);
 ```
 */
export function assertContiguousSteps(steps: readonly unknown[],): void {
  /**
   First missing step slot, or `-1` when all slots are present.
   */
  const firstGap = steps.indexOf(undefined,);

  if (firstGap === NO_STEP_GAP)
    return;

  /**
   Whether any later slot is present after the first missing slot.
   */
  const hasLaterStep = steps
    .slice(firstGap + 1,)
    .some(function stepIsPresent(step,) {
      return step !== undefined;
    },);

  if (hasLaterStep)
    throw new PipeStepGapError(firstGap,);
}

/**
 Reads the decimal step number from one `fnN` key.
 
 @param key - Property key inspected for the `fn` step prefix.
 
 @returns Step number, or {@link NOT_A_STEP_KEY} when the key is not `fn` followed by decimal digits.
 
 @example
 ```ts
 stepNumberFromKey('fn11'); // 11
 ```
 */
function stepNumberFromKey(key: string,): number | typeof NOT_A_STEP_KEY {
  if (!key.startsWith('fn',))
    return NOT_A_STEP_KEY;
  /**
   Decimal text after the `fn` prefix.
   */
  const stepText = key.slice(2,);
  if (stepText.length === 0)
    return NOT_A_STEP_KEY;
  for (const character of stepText) {
    if ((character < '0') || (character > '9'))
      return NOT_A_STEP_KEY;
  }
  return Number(stepText,);
}

/**
 Throws when an unsupported step beyond `fn9` is present.
 
 @param steps - Runtime argument object whose own step keys are inspected; any
 defined `fnN` key with N above nine signals overflow because the overloads cap arity at nine.
 
 @throws {@link PipeStepOverflowError} when any step key beyond `fn9` is present.
 
 @example
 ```ts
 assertNoOverflowStep({ fn11: () => 1 });
 ```
 */
export function assertNoOverflowStep(steps: Readonly<Record<string, unknown>>,): void {
  for (const [key, value,] of Object.entries(steps,)) {
    if (value === undefined)
      continue;
    /**
     Step number parsed from the key, absent for arguments that are not step keys.
     */
    const stepNumber = stepNumberFromKey(key,);
    if ((typeof stepNumber) === 'symbol')
      continue;
    if (stepNumber > MAXIMUM_STEP_COUNT)
      throw new PipeStepOverflowError(key,);
  }
}
