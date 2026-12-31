/**
 Which checks the check chooser sends to Namespace machines for a run: the smallest set whose move ends the whole run at
 least twelve minutes sooner.

 The run ends with its last check. A check whose machine is fixed counts with the time it ends, and a check the check
 chooser may move carries the time it would end on Namespace machines. Moving checks that end before the run's last
 check changes nothing, so they stay on GitHub's machines, where they cost no minutes of the monthly plan.

 @module
 */

import { SAVING_THAT_PAYS_MILLISECONDS, } from './ci-push-checks-where-the-rust-jobs-run.ts';

/**
 One selected check's end on both machines.

 `namespaceEndMilliseconds` is absent for a check whose machine is fixed.
 */
export type CheckEndOnMachines = {
  /**
   The check's id.
   */
  readonly id: string;
  /**
   When the check ends on GitHub's machines, or on its fixed machine, longest shard and setup included.
   */
  readonly githubEndMilliseconds: number;
  /**
   When the check would end on Namespace machines, longest leg and setup included, or absent when it may not move.
   */
  readonly namespaceEndMilliseconds?: number;
  /**
   Whether the check has an item known, or seen, not to end inside its task's limit on a GitHub machine, which sends it
   to Namespace machines whatever the run's saving.
   */
  readonly overTaskLimit?: boolean;
};

/**
 The plan's answer for one run.

 @example
 ```ts
 whichChecksTakeNamespace({ checks: [{ id: 'one', githubEndMilliseconds: 3_000_000, namespaceEndMilliseconds: 1_000_000 }] });
 ```
 */
export type NamespaceChoice = {
  /**
   The checks that take Namespace machines, in the order the check chooser lists them.
   */
  readonly moved: readonly string[];
  /**
   When the run ends with every check on GitHub's machines.
   */
  readonly githubEndMilliseconds: number;
  /**
   When the run ends with the moved checks on Namespace machines and every other check where it was.
   */
  readonly namespaceEndMilliseconds: number;
};

/**
 When one check ends under the move set so far.

 @param check - the check

 @param moved - the checks moved to Namespace machines so far

 @returns its end in milliseconds
 */
function endOfCheck({
  check,
  moved,
}: {
  readonly check: CheckEndOnMachines;
  readonly moved: ReadonlySet<string>;
},): number {
  if (moved.has(check.id,) && (check.namespaceEndMilliseconds !== undefined)) return check.namespaceEndMilliseconds;
  return check.githubEndMilliseconds;
}

/**
 When the run ends under the move set so far.

 @param checks - every selected check

 @param moved - the checks moved to Namespace machines so far

 @returns the latest check end in milliseconds
 */
function runEndOf({
  checks,
  moved,
}: {
  readonly checks: readonly CheckEndOnMachines[];
  readonly moved: ReadonlySet<string>;
},): number {
  /**
   The latest end seen so far.
   */
  let latest = 0;
  for (const check of checks) {
    /**
     This check's end under the move set.
     */
    const end = endOfCheck({
      check,
      moved,
    },);
    if (end > latest) latest = end;
  }
  return latest;
}

/**
 The checks ending at the run's current end.

 @param checks - every selected check

 @param moved - the checks moved to Namespace machines so far

 @param endMilliseconds - the run's current end

 @returns the checks ending there
 */
function lastChecksOf({
  checks,
  moved,
  endMilliseconds,
}: {
  readonly checks: readonly CheckEndOnMachines[];
  readonly moved: ReadonlySet<string>;
  readonly endMilliseconds: number;
},): readonly CheckEndOnMachines[] {
  return checks.filter(function endsLast(check: CheckEndOnMachines,): boolean {
    return endOfCheck({
      check,
      moved,
    },) === endMilliseconds;
  },);
}

/**
 Whether every check ending last can still move to a Namespace machine.

 @param last - the checks ending last

 @param moved - the checks moved to Namespace machines so far

 @returns whether each one can move
 */
