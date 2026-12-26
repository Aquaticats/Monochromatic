/**
 The rule for one check: whether it runs at this head, where its range starts, and what its record step must do.

 The rule is a function of four things and nothing else, which is why it is the part of the plan that is tested most
 directly: the check, the event that started the run, what the record store answered for the check, and what the check
 reads out of its range.

 @module
 */

import type { CheckCoverage, } from './ci-push-checks-coverage.ts';
import {
  type CheckDecision,
  type PushCheck,
  type RecordInstruction,
  type RecordState,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';

//region The kinds of run the plan decides for

/**
 The kind of run a check is being decided for.

 `push-main` is the only kind that writes records: the owner's decision of 2026-12-06 keeps each check's last passed
 commit in the push runs of `main` alone. `push-other` is a push to a branch that is not `main`, which the workflow does
 not start today and which the plan still answers for so a branch trigger added later cannot select nothing. `request` is
 a pull request or a merge group, whose range is cumulative against its base. `schedule` is the daily run, which starts the
 whole Linux profile and the other systems' jobs only where something they read changed since the daily run before it. `dispatch` is a manual run, which
 starts everything.
 */
export type RunKind = 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';

/**
 What the plan knows about one check when it decides: the store's answer, and what the check reads out of the range the
 store's answer anchors.

 `coverage` is absent exactly when no range could be anchored, which is what a check with no record looks like before its
 first pass.
 */
export type CheckEvidence = {
  /**
   What the record store answered for this check.
   */
  readonly record: RecordState;
  /**
   What the check reads out of its range, when a range could be anchored.
   */
  readonly coverage?: CheckCoverage;
};

//endregion The kinds of run the plan decides for

//region The words a reason line is built from

/**
 How many characters of a commit a reason line names.

 A reason line is read in a run's log beside a link to the commit, so the short form names it without filling the line.
 */
const SHORT_COMMIT_LENGTH = 7;

/**
 The one sentence a check on macOS or Windows carries when the run that decided for it was not the daily run.

 The owner's answer of 2026-12-06 is "Include other OSes only where relevant.", read as: the daily run starts such a job
 when something it reads changed since the daily run before it, and skips it otherwise.
 */
const OTHER_SYSTEM_REASON = 'macOS and Windows jobs run on the daily schedule only';

/**
 A commit as a reason line names it.

 @param commit - a full commit identifier

 @returns the identifier's short form

 @example
 ```ts
 shortCommitOf('0123456789abcdef0123456789abcdef01234567'); // '0123456'
 ```
 */
function shortCommitOf(commit: string,): string {
  return commit.slice(
    0,
    SHORT_COMMIT_LENGTH,
  );
}

/**
 The paths a reason line names, with a count of the rest.

 @param coverage - what the check reads out of its range

 @returns the first few paths, then how many more there are

 @example
 ```ts
 changedNameOf({ start: '', matched: ['a.ts', 'b.ts'], changeCount: 9 }); // 'a.ts, b.ts and 7 more'
 ```
 */
function changedNameOf(coverage: CheckCoverage,): string {
  /**
   How many changed paths the reason line does not name.
   */
  const rest = coverage.changeCount
    - coverage.matched
      .length;
  return rest > 0
    ? `${coverage.matched
      .join(', ',)} and ${String(rest,)} more`
    : coverage.matched
      .join(', ',);
}

/**
 What a check's answer is recorded as, given the kind of run and whether the check runs.

 A run that does not write records leaves the store alone. A run that writes them records a check that passed, or a check
 that was not needed at all, and records nothing about a check it decided to run and whose result is still unknown.

 @param kind - the kind of run

 @param run - whether the check runs

 @returns what the check's record step must do

 @example
 ```ts
 recordInstructionOf({ kind: 'push-main', run: true }); // 'on-success'
 ```
 */
export function recordInstructionOf({
  kind,
  run,
}: {
  readonly kind: RunKind;
  readonly run: boolean;
},): RecordInstruction {
  if (kind !== 'push-main') return 'never';
  return run ? 'on-success' : 'always';
}

//endregion The words a reason line is built from

//region The rule

/**
 One check's answer, from the kind of run and what the plan knows about it.

 @param check - the check being decided

 @param kind - the kind of run

 @param evidence - the store's answer and the check's own range

 @returns whether the check runs, where its range starts, why, what its record step does, and whether its unreadable
 record must fail the run

 @example
 ```ts
 decideCheck({ check, kind: 'push-main', evidence });
 ```
 */
export function decideCheck({
  check,
  kind,
  evidence,
}: {
  readonly check: PushCheck;
  readonly kind: RunKind;
  readonly evidence: CheckEvidence;
},): CheckDecision {
  /**
   The answer being built, which every branch below fills in the same five words of.
   */
  const answer: CheckDecision = {
    id: check.id,
    run: false,
    start: evidence.coverage === undefined ? WHOLE_TREE_START : evidence.coverage
      .start,
    reason: '',
    record: recordInstructionOf({
      kind,
      run: false,
    },),
    fail: false,
  };

  if (kind === 'dispatch') {
    return {
      ...answer,
      run: true,
      start: WHOLE_TREE_START,
      reason: 'a manual dispatch runs every check',
    };
  }

  if (check.nightly === true) {
    if (kind === 'schedule') return decideNightlyCheckOnSchedule({
      evidence,
      answer,
    },);
    return {
      ...answer,
      record: 'never',
      reason: 'it runs at night, and in a manual run that names it',
    };
  }

  if (kind === 'schedule') {
    if (check.platform === 'linux') {
      return {
        ...answer,
        run: true,
        start: WHOLE_TREE_START,
        reason: 'the daily run starts the whole Linux profile',
      };
    }
    return decideOtherSystemOnSchedule({
      evidence,
      answer,
    },);
  }

  if (check.platform !== 'linux') {
    return decideOtherSystemOnPush({
      kind,
      evidence,
      answer,
    },);
  }

  if (kind === 'request') return decideRequestCheck({
    check,
    evidence,
    answer,
  },);

  return decidePushCheck({
    check,
    kind,
    evidence,
    answer,
  },);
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
function decideNightlyCheckOnSchedule({
  evidence,
  answer,
}: {
  readonly evidence: CheckEvidence;
  readonly answer: CheckDecision;
},): CheckDecision {
  if (evidence.record.kind === 'unreadable') {
    return {
      ...answer,
      fail: true,
      record: 'never',
      reason: `its last passed commit could not be read, so the daily run must not start it blind: ${evidence.record.message}`,
    };
  }
  if (evidence.record.kind === 'absent') {
    return {
      ...answer,
      run: true,
      start: WHOLE_TREE_START,
      record: 'on-success',
      reason: 'no record of a passed run, so the daily run reads the whole tree',
    };
  }
  if (evidence.coverage === undefined) {
    return {
      ...answer,
      run: true,
      start: evidence.record.commit,
      record: 'on-success',
      reason: 'no range could be anchored, so the daily run reads the whole tree',
    };
  }
  if (evidence.coverage.changeCount === 0) {
    return {
      ...answer,
      start: evidence.record.commit,
      record: 'always',
      reason: `nothing it reads changed since the last green night, at ${shortCommitOf(evidence.record.commit,)}`,
    };
  }
  return {
    ...answer,
    run: true,
    start: evidence.record.commit,
    record: 'on-success',
    reason: `reads ${changedNameOf(evidence.coverage,)} since the last green night, at ${shortCommitOf(evidence.record.commit,)}`,
  };
}

/**
 One check of a pull request or merge group.

 @param check - the check being decided

 @param evidence - the store's answer and the check's cumulative comparison against the base

 @param answer - the answer being built

 @returns the check's answer

 @example
 ```ts
 decideRequestCheck({ check, evidence, answer });
 ```
 */
function decideRequestCheck({
  check,
  evidence,
  answer,
}: {
  readonly check: PushCheck;
  readonly evidence: CheckEvidence;
  readonly answer: CheckDecision;
},): CheckDecision {
  if (evidence.coverage === undefined) {
    return {
      ...answer,
      run: true,
      start: WHOLE_TREE_START,
      reason: 'no comparison base was usable, so the check reads the whole tree',
    };
  }
  /**
   The merge base as a reason line names it.
   */
  const against = `against the merge base ${shortCommitOf(evidence.coverage
    .start,)}`;
  if ((!check.alwaysRun) && (evidence.coverage
    .changeCount
    === 0)) {
    return {
      ...answer,
      reason: `nothing it reads changed ${against}`,
    };
  }
  return {
    ...answer,
    run: true,
    reason: check.alwaysRun
      ? `it runs on every run and reads every tracked file, compared ${against}`
      : `reads ${changedNameOf(evidence.coverage,)} ${against}`,
  };
}

/**
 One Linux check on a push.

 @param check - the check being decided

 @param kind - the kind of push

 @param evidence - the store's answer and the check's own range

 @param answer - the answer being built

 @returns the check's answer

 @example
 ```ts
 decidePushCheck({ check, kind: 'push-main', evidence, answer });
 ```
 */
function decidePushCheck({
  check,
  kind,
  evidence,
  answer,
}: {
  readonly check: PushCheck;
  readonly kind: RunKind;
  readonly evidence: CheckEvidence;
  readonly answer: CheckDecision;
},): CheckDecision {
  /**
   What this check's record step does when the check runs, which every branch that runs it repeats.
   */
  const whenRunning = recordInstructionOf({
    kind,
    run: true,
  },);

  if ((kind === 'push-main') && (evidence.record
    .kind
    === 'unreadable')) {
    if (check.tier === 'heavy') {
      return {
        ...answer,
        fail: true,
        record: 'never',
        reason: `its last passed commit could not be read, so it must not run blind: ${evidence.record
          .message}`,
      };
    }
    return {
      ...answer,
      run: true,
      start: WHOLE_TREE_START,
      record: whenRunning,
      reason: `its last passed commit could not be read, so it reads the whole tree: ${evidence.record
        .message}`,
    };
  }

  if (evidence.coverage === undefined) {
    return {
      ...answer,
      run: true,
      start: WHOLE_TREE_START,
      record: whenRunning,
      reason: 'no record of a passed run, so the check reads the whole tree',
    };
  }

  if (check.alwaysRun) {
    return {
      ...answer,
      run: true,
      record: whenRunning,
      reason: `it runs on every push and reads every tracked file; range starts at ${shortCommitOf(evidence.coverage
        .start,)}`,
    };
  }

  if (evidence.coverage
    .changeCount
    === 0) {
    return {
      ...answer,
      reason: `nothing it reads changed since ${shortCommitOf(evidence.coverage
        .start,)}`,
    };
  }

  return {
    ...answer,
    run: true,
    record: whenRunning,
    reason: `reads ${changedNameOf(evidence.coverage,)} since ${shortCommitOf(evidence.coverage
      .start,)}`,
  };
}

/**
 One check on macOS or Windows, for a run that is not the daily one.

 Such a check is deferred rather than skipped: when something it reads changed, nothing is recorded for it, so the daily
 run still finds the older anchor and starts it. When nothing it reads changed, the check is recorded as not needed,
 which is what lets a later daily run skip it.

 @param kind - the kind of run

 @param evidence - the store's answer and the check's own range

 @param answer - the answer being built

 @returns the check's answer

 @example
 ```ts
 decideOtherSystemOnPush({ kind: 'push-main', evidence, answer });
 ```
 */
function decideOtherSystemOnPush({
  kind,
  evidence,
  answer,
}: {
  readonly kind: RunKind;
  readonly evidence: CheckEvidence;
  readonly answer: CheckDecision;
},): CheckDecision {
  if ((kind === 'push-main') && (evidence.record
    .kind
    === 'unreadable')) {
    return {
      ...answer,
      fail: true,
      record: 'never',
      reason: `its last passed commit could not be read, so the daily run must not start it blind: ${evidence.record
        .message}`,
    };
  }
  if ((evidence.coverage !== undefined) && (evidence.coverage
    .changeCount
    === 0)) {
    return {
      ...answer,
      record: recordInstructionOf({
        kind,
        run: false,
      },),
      reason: `${OTHER_SYSTEM_REASON}, and nothing it reads changed since ${shortCommitOf(evidence.coverage
        .start,)}`,
    };
  }
  if (evidence.coverage !== undefined) {
    return {
      ...answer,
      record: 'never',
      reason: `${OTHER_SYSTEM_REASON}, and the daily run starts it for ${changedNameOf(evidence.coverage,)}`,
    };
  }
  return {
    ...answer,
    reason: `${OTHER_SYSTEM_REASON}, which compares with the daily run before it`,
  };
}

/**
 One check on macOS or Windows, for the daily run.

 @param evidence - the store's answer and the check's own range

 @param answer - the answer being built

 @returns the check's answer

 @example
 ```ts
 decideOtherSystemOnSchedule({ evidence, answer });
 ```
 */
function decideOtherSystemOnSchedule({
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
      reason: `its last passed commit could not be read, so the daily run must not start it blind: ${evidence.record
        .message}`,
    };
  }
  if (evidence.coverage === undefined) {
    return {
      ...answer,
      run: true,
      start: WHOLE_TREE_START,
      reason: 'no earlier daily run to compare with, so the daily run reads the whole tree',
    };
  }
  if (evidence.coverage
    .changeCount
    === 0) {
    return {
      ...answer,
      reason: `nothing it reads changed since the last daily run, at ${shortCommitOf(evidence.coverage
        .start,)}`,
    };
  }
  return {
    ...answer,
    run: true,
    reason: `reads ${changedNameOf(evidence.coverage,)} since the last daily run, at ${shortCommitOf(evidence.coverage
      .start,)}`,
  };
}

//endregion The rule
