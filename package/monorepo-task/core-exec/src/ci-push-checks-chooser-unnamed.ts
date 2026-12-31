/**
 The words the check chooser writes for a check a manual run did not name.

 @module
 */

import { oneShardMatrix, } from './ci-push-checks-per-package-shards.ts';
import { STATE_MERGE_OF_CHECK, } from './ci-push-checks-per-package-state-checks.ts';
import {
  type CheckDecision,
  type PushCheck,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';

/**
 The decision of a check a manual run did not name, which starts nothing and records nothing.

 A check that runs packages in shards still gets one placeholder shard, because GitHub refuses an empty matrix before the
 job's condition can skip it.

 @param check - the check the run did not name

 @returns its decision

 @example
 ```ts
 unnamedDecisionOf(check);
 ```
 */
export function unnamedDecisionOf(check: PushCheck,): CheckDecision {
  /**
   Whether the check runs its packages in shards.
   */
  const sharded = STATE_MERGE_OF_CHECK.has(check.id,);
  return {
    id: check.id,
    run: false,
    start: WHOLE_TREE_START,
    reason: 'the manual run names other checks',
    record: 'never',
    fail: false,
    ...(sharded
      ? {
        packages: '',
        matrix: oneShardMatrix(),
      }
      : {}),
  };
}