function allCanMoveOf({
  last,
  moved,
}: {
  readonly last: readonly CheckEndOnMachines[];
  readonly moved: ReadonlySet<string>;
},): boolean {
  return last.every(function canMove(check: CheckEndOnMachines,): boolean {
    return (!moved.has(check.id,)) && (check.namespaceEndMilliseconds !== undefined);
  },);
}

/**
 Which checks take Namespace machines so the whole run ends at least the saving sooner.

 The checks ending last are asked about first. Moving none of them, or moving one that a fixed check or another check
 ending there still holds behind, lowers the run's end by nothing, so that set moves only when every check ending last is
 movable. After a move the question is asked again for the checks that now end last, until no move can lower the end.
 The moves up to the first end that is the saving sooner are taken; further ones only when the run then ends the saving
 sooner once more. A set that never reaches the saving moves nothing.

 @param checks - every check the check chooser selected, with its end on GitHub's machines and, when it may move, on
 Namespace

 @param savingMilliseconds - how much sooner the whole run must end

 @returns the moved checks and the run's end on GitHub's machines and with those checks moved

 @example
 ```ts
 whichChecksTakeNamespace({
   checks: [
     { id: 'long', githubEndMilliseconds: 1_800_000, namespaceEndMilliseconds: 600_000 },
     { id: 'short', githubEndMilliseconds: 300_000, namespaceEndMilliseconds: 100_000 },
   ],
 }).moved; // ['long']
 ```
 */
export function whichChecksTakeNamespace({
  checks,
  savingMilliseconds = SAVING_THAT_PAYS_MILLISECONDS,
}: {
  readonly checks: readonly CheckEndOnMachines[];
  readonly savingMilliseconds?: number;
},): NamespaceChoice {
  /**
   When the run ends with every check on GitHub's machines.
   */
  const githubEndMilliseconds = runEndOf({
    checks,
    moved: new Set<string>(),
  },);
  /**
   The checks whose item cannot end inside its task's limit on GitHub, so they move whatever the twelve minutes say.
   */
  const required = new Set(checks
    .filter(function cannotStayOnGithub(check: CheckEndOnMachines,): boolean {
      return (check.overTaskLimit === true) && (check.namespaceEndMilliseconds !== undefined);
    },)
    .map(function idOf(check: CheckEndOnMachines,): string {
      return check.id;
    },));
  /**
   The checks moved so far and the run's end under them.
   */
  const state = {
    moved: new Set(required),
    endMilliseconds: runEndOf({
      checks,
      moved: required,
    },),
  };
  /**
   The last move that paid: the required checks at first.
   */
  const paid = {
    moved: new Set(required),
    endMilliseconds: state.endMilliseconds,
  };
  // Every round moves at least one check more, so there are never more rounds than checks.
  for (;;) {
    /**
     The checks ending at the run's current end.
     */
    const last = lastChecksOf({
      checks,
      moved: state.moved,
      endMilliseconds: state.endMilliseconds,
    },);
    if ((last.length === 0)
      || (!allCanMoveOf({
        last,
        moved: state.moved,
      },))) break;
    for (const check of last) state.moved
      .add(check.id,);
    /**
     When the run ends after this round of moves.
     */
    const nextEnd = runEndOf({
      checks,
      moved: state.moved,
    },);
    if (nextEnd >= state.endMilliseconds) break;
    state.endMilliseconds = nextEnd;
    if ((paid.endMilliseconds - nextEnd) >= savingMilliseconds) {
      paid.moved = new Set(state.moved,);
      paid.endMilliseconds = nextEnd;
    }
  }
  return {
    moved: checks.filter(function isMoved(check: CheckEndOnMachines,): boolean {
      return paid.moved
        .has(check.id,);
    },)
      .map(function idOf(check: CheckEndOnMachines,): string {
        return check.id;
      },),
    githubEndMilliseconds,
    namespaceEndMilliseconds: paid.endMilliseconds,
  };
}
