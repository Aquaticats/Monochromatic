/**
 Reference model of the customizable entry points for generated option plans
 (`./options-plan.ts`), predicting results from `docs/API.md` and
 `docs/deepmergeCustom.md`.

 Where the docs are silent, the model follows the current dispatch, and each
 such point is pinned separately as an intent question in
 `./known-defect-options.unit.test.ts`:

 - a container present in only one input, and every value at or past
   `maxDepth`, goes to `mergeOthers`, never to the container's function;
 - an option set to `false` resolves to the default `mergeOthers` (the last
   value), not a custom one;
 - invalid `maxDepth` values fall back to 1000.

 Plans never return `actions.skip` at the root: that leaks the symbol to the
 caller (known defect).

 The into variants mutate the target, so the into model tracks whether each
 position is the target's own value (`target`) or a key the target lacks
 (`seeded`). When the filter removes every value at a key the target has,
 the target keeps its value (`./mutation-custom.unit.test.ts`). Known
 regions reported as excluded rather than predicted: every value removed at
 a key the target lacks, and the first value removed while a later one
 survives (`./known-defect-mutation.unit.test.ts`,
 `./known-defect.unit.test.ts`); a Map entry only the target holds, which
 the into merge never visits, when a custom function would change it
 (`./known-defect-options.unit.test.ts`).

 @module
 */

import {
  ExcludedRegionError,
  contextOf,
  ignoreEvent,
  mergeAt,
} from './options-model-core.ts';
import {
  type ModelEvent,
  SKIP,
} from './options-model-choice.ts';
import type { OptionsPlan, } from './options-plan.ts';

/**
 Effective `maxDepth` after the invalid-option fallback.
 
 @internal
 */
export { effectiveMaxDepth, } from './options-model-core.ts';

/**
 Predict a customized merge for a plan: `deepmergeCustom`, or
 `deepmergeFastUnsafeCustom` when `fast` is set.

 @param values - Tree inputs.

 @param plan - Option plan.

 @param fast - Whether to model a FastUnsafe variant.

 @param observe - Receives the model branches the prediction reaches.

 @returns Predicted result.

 @throws When a planned skip reaches the root, which plans must not allow.

 @example
 ```ts
 const expected = modelMergeWithOptions({ values, plan, fast: false, });
 ```
 */
export function modelMergeWithOptions(
  {
    values,
    plan,
    fast,
    observe = ignoreEvent,
  }: {
    readonly values: readonly unknown[];
    readonly plan: OptionsPlan;
    readonly fast: boolean;
    readonly observe?: (event: ModelEvent,) => void;
  },
): unknown {
  /**
   Merge result.
   */
  const merged = mergeAt({
    context: contextOf({
      fast,
      into: false,
      observe,
      plan,
    },),
    depth: 0,
    slot: 'none',
    values,
  },);
  if (merged === SKIP)
    throw new Error('modelMergeWithOptions: a planned skip reached the root',);
  return merged;
}

/**
 Prediction of an into merge: the target's final shape, or the known-defect
 region the inputs fall in.
 */
export type IntoPrediction =
  | {
    readonly modelled: false;
    readonly region: string;
  }
    | {
      readonly modelled: true;
      readonly expected: unknown;
    };

/**
 Predict the target of `deepmergeIntoCustom` (or
 `deepmergeIntoFastUnsafeCustom` when `fast` is set) for a plan.

 @param values - Target first, then the sources.

 @param plan - Into option plan.

 @param fast - Whether to model the FastUnsafe variant.

 @param observe - Receives the model branches the prediction reaches, only
   when the inputs are modelled.

 @returns Predicted target, or the excluded region.

 @throws When the model rejects the plan for another reason.

 @example
 ```ts
 const prediction = modelMergeIntoWithOptions({ values: [target, ...sources,], plan, fast: false, });
 ```
 */
export function modelMergeIntoWithOptions(
  {
    values,
    plan,
    fast,
    observe = ignoreEvent,
  }: {
    readonly values: readonly unknown[];
    readonly plan: OptionsPlan;
    readonly fast: boolean;
    readonly observe?: (event: ModelEvent,) => void;
  },
): IntoPrediction {
  /**
   Events of this prediction, forwarded only when it is modelled.
   */
  const events: ModelEvent[] = [];
  try {
    /**
     Predicted target.
     */
    const expected = mergeAt({
      context: contextOf({
        fast,
        into: true,
        observe: function record(event,) {
          events.push(event,);
        },
        plan,
      },),
      depth: 0,
      slot: 'target',
      values,
    },);
    for (const event of events)
      observe(event,);
    return {
      expected,
      modelled: true,
    };
  } catch (error) {
    if (error instanceof ExcludedRegionError) {
      return {
        modelled: false,
        region: error.message,
      };
    }
    throw error;
  }
}
