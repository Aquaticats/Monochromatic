/**
 Tests for the catalog entry of the `flex-10` model a Pi pool runs, which no NeuralWatt listing names.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { NeuralWattModelFacts, } from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';
import {
  FLEX_LANE_SUFFIX,
  plainFlexIdOf,
} from '@monochromatic-dev/pi-shared-model-pool/ts';
import {
  FLEX_10_PRICE_MULTIPLIER,
  POOL_FLEX_MODEL_ID,
  projectNeuralWattModels,
  recordingCatalog,
  withFlex10Entry,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Plain flex lane as a listing names it, with a price no tier may copy.
 */
const PLAIN_FLEX: NeuralWattModelFacts = {
  id: plainFlexIdOf(POOL_FLEX_MODEL_ID,),
  name: 'Fixture Model (flex)',
  input: ['text', 'image',],
  contextWindow: 1_000,
  maxTokens: 100,
  reasoningEfforts: { high: 'high', },
  pricing: { inputPerMillion: 65, outputPerMillion: 130, },
};

/**
 Standard lane of the same model, whose price a tier's price is a share of.
 */
const STANDARD: NeuralWattModelFacts = {
  ...PLAIN_FLEX,
  id: PLAIN_FLEX.id
    .slice(0, -FLEX_LANE_SUFFIX.length,),
  name: 'Fixture Model',
  pricing: { inputPerMillion: 100, outputPerMillion: 200, },
};

/**
 Flex lane of a model no pool runs.
 */
const OTHER_FLEX: NeuralWattModelFacts = {
  ...PLAIN_FLEX,
  id: `another-model${FLEX_LANE_SUFFIX}`,
};

/**
 Ids a facts list names, in its order.

 @param facts - facts to read

 @returns one id for each entry
 */
function idsOf(facts: readonly NeuralWattModelFacts[],): readonly string[] {
  return facts.map(function idOf(one,) {
    return one.id;
  },);
}

//endregion Fixtures

await describe({
  name: withFlex10Entry.name,
  children: [
    it({
      name: 'adds the pool\'s model right after its plain flex lane, and an entry for no other flex lane',
      fn: async function addsOneEntry() {
        const served = withFlex10Entry({ facts: [STANDARD, PLAIN_FLEX, OTHER_FLEX,], },);
        expect(idsOf(served,),).toEqual([
          STANDARD.id,
          PLAIN_FLEX.id,
          POOL_FLEX_MODEL_ID,
          OTHER_FLEX.id,
        ],);
      },
    },),
    it({
      name: 'gives it the flex lane\'s limits, inputs and efforts, and the tier\'s share of the standard price',
      fn: async function factsOfTheEntry() {
        const added = withFlex10Entry({ facts: [STANDARD, PLAIN_FLEX,], },).at(-1,);
        expect(added?.contextWindow,).toBe(PLAIN_FLEX.contextWindow,);
        expect(added?.maxTokens,).toBe(PLAIN_FLEX.maxTokens,);
        expect(added?.input,).toEqual(PLAIN_FLEX.input,);
        expect(added?.reasoningEfforts,).toEqual(PLAIN_FLEX.reasoningEfforts,);
        expect(added?.pricing
          ?.inputPerMillion,).toBe((STANDARD.pricing?.inputPerMillion ?? 0) * FLEX_10_PRICE_MULTIPLIER,);
        expect(added?.pricing
          ?.outputPerMillion,).toBe((STANDARD.pricing?.outputPerMillion ?? 0) * FLEX_10_PRICE_MULTIPLIER,);
        // A rate the listing leaves out stays out rather than becoming a number.
        expect(added?.pricing
          ?.cachedInputPerMillion,).toBe(undefined,);
      },
    },),
    it({
      name: 'names no price when the listing has no standard lane to take it from, never the plain flex price',
      fn: async function noStandardLane() {
        const added = withFlex10Entry({ facts: [PLAIN_FLEX,], },).at(-1,);
        expect(added?.id,).toBe(POOL_FLEX_MODEL_ID,);
        expect(added?.pricing,).toBe(undefined,);
      },
    },),
    it({
      name: 'adds nothing when the listing has no plain flex lane, or names the pool\'s model itself',
      fn: async function nothingToAdd() {
        const withoutTheLane = withFlex10Entry({ facts: [STANDARD,], },);
        expect(idsOf(withoutTheLane,),).toEqual([STANDARD.id,],);
        const listed = [PLAIN_FLEX, { ...PLAIN_FLEX, id: POOL_FLEX_MODEL_ID, },];
        expect(withFlex10Entry({ facts: listed, },),).toEqual(listed,);
      },
    },),
    it({
      name: 'reaches the catalog Pi resolves models from, live or recorded at build',
      fn: async function reachesTheCatalog() {
        for (const models of [projectNeuralWattModels({ facts: [STANDARD, PLAIN_FLEX,], },), recordingCatalog(),]) {
          expect(models.map(function idOf(model,) {
            return model.id;
          },),).toContain(POOL_FLEX_MODEL_ID,);
        }
      },
    },),
  ],
},);
