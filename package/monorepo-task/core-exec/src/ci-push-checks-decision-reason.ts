/**
 The words a check's reason line is built from, shared by the decision and the nightly decision.

 @module
 */

import type { CheckCoverage, } from './ci-push-checks-coverage.ts';

//region The words a reason line is built from

/**
 How many characters of a commit a reason line names.

 A reason line is read in a run's log beside a link to the commit, so the short form names it without filling the line.
 */
const SHORT_COMMIT_LENGTH = 7;

/**
 A commit as a reason line names it.

 @param commit - a full commit identifier

 @returns the identifier's short form

 @example
 ```ts
 shortCommitOf('0123456789abcdef0123456789abcdef01234567'); // '0123456'
 ```
 */
export function shortCommitOf(commit: string,): string {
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
export function changedNameOf(coverage: CheckCoverage,): string {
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

//endregion The words a reason line is built from
