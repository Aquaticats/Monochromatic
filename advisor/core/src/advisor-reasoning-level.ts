/**
 The reasoning levels Advisor may ask one model at, and the next level below.

 Advisor asks the highest level a model advertises below `max`, because a `max`
 call frequently runs to the operation deadline. A successful answer with nothing
 visible is the one case where the level changes: the same endpoint is asked the
 same question one level down, which is the only difference between the two
 requests.

 The ladder and the levels a record supports are pi's own
 (`getSupportedThinkingLevels` in `@earendil-works/pi-ai` `dist/models.js`), so a
 level this module offers is one the provider adapter can map.

 @module
 */

import type {
  Model,
  ModelThinkingLevel,
} from '@earendil-works/pi-ai';
import { getSupportedThinkingLevels, } from '@earendil-works/pi-ai/models';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import type { ReadonlyModel, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';

//region Constants

/**
 Levels Advisor may request, all strictly below `max`.
 */
const LEVELS_BELOW_MAX: ReadonlySet<ModelThinkingLevel> = new Set([
  'off',
  'minimal',
  'low',
  'medium',
  'high',
  'xhigh',
],);

//endregion Constants

//region Public API

/**
 Levels Advisor may request of one model, from least to most reasoning.

 @param model - selected endpoint's model record

 @returns supported levels strictly below `max`, in pi's own order

 @example
 ```ts
 const levels = advisorReasoningLevels(model);
 ```
 */
export function advisorReasoningLevels(
  model: ForeignBorrowed<ReadonlyModel>,
): readonly ModelThinkingLevel[] {
  /* oxlint-disable typescript/no-unsafe-type-assertion -- pi's ladder reads `reasoning` and `thinkingLevelMap` only, which the shared scope record carries for the same model the host registry holds. */
  return getSupportedThinkingLevels(model as Model<string>,)
    /* oxlint-enable typescript/no-unsafe-type-assertion */
    .filter(function belowMax(level: ModelThinkingLevel,): boolean {
      return LEVELS_BELOW_MAX.has(level,);
    },);
}

/**
 The two levels one endpoint is asked at, in pi's own order.
 */
export type AdvisorReasoningPlan = {
  /**
   Highest level Advisor may ask this model at.
   */
  readonly highest?: ModelThinkingLevel;
  /**
   Next level below {@link AdvisorReasoningPlan.highest}, which is all an empty answer falls to.
   */
  readonly lower?: ModelThinkingLevel;
};

/**
 Both levels one endpoint is asked at.

 @param model - selected endpoint's model record

 @returns highest supported level below `max`, and the step below it

 @example
 ```ts
 const plan = advisorReasoningPlan(model);
 ```
 */
export function advisorReasoningPlan(
  model: ForeignBorrowed<ReadonlyModel>,
): AdvisorReasoningPlan {
  /**
   Levels this model may be asked at, from least to most reasoning.
   */
  const levels = advisorReasoningLevels(model,);
  /**
   Highest level this model advertises.
   */
  const highest = levels.at(-1,);
  /**
   Level one step below it, absent when the model advertises only one.
   */
  const lower = levels.at(-2,);
  return {
    ...(highest === undefined ? {} : { highest, }),
    ...(lower === undefined ? {} : { lower, }),
  };
}

/**
 Whether an empty answer to the first request may be asked again at a lower level.

 @param model - selected endpoint's model record

 @returns true when the model advertises a level strictly below the highest one

 @example
 ```ts
 const mayAskAgain = canAskAdvisorAgainAtLowerReasoning(model);
 ```
 */
export function canAskAdvisorAgainAtLowerReasoning(
  model: ForeignBorrowed<ReadonlyModel>,
): boolean {
  /**
   Both levels this model may be asked at.
   */
  const plan = advisorReasoningPlan(model,);
  return plan.lower !== undefined;
}

//endregion Public API
