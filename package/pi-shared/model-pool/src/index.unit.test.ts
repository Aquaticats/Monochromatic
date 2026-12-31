/**
 Tests for the record of which models the Pi pools run, read from the built package.

 They hold the rules the owner set for the list and repeat none of its entries.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  FLEX_10_TIER_SUFFIX,
  FLEX_LANE_SUFFIX,
  NEURALWATT_DEEPSEEK_STANDARD_MODEL,
  OPENROUTER_EMBER_MODEL,
  plainFlexIdOf,
  type PooledModel,
  runsOnAFlexLane,
  VERCEL_AI_GATEWAY_EMBER_MODEL,
  WRITER_AND_REVIEWER_MODELS,
} from '../dist/final/node/index.mjs';

/**
 Model id the flex cases hang a suffix on.
 */
const A_MODEL = 'a-model';

/**
 Ember's routes, in the order the list ends with them.
 */
const EMBER_ROUTES: readonly PooledModel[] = [
  OPENROUTER_EMBER_MODEL,
  VERCEL_AI_GATEWAY_EMBER_MODEL,
];

/**
 One model as a command line names it, unique to its provider.

 @param model - model to name

 @returns `provider/id`
 */
function labelOf(model: PooledModel,): string {
  return `${model.provider}/${model.id}`;
}

await describe({
  name: 'the members the virtual writer and reviewer ask',
  children: [
    it({
      name: 'names no member twice',
      fn: async function noMemberTwice() {
        expect(new Set(WRITER_AND_REVIEWER_MODELS.map(labelOf,),).size,).toBe(WRITER_AND_REVIEWER_MODELS.length,);
      },
    },),
    it({
      name: 'holds no member of the provider named deepseek, which is never used',
      fn: async function noDeepSeekProvider() {
        expect(WRITER_AND_REVIEWER_MODELS.filter(function isForbidden(model,) {
          return model.provider === 'deepseek';
        },),).toEqual([],);
      },
    },),
    it({
      name: 'holds no NeuralWatt standard lane, which the owner closed on 2026-12-15',
      fn: async function noStandardLane() {
        expect(WRITER_AND_REVIEWER_MODELS.map(labelOf,),).not.toContain(labelOf(NEURALWATT_DEEPSEEK_STANDARD_MODEL,),);
      },
    },),
    it({
      name: 'names Ember last after every plan member, through OpenRouter and then through Vercel',
      fn: async function emberLast() {
        expect(WRITER_AND_REVIEWER_MODELS.slice(-EMBER_ROUTES.length,),).toEqual(EMBER_ROUTES,);
        expect(WRITER_AND_REVIEWER_MODELS.filter(function isEmber(model,) {
          return EMBER_ROUTES.includes(model,);
        },),).toHaveLength(EMBER_ROUTES.length,);
      },
    },),
  ],
},);

await describe({
  name: plainFlexIdOf.name,
  children: [
    it({
      name: 'answers the plain lane for the flex-10 tier',
      fn: async function tierToLane() {
        expect(plainFlexIdOf(`${A_MODEL}${FLEX_10_TIER_SUFFIX}`,),).toBe(`${A_MODEL}${FLEX_LANE_SUFFIX}`,);
      },
    },),
    it({
      name: 'answers every other id as it stands',
      fn: async function othersUntouched() {
        for (const id of [A_MODEL, `${A_MODEL}${FLEX_LANE_SUFFIX}`, `${A_MODEL}-10`,])
          expect(plainFlexIdOf(id,),).toBe(id,);
      },
    },),
  ],
},);

await describe({
  name: runsOnAFlexLane.name,
  children: [
    it({
      name: 'reads the plain lane and its flex-10 tier as flex, and a standard id as not',
      fn: async function flexOrNot() {
        expect(runsOnAFlexLane(`${A_MODEL}${FLEX_LANE_SUFFIX}`,),).toBe(true,);
        expect(runsOnAFlexLane(`${A_MODEL}${FLEX_10_TIER_SUFFIX}`,),).toBe(true,);
        expect(runsOnAFlexLane(A_MODEL,),).toBe(false,);
      },
    },),
  ],
},);
