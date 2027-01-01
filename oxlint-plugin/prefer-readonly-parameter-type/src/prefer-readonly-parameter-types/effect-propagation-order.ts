/**
 Order the fixed point visits summaries in: what a callable reads comes before it.

 A pass carries an effect up every call whose callee it has already visited, so in
 this order one pass carries it the whole way up any chain without recursion. The
 scan lists a file's callables last declared first, which for a file that declares
 callees above their callers was the one order that moved an effect a single call
 per pass: the time then grew with the square of the chain.

 Only the number of passes depends on this order. The fixed point repeats until a
 pass changes nothing, so a read this module misses costs a pass and no effect.

 @module
 */

import {
  type MutableEffectSummary,
  OWNED_CALLABLE_UNAVAILABLE,
} from './effect-summary-model.ts';

/**
 Keys of the callables whose summaries one summary's propagation reads.

 @param summary - Summary being propagated

 @returns Callees, callbacks handed to them and observers handed to members

 @example
 ```ts
 keysRead(summary); // ['file.ts:0:40:263']
 ```
 */
function keysRead(summary: MutableEffectSummary,): readonly string[] {
  return [
    ...summary.calls
      .flatMap(function keysOfEdge(edge,): readonly string[] {
        return [
          edge.calleeKey,
          ...edge.callbackKeysByCalleeSlot
            .filter(function isKey(key,): key is string {
              return key !== OWNED_CALLABLE_UNAVAILABLE;
            },),
        ];
      },),
    ...summary.elementApplications
      .map(function observerKey(application,): string {
        return application.callbackKey;
      },),
  ];
}

/**
 One step of the walk: a callable to look into, or one whose reads are all placed.
 */
type OrderStep = {
  readonly key: string;
  readonly readsArePlaced: boolean;
};

/**
 Summaries with every callable after the ones it reads, except around a cycle.

 Walks with an explicit stack, so a long chain of calls cannot exhaust the call
 stack. Callables that read nothing of each other keep the order they came in.

 @param summaries - Summaries keyed by callable

 @returns Every summary once

 @example
 ```ts
 calleesBeforeCallers(summaries);
 ```
 */
export function calleesBeforeCallers(
  summaries: ReadonlyMap<string, MutableEffectSummary>,
): readonly MutableEffectSummary[] {
  /**
   Summaries placed so far.
   */
  const ordered: MutableEffectSummary[] = [];
  /**
   Keys already looked into.
   */
  const reached = new Set<string>();
  /**
   Steps still to take, the next one last.
   */
  const steps: OrderStep[] = [...summaries.keys(),]
    .toReversed()
    .map(function firstStep(key,): OrderStep {
      return {
        key,
        readsArePlaced: false,
      };
    },);
  while (steps.length > 0) {
    /**
     Step taken now, absent only when the stack changed unexpectedly.
     */
    const step = steps.pop();
    if (step === undefined)
      continue;
    /**
     Summary of the step's callable, absent for one that has none.
     */
    const summary = summaries.get(step.key,);
    if (summary === undefined)
      continue;
    if (step.readsArePlaced) {
      ordered.push(summary,);
      continue;
    }
    if (reached.has(step.key,))
      continue;
    reached.add(step.key,);
    steps.push({
      key: step.key,
      readsArePlaced: true,
    },);
    for (const key of keysRead(summary,)) {
      if (!reached.has(key,)) {
        steps.push({
          key,
          readsArePlaced: false,
        },);
      }
    }
  }
  return ordered;
}
