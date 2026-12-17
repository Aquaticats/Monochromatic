/**
 Fail-closed synchronous effect-analysis work budget.
 
 Counts completed analysis steps instead of elapsed clock time, so a busy host cannot exhaust
 the safety ceiling while the same analysis still finishes its work.
 
 @module
 */

import { SemanticBridgeError, } from './semantic-bridge-error.ts';

/**
 Default project-wide analyzer step ceiling guarding pathological reachable graphs.
 
 The longest package measured on 2026-12-17, `package/git-policy/cli`, completed 1,565 steps
 across five warm runs, and the former 120-second clock ceiling sat about twelve times above
 the longest warm package clock; this ceiling keeps that margin over the measured step count.
 Workload-specific latency gates remain stricter than this safety ceiling.
 */
const DEFAULT_ANALYSIS_BUDGET_STEPS = 20_000;

/**
 Cumulative synchronous step budget for one exact project index.
 */
export type EffectAnalysisBudget = {
  readonly record: (phase: string) => void;
  readonly assertAvailable: (phase: string) => void;
};

/**
 Creates cumulative step budget that rejects incomplete analysis.
 
 @param limitSteps - Maximum completed analyzer steps.
 
 @returns counter recording only synchronous analyzer operations.
 
 @throws TypeError when configured limit is negative or not an integer.
 
 @example
 ```ts
 const budget = createEffectAnalysisBudget();
 budget.record('source');
 budget.assertAvailable('report');
 ```
 */
export function createEffectAnalysisBudget(
  limitSteps: number = DEFAULT_ANALYSIS_BUDGET_STEPS,
): EffectAnalysisBudget {
  if ((!Number.isSafeInteger(limitSteps,)) || (limitSteps < 0))
    throw new TypeError(`Effect analysis budget must be a nonnegative integer: ${String(limitSteps,)}.`,);
  /**
   Mutable completed analyzer step count excluding work between Oxlint callbacks.
   */
  const state = { consumedSteps: 0, };

  /**
   Throws stable fail-closed error after budget is exhausted.
   
   @param phase - Analyzer phase that cannot safely continue.
   
   @throws SemanticBridgeError when no work budget remains.
   */
  function assertAvailable(phase: string,): void {
    if (state.consumedSteps < limitSteps)
      return;
    throw new SemanticBridgeError({
      reason: 'analysis-incomplete',
      message: `Effect analysis budget exhausted before ${phase}: ${String(state.consumedSteps,)} of ${String(limitSteps,)} steps consumed.`,
    },);
  }

  return {
    record(phase: string,): void {
      state.consumedSteps += 1;
      assertAvailable(phase,);
    },
    assertAvailable,
  };
}
