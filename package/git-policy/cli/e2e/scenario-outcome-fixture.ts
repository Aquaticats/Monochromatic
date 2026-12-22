/**
 Outcomes of a commit attempt that the accepted design allows besides landing, told apart by their exit code and message.

 @module
 */

import type { AttemptRecord, } from './ledger-fixture.ts';

/**
 Whether an attempt ended because the branch kept moving while it was prepared:
 exit 1 and the plain message of the bounded retry (`SPEC.md` "Retry after a moved branch"), with nothing landed.

 @param attempt - finished attempt

 @returns whether the attempt ended after the service's bounded retries

 @example
 ```ts
 isBranchKeptChanging(attempt);
 ```
 */
export function isBranchKeptChanging(attempt: Pick<AttemptRecord, 'outcome'>,): boolean {
  return (attempt.outcome
    .exitCode
    === 1)
    && attempt.outcome
      .stderr
      .includes(' times while this commit was being prepared, so it was not made.',);
}

/**
 Whether an attempt ended because `git gc --prune=now` removed the content it had prepared before the service landed it:
 exit 1 and the plain message that names the prune, which Git's documentation warns about for a repository other
 processes write to.

 @param attempt - finished attempt

 @returns whether the attempt ended because its content was pruned

 @example
 ```ts
 isPrunedBeforeLanding(attempt);
 ```
 */
export function isPrunedBeforeLanding(attempt: Pick<AttemptRecord, 'outcome'>,): boolean {
  return (attempt.outcome
    .exitCode
    === 1)
    && attempt.outcome
      .stderr
      .includes('were removed from the repository while the commit was being made, so it was not made.',);
}

//region Amend landing

/**
 Facts an amend landing is judged on.
 */
export type AmendLandingFacts = Readonly<{
  /**
   Commit `HEAD` named when the amend was invoked, which an amend that stays in place replaces.
   */
  requestedBase: string;
  /**
   Parents of the requested base, empty for a root commit.
   */
  requestedBaseParents: readonly string[];
  /**
   Parents of the landed commit carrying the amend token.
   */
  observedParents: readonly string[];
  /**
   Paths the amend selected.
   */
  selectedPaths: readonly string[];
  /**
   Paths the landed commit changes against its observed parent.
   */
  changedAgainstParent: readonly string[];
  /**
   Paths the landed commit changes against the requested base.
   */
  changedAgainstRequestedBase: readonly string[];
  /**
   Whether the requested base is an ancestor of the observed parent.
   */
  requestedBaseIsAncestorOfParent: boolean;
}>;

/**
 Whether a landed amend replaced its requested base, or sits on a branch that moved past it.

 @param facts - observed parent, change and path facts of the landing

 @returns verdict and diagnostic detail

 @example
 ```ts
 amendLandingVerdict(facts);
 ```
 */
export function amendLandingVerdict({
  requestedBaseParents,
  observedParents,
}: AmendLandingFacts,): Readonly<{ holds: boolean; detail: string; }> {
  /**
   Whether the landed commit took exactly the requested base's parents, as a replacement does.
   */
  const replaced = (observedParents.length === requestedBaseParents.length)
    && requestedBaseParents.every(function sameParent(parent, index,) {
      return observedParents[index] === parent;
    },);
  return replaced
    ? { holds: true, detail: '', }
    : {
      holds: false,
      detail: `amend landed on parent ${observedParents.join(' ',)}, expected the requested base's parents`,
    };
}

//endregion Amend landing
