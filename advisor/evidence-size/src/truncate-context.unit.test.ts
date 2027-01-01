/**
 Unit tests for deterministic head-and-tail context truncation.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CONTEXT_TRUNCATION_MARKER,
  truncateContext,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Context truncation budget for tests.
 */
const TRUNCATION_BUDGET = 5;

//endregion Fixtures

await describe({
  name: truncateContext.name,
  children: [
    it({
      name: 'preserves head and tail when truncating with a marker-fitting budget',
      fn: async () => {
        /**
         Budget large enough to hold the omission marker and some head and tail.
         */
        const markerFittingBudget = CONTEXT_TRUNCATION_MARKER.length + TRUNCATION_BUDGET;
        /**
         Truncation result for text longer than that budget.
         */
        const result = truncateContext({
          text: 'abcdefghij'.repeat(markerFittingBudget,),
          maxChars: markerFittingBudget,
        },);
        expect(result.truncated,).toBe(true,);
        expect(result.text,).toContain(CONTEXT_TRUNCATION_MARKER,);
        expect(result.text.length,).toBeLessThanOrEqual(markerFittingBudget,);
      },
    },),
    it({
      name: 'returns empty text when the budget cannot hold the omission marker',
      fn: async () => {
        /**
         Truncation result for text longer than a marker-short budget.
         */
        const result = truncateContext({
          text: 'abcdefghij'.repeat(TRUNCATION_BUDGET,),
          maxChars: TRUNCATION_BUDGET,
        },);
        expect(result.truncated,).toBe(true,);
        expect(result.text,).toBe('',);
        expect(result.text.length,).toBeLessThanOrEqual(TRUNCATION_BUDGET,);
      },
    },),
  ],
},);
