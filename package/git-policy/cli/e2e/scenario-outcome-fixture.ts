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
   Commit the scenario asked the amend to replace.
   */
  requestedBase: string;
  /**
   Base commit the amend recorded at invocation as `HEAD`.
   */
  observedBase: string;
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
  /**
   Landed bytes of each selected path, with whether they equal the bytes the amend captured.
   */
  selectedPathBytes: readonly Readonly<{
    path: string;
    matchesCaptured: boolean
  }>[];
}>;

/**
 Verdict on one observed amend landing and the detail a person reads when it fails.
 */
export type AmendLandingVerdict = Readonly<{
  /**
   Whether the landing satisfies the specification.
   */
  holds: boolean;
  /**
   What failed, empty when the landing holds.
   */
  detail: string
}>;

/**
 Whether two path lists name the same paths, without regard to order.

 @param left - first path list

 @param right - second path list

 @returns whether both lists hold the same paths once each
 */
function samePaths({
  left,
  right,
}: Readonly<{
  left: readonly string[];
  right: readonly string[];
}>,): boolean {
  /**
   Distinct sorted paths of the first list.
   */
  const first = [...new Set(left,),].toSorted();
  /**
   Distinct sorted paths of the second list.
   */
  const second = [...new Set(right,),].toSorted();
  return (first.length === second.length)
    && first.every(function sameAt(
      path,
      index,
    ) {
      return path === second[index];
    },);
}

/**
 Whether a landed amend replaced its requested base, or sits on a branch that moved past it.

 @param facts - observed parent, change and path facts of the landing

 @returns verdict and diagnostic detail

 @example
 ```ts
 amendLandingVerdict(facts);
 ```
 */
export function amendLandingVerdict(facts: AmendLandingFacts,): AmendLandingVerdict {
  /**
   Facts unpacked from the landing.
   */
  const {
    requestedBase,
    observedBase,
    requestedBaseParents,
    observedParents,
    selectedPaths,
    changedAgainstParent,
    changedAgainstRequestedBase,
    requestedBaseIsAncestorOfParent,
    selectedPathBytes,
  } = facts;
  /**
   Distinct problems in the observed landing, in check order.
   */
  const problems: string[] = [];
  /**
   First observed parent, absent for a root commit or no landing.
   */
  const [observedParent] = observedParents;
  /**
   Whether the landed commit took exactly the requested base's parents, as an in-place amend does.
   */
  const replaced = (observedParents.length === requestedBaseParents.length)
    && requestedBaseParents.every(function sameParent(
      parent,
      index,
    ) {
      return observedParents[index] === parent;
    },);
  /**
   Whether the landed commit sits on the branch as it moved past the requested base.
   */
  if (observedBase !== requestedBase) {
    problems.push(`amend named base ${observedBase} at invocation, expected requested base ${requestedBase}`,);
  }
  /**
   Whether the landed commit sits on the branch as it moved past the requested base.
   */
  const moved = (observedParents.length === 1)
    && requestedBaseIsAncestorOfParent
    && (observedParent !== undefined)
    && (observedParent !== requestedBase);
  if ((!replaced) && (!moved)) {
    problems.push(
      `amend landed on parent ${observedParents.join(' ') || 'none'}, expected ${requestedBaseParents.join(' ') || 'none'} or a commit after requested base ${requestedBase}`,
    );
  }
  /**
   Whether the landing is judged as a new commit on a branch that moved.
   */
  const movedLanding = (moved) && (!replaced);
  /**
   Paths the landed commit changes against the base its landing kind requires.
   */
  const changed = movedLanding ? changedAgainstParent : changedAgainstRequestedBase;
  if (!samePaths({
    left: changed,
    right: selectedPaths,
  },)) {
    problems.push(
      `amend changed ${changed.join(', ') || 'no paths'} against ${movedLanding ? 'its parent' : 'the requested base'}, selected only ${selectedPaths.join(', ') || 'no paths'}`,
    );
  }
  /**
   Selected paths whose landed bytes are not the captured bytes.
   */
  const wrongBytes = selectedPathBytes
    .filter(function otherBytes(path,) {
      return (!path.matchesCaptured) || (!selectedPaths.includes(path.path,));
    },)
    .map(function pathName(path,) {
      return path.path;
    },);
  /**
   Selected paths the landed commit never observed.
   */
  const unobserved = selectedPaths
    .filter(function missing(path,) {
      return !selectedPathBytes
        .some(function samePath(entry,) {
          return entry.path === path;
        },);
    },);
  /**
   Distinct paths with wrong or unobserved landed bytes.
   */
  const wrong = [
    ...wrongBytes,
    ...unobserved,
  ];
  for (const path of new Set(wrong,)) {
    problems.push(`amend holds bytes other than its captured bytes for ${path}`,);
  }
  return problems.length === 0
    ? {
      holds: true,
      detail: '',
    }
    : {
      holds: false,
      detail: problems.join('; ',),
    };
}

//endregion Amend landing
