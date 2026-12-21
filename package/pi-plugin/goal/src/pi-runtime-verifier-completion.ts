/**
 Default noninteractive settlement-review exhaustion runtime scenario.
 
 @module
 */

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import { GOAL_STATE_ENTRY_TYPE, } from './constants.ts';
import { isGoalEvent, } from './events.ts';
import {
  requireCondition,
  settleGoalRun,
} from './pi-runtime-verifier-access.ts';
import type { GoalRuntimeHarness, } from './pi-runtime-verifier-harness.ts';

//region Persisted goal-state inspection

/**
 Check whether latest private goal-state entry records valid reviewer exhaustion.
 
 @param entries - selected active-branch entries
 
 @returns whether latest goal-state entry is valid review-unavailable terminal state
 
 @example
 ```ts
 latestGoalStateEventIsReviewUnavailable(sessionManager.getBranch());
 ```
 */
function latestGoalStateEventIsReviewUnavailable(
  entries: ForeignBorrowed<ReturnType<GoalRuntimeHarness['sessionManager']['getBranch']>>,
): boolean {
  /**
   Latest persisted private goal-state entry, even when its payload is malformed.
   */
  const latestGoalEntry = entries
    .toReversed()
    .find(function isGoalStateEntry(
      entry: ForeignBorrowed<ReturnType<GoalRuntimeHarness['sessionManager']['getBranch']>[number]>,
    ) {
      return (entry.type === 'custom') && (entry.customType === GOAL_STATE_ENTRY_TYPE);
    },);
  return (latestGoalEntry?.type === 'custom')
    && isGoalEvent(latestGoalEntry.data,)
    && (latestGoalEntry.data
      .kind
      === 'review_unavailable');
}

//endregion Persisted goal-state inspection

/**
 Verify discovered settlement review terminates when reviewers are unavailable.
 
 @param harness - real-loader harness positioned on active branch
 
 @returns exhaustion scenario summary
 
 @throws when tool inventory, terminal state, or footer differs
 
 @example
 ```ts
 await verifyDefaultCompletionExhaustion(harness);
 ```
 */
async function verifyDefaultCompletionExhaustion(
  harness: GoalRuntimeHarness,
): Promise<string> {
  requireCondition({
    condition: harness.extension
      .tools
      .size
      === 0,
    message: 'goal extension exposed a primary-model completion tool',
  },);
  await settleGoalRun({
    harness,
    stopReason: 'stop',
  },);
  requireCondition({
    condition: latestGoalStateEventIsReviewUnavailable(harness.sessionManager
      .getBranch(),),
    message: 'reviewer exhaustion did not persist terminal state',
  },);
  requireCondition({
    condition: harness.statuses
      .at(-1,)
      === 'CLEARED',
    message: 'terminal reviewer exhaustion did not clear footer',
  },);
  return 'noninteractive settlement-review exhaustion with zero primary tools';
}

export {
  latestGoalStateEventIsReviewUnavailable,
  verifyDefaultCompletionExhaustion,
};
