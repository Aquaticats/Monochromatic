/**
 Tests that mergeAsArrived yields in completion order, not submission order.
 
 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { mergeAsArrived, } from '../dist/final/node/exports-for-built-artifact-tests.mjs';

/**
 Resolves to a label after a delay, modelling a probe that settles later.
 
 @param label - identifier yielded on completion
 
 @param ms - delay before resolving
 
 @returns the label after the delay
 */
async function delayed(label: string, ms: number): Promise<string> {
  await wait(ms);
  return label;
}

/**
 Rejects after a delay, modelling a probe that fails after a sibling has already
 resolved.
 
 @param message - rejection text
 
 @param ms - delay before rejecting
 
 @returns a promise that never resolves
 */
async function delayedRejection(message: string, ms: number): Promise<never> {
  await wait(ms);
  throw new Error(message,);
}

await describe({
  name: mergeAsArrived.name,
  children: [
    it({
      name: 'yields fastest-first regardless of task order',
      fn: async ({ expect, }) => {
        const order: string[] = [];
        for await (const value of mergeAsArrived({
          tasks: [
            delayed('slow', 40),
            delayed('fast', 5),
            delayed('medium', 20),
          ],
        })) {
          order.push(value);
        }
        expect(order).toEqual(['fast', 'medium', 'slow',]);
      },
    }),

    it({
      name: 'yields every task exactly once',
      fn: async ({ expect, }) => {
        const seen: string[] = [];
        for await (const value of mergeAsArrived({
          tasks: [delayed('a', 5), delayed('b', 5), delayed('c', 5),],
        })) {
          seen.push(value);
        }
        expect(seen.toSorted()).toEqual(['a', 'b', 'c',]);
      },
    }),

    it({
      name: 'skips a rejecting task and still yields every resolved sibling',
      fn: async ({ expect, }) => {
        const seen: string[] = [];
        let caught: unknown;
        try {
          for await (const value of mergeAsArrived({
            tasks: [
              delayed('slow', 40),
              delayedRejection('probe boom', 10,),
              delayed('fast', 5),
            ],
          })) {
            seen.push(value);
          }
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeUndefined();
        expect(seen,).toEqual(['fast', 'slow',]);
      },
    }),
  ],
});
