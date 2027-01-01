import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createEffectAnalysisBudget,
  SemanticBridgeError,
} from '../dist/final/node/index.mjs';

/**
 Step ceiling used to prove completed steps are counted.
 */
const STEP_LIMIT = 2;

/**
 Delay long enough for a clock-based ceiling of STEP_LIMIT milliseconds to expire.
 */
const BUSY_HOST_DELAY_MILLISECONDS = 40;

/**
 Length of the one-cell waiter buffer.
 */
const WAITER_BYTES = 4;

/**
 Integer every waiter starts at.
 */
const WAITER_INITIAL_VALUE = 0;

await describe({
  name: createEffectAnalysisBudget.name,
  children: [
    it({
      name: 'counts completed steps and ignores time spent waiting',
      fn: async () => {
        const budget = createEffectAnalysisBudget(STEP_LIMIT,);
        Atomics.wait(
          new Int32Array(new SharedArrayBuffer(WAITER_BYTES,),),
          WAITER_INITIAL_VALUE,
          WAITER_INITIAL_VALUE,
          BUSY_HOST_DELAY_MILLISECONDS,
        );
        budget.record('source',);
        budget.assertAvailable('report',);
        let caught: unknown;
        try {
          budget.record('fixed-point finalization',);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(SemanticBridgeError,);
        expect((caught as SemanticBridgeError).reason,).toBe('analysis-incomplete',);
        let afterExhaustion: unknown;
        try {
          budget.assertAvailable('report',);
        }
        catch (error) {
          afterExhaustion = error;
        }
        expect(afterExhaustion,).toBeInstanceOf(SemanticBridgeError,);
      },
    },),
    it({
      name: 'rejects a negative or fractional step limit',
      fn: async () => {
        const invalidLimits = [-1, 1.5,];
        for (const invalidLimit of invalidLimits) {
          let caught: unknown;
          try {
            createEffectAnalysisBudget(invalidLimit,);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(TypeError,);
        }
      },
    },),
  ],
},);
