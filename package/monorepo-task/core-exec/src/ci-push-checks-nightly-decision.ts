/**
 One nightly check's decision: its range starts at its last green night, and a red night leaves the older anchor.

 The daily run writes no record for a red night, so the next night still sees everything that night read and runs again.
 A night with nothing it reads changed records a pass at the head and runs nothing.

 @module
 */

import type { CheckCoverage, } from './ci-push-checks-coverage.ts';
import {
  changedNameOf,
  shortCommitOf,
} from './ci-push-checks-decision-reason.ts';
import type { CheckEvidence, } from './ci-push-checks-decision.ts';
import {
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
  type RecordState,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';

//region What one night reads

/**
 The evidence of one nightly check on the daily run: its record and the range since the last green night.

 @param check - the nightly check

 @param recordOf - the record store's answer for one check

 @param coverageAt - what the check reads out of one range

 @param rangeAt - reads the range from one commit to the head, at most once per commit

 @returns the record and the check's coverage since it

 @example
 ```ts
 await nightlyEvidenceOf({ check, recordOf, coverageAt, rangeAt });
 ```
 */
export async function nightlyEvidenceOf({
  check,
  recordOf,
  coverageAt,
  rangeAt,
}: {
  readonly check: PushCheck;
  readonly recordOf: (id: string,) => RecordState;
  readonly coverageAt: (range: ChangedPaths,) => Promise<CheckCoverage>;
  readonly rangeAt: (start: string,) => Promise<ChangedPaths>;
},): Promise<CheckEvidence> {
  /**
   The record of this check's last green night.
   */
  const record = recordOf(check.id,);
  if (record.kind !== 'found') return { record, };
  return {
    record,
    coverage: await coverageAt(await rangeAt(record.commit,),),
  };
}

//endregion What one night reads

//region The decision

/**
 The decision of a manual run that names other checks, for a nightly check it did not name.

 @param check - the nightly check

 @returns the decision, which starts nothing and records nothing

 @example
 ```ts
 notNamedNightlyDecisionOf(check);
 ```
 */
export function notNamedNightlyDecisionOf(check: PushCheck,): CheckDecision {
  return {
    id: check.id,
    run: false,
    start: WHOLE_TREE_START,
    reason: 'a manual run starts it only when it names it',
    record: 'never',
    fail: false,
  };
}

/**
 One nightly check on the daily run: the same rule as a push to main, anchored at its last green night.

 A night that writes no record, because it was red, leaves the older commit as the anchor, so the range includes
 everything that night read and the check runs again.

 @param evidence - the store's answer and the check's range since its last green night

 @param answer - the answer being built

 @returns the check's answer

 @example
 ```ts
 decideNightlyCheckOnSchedule({ evidence, answer });
 ```
 */
export function decideNightlyCheckOnSchedule({
  evidence,
  answer,
}: {
  readonly evidence: CheckEvidence;
  readonly answer: CheckDecision;
},): CheckDecision {
  if (evidence.record
    .kind
    === 'unreadable') {
    return {
      ...answer,
      fail: true,
      record: 'never',
      reason: `its last passed commit could not be read, so the daily run must not start it blind: ${evidence.record
        .message}`,
    };
  }
  if (evidence.record
    .kind
    === 'absent') {
    return {
      ...answer,
      run: true,
      start: WHOLE_TREE_START,
      record: 'on-success',
      reason: 'no record of a passed run, so the daily run reads the whole tree',
    };
  }
  /**
   The commit of the last green night, which anchors this night's range.
   */
  const anchor = evidence.record
    .commit;
  if (evidence.coverage === undefined) {
    return {
      ...answer,
      run: true,
      start: anchor,
      record: 'on-success',
      reason: 'no range could be anchored, so the daily run reads the whole tree',
    };
  }
  if (evidence.coverage
    .changeCount
    === 0) {
    return {
      ...answer,
      start: anchor,
      record: 'on-success',
      reason: `nothing it reads changed since the last green night, at ${shortCommitOf(anchor,)}`,
    };
  }
  return {
    ...answer,
    run: true,
    start: anchor,
    record: 'on-success',
    reason: `reads ${changedNameOf(evidence.coverage,)} since the last green night, at ${shortCommitOf(anchor,)}`,
  };
}

//endregion The decision
