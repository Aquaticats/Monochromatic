/**
 Which checks of a planned run take Namespace machines: the one answer made where every selected check is known, then
 handed to each shard matrix and written into the plan's log line.

 @module
 */

import type { CheckEnds, } from './ci-push-checks-check-ends-shared.ts';
import {
  closureRustEndsOf,
  rustLintEndsOf,
  rustTestsEndsOf,
} from './ci-push-checks-rust-check-ends.ts';
import {
  oxlintPackagesEndsOf,
  packageTestsEndsOf,
} from './ci-push-checks-typescript-check-ends.ts';
import {
  fixedJobEndsOf,
  type FixedJobCheck,
} from './ci-push-checks-fixed-job-ends.ts';
import type { PackagePlanner, } from './ci-push-checks-package-planner.ts';
import type {
  CheckDecision,
  PushCheck,
} from './ci-push-checks-types.ts';
import {
  whichChecksTakeNamespace,
  type CheckEndOnMachines,
} from './ci-push-checks-which-checks-take-namespace.ts';
import { takesNamespaceMachineForTheTypeScriptJobs, } from './ci-push-checks-where-the-typescript-jobs-run.ts';
import { NAMESPACE_RUNNER_PREFIX, } from './namespace-machine-setup-inputs.ts';

/**
 How many milliseconds one minute holds.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 A shard matrix whose answer waits until every selected check is known.
 */
export type PendingMatrix = {
  /**
   Where the check's decision stands in the plan's list.
   */
  readonly decisionIndex: number;
  /**
   The check's id.
   */
  readonly checkId: string;
  /**
   The function that writes the check's matrix from the answer.
   */
  readonly matrixOf: PackagePlanner['matrixOf'];
};

/**
 The plan's decisions with their matrices and the line its log says about the run's end.
 */
export type PlannedMachines = {
  /**
   Every check's decision, with each shard matrix filled in.
   */
  readonly decisions: readonly CheckDecision[];
  /**
   The plan's log line naming the run's end on GitHub's machines, with the moved checks, and what moved.
   */
  readonly log: string;
};

/**
 A selected check with its decision.
 */
type SelectedCheck = {
  readonly decision: CheckDecision;
  readonly check: PushCheck;
};

/**
 A time in seconds and minutes, for the plan's log line.

 @param milliseconds - the time

 @returns the text

 @example
 ```ts
 durationTextOf(1_200_000); // '1200.0 s (20.0 min)'
 ```
 */
function durationTextOf(milliseconds: number,): string {
  return `${(milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,)} s (${(milliseconds / MILLISECONDS_PER_MINUTE).toFixed(1,)} min)`;
}

/**
 The checks the plan may move from GitHub's machines to Namespace machines.
 */
const MOVABLE_CHECK_IDS: ReadonlySet<string> = new Set([
  'closure-rust',
  'oxlint-packages',
  'package-tests',
  'rust-lint',
  'rust-tests',
],);

/**
 When one movable check ends on both machines.

 @param id - the check's id

 @param packages - the plan's package list

 @param runnerName - the runner the plan runs on

 @returns the check's ends and assumptions
 */
function movableEndsOf({
  id,
  packages,
  runnerName,
}: {
  readonly id: string;
  readonly packages: string;
  readonly runnerName: string;
},): CheckEnds {
  /**
   Whether this run may send a Rust check to Namespace machines.
   */
  const canTakeNamespace = runnerName.startsWith(NAMESPACE_RUNNER_PREFIX,);
  if (id === 'rust-tests') return rustTestsEndsOf({
    packages,
    canTakeNamespace,
  },);
  if (id === 'rust-lint') return rustLintEndsOf({
    packages,
    canTakeNamespace,
  },);
  if (id === 'closure-rust') return closureRustEndsOf({
    packages,
    canTakeNamespace,
  },);
  if (id === 'package-tests') return packageTestsEndsOf({ packages, },);
  return oxlintPackagesEndsOf({ packages, },);
}

/**
 The expected times on both machines and where the record came from, for one movable check's log line.

 @param id - the check's id

 @param ends - the check's ends and sources

 @returns one line naming both ends and each source

 @example
 ```ts
 expectedLineOf({ id: 'rust-tests', ends });
 ```
 */
function expectedLineOf({
  id,
  ends,
}: {
  readonly id: string;
  readonly ends: CheckEnds;
},): readonly string[] {
  /**
   The GitHub end and, when the check may move, the Namespace end.
   */
  const endsText = `expected ${durationTextOf(ends.githubEndMilliseconds,)} on GitHub's machines${ends.namespaceEndMilliseconds === undefined ? '' : `, ${durationTextOf(ends.namespaceEndMilliseconds,)} on Namespace machines`}`;
  /**
   The check's source lines.
   */
  const { sources, } = ends;
  /**
   Where each selected item's record came from, or that it was assumed.
   */
  const sourcesText = sources.length === 0 ? 'source not recorded' : sources.join('; ',);
  return [`${id}: ${endsText}; ${sourcesText}`];
}

/**
 The selected checks that run, in the order the plan lists them.

 @param decisions - every check's decision

 @param checkById - every check by id

 @returns each running check with its decision
 */
function selectedChecksOf({
  decisions,
  checkById,
}: {
  readonly decisions: readonly CheckDecision[];
  readonly checkById: ReadonlyMap<string, PushCheck>;
},): readonly SelectedCheck[] {
  /**
   The running checks so far.
   */
  const selected: SelectedCheck[] = [];
  for (const decision of decisions) {
    /**
     The check this decision answers for, when the catalogue holds it.
     */
    const check = checkById.get(decision.id,);
    if ((!decision.run) || (check === undefined)) continue;
    selected.push({
      decision,
      check,
    },);
  }
  return selected;
}

/**
 Fill every pending shard matrix from the plan's one answer and write the line its log says about the run's end.

 @param decisions - each check's decision before its matrix is filled

 @param checks - every check the workflow runs

 @param pending - each package-by-package check's matrix function, with where its decision stands

 @param runnerName - the name of the runner the plan runs on

 @param machines - the machine choice a hand-started run asked for

 @param lintedFolders - the folders whose `BUILD` file declares an Oxlint task, when they were read

 @returns the decisions with matrices filled and the plan's log line

 @example
 ```ts
 await planMachinesOf({ decisions, checks, pending, runnerName: 'nsc-runner-1', machines: 'github' });
 ```
 */
export async function planMachinesOf({
  decisions,
  checks,
  pending,
  runnerName,
  machines,
  lintedFolders,
}: {
  readonly decisions: readonly CheckDecision[];
  readonly checks: readonly PushCheck[];
  readonly pending: readonly PendingMatrix[];
  readonly runnerName: string;
  readonly machines: string;
  readonly lintedFolders?: Iterable<string>;
},): Promise<PlannedMachines> {
  /**
   Every check by id.
   */
  const checkById = new Map(checks.map(function entryOf(check: PushCheck,): readonly [
    string,
    PushCheck
  ] {
    return [
      check.id,
      check,
    ];
  },),);
  /**
   The checks that run, in the order the plan lists them.
   */
  const selected = selectedChecksOf({
    decisions,
    checkById,
  },);
  /**
   When each movable check ends, by id.
   */
  const movableEnds = new Map<string, CheckEnds>();
  /**
   The selected checks whose machine is fixed.
   */
  const fixedEntries: FixedJobCheck[] = [];
  for (const entry of selected) {
    /**
     The check's decision.
     */
    const { decision, } = entry;
    /**
     The check itself.
     */
    const { check, } = entry;
    if (MOVABLE_CHECK_IDS.has(decision.id,)) {
      movableEnds.set(
        decision.id,
        movableEndsOf({
          id: decision.id,
          packages: decision.packages ?? '',
          runnerName,
        },),
      );
      continue;
    }
    fixedEntries.push({
      id: check.id,
      job: check.job,
      packages: decision.packages ?? '',
    },);
  }
  /**
   When each fixed job ends, by job id.
   */
  const fixedJobEnds = fixedJobEndsOf({ entries: fixedEntries, },);
  /**
   Each selected check's end on both machines, in plan order.
   */
  const endings: CheckEndOnMachines[] = [];
  /**
   The assumed times the plan names in its log line.
   */
  const assumptions = new Set<string>();
  /**
   The expected time and source of each selected movable check, for the plan's log line.
   */
  const expectedLines: string[] = [];
  for (const entry of selected) {
    /**
     The check's decision.
     */
    const { decision, } = entry;
    /**
     The check itself.
     */
    const { check, } = entry;
    if (MOVABLE_CHECK_IDS.has(decision.id,)) {
      /**
       The movable check's ends.
       */
      const ends = movableEnds.get(decision.id,);
      if (ends === undefined) continue;
      endings.push({
        id: decision.id,
        githubEndMilliseconds: ends.githubEndMilliseconds,
        ...(ends.namespaceEndMilliseconds === undefined ? {} : { namespaceEndMilliseconds: ends.namespaceEndMilliseconds, }),
        ...(ends.overTaskLimit === true ? { overTaskLimit: true, } : {}),
      },);
      for (const line of ends.assumptions) assumptions.add(line,);
      expectedLines.push(...expectedLineOf({
        id: decision.id,
        ends,
      },),);
      continue;
    }
    /**
     The fixed job's end.
     */
    const jobEnd = fixedJobEnds.get(check.job,);
    if (jobEnd === undefined) continue;
    endings.push({
      id: decision.id,
      githubEndMilliseconds: jobEnd.endMilliseconds,
    },);
  }
  for (const jobEnd of fixedJobEnds.values()) {
    for (const line of jobEnd.assumptions) assumptions.add(line,);
  }
  /**
   The plan's one answer about which checks take Namespace machines.
   */
  const choice = whichChecksTakeNamespace({ checks: endings, },);
  /**
   The checks that take Namespace machines.
   */
  const moved = new Set(choice.moved,);
  /**
   The decisions with each pending matrix filled in.
   */
  const next = [...decisions,];
  /**
   Each pending matrix filled from the one answer.
   */
  const filled = await Promise.all(pending.map(async function filledMatrix(entry: PendingMatrix,) {
    /**
     The decision whose matrix this fills.
     */
    const decision = next[entry.decisionIndex];
    if (decision === undefined) throw new Error(`no decision stands at ${String(entry.decisionIndex,)}`,);
    /**
     Whether this hand-started run asks the TypeScript checks for Namespace machines.
     */
    const forcedTypeScript = ((entry.checkId === 'package-tests') || (entry.checkId === 'oxlint-packages'))
      && takesNamespaceMachineForTheTypeScriptJobs({
        runnerName,
        machines,
      },);
    /**
     Whether this check takes Namespace machines.
     */
    const takesNamespaceMachine = moved.has(entry.checkId,) || forcedTypeScript;
    return {
      decisionIndex: entry.decisionIndex,
      matrix: await entry.matrixOf({
        packages: decision.packages ?? '',
        takesNamespaceMachine,
        ...(lintedFolders === undefined ? {} : { lintedFolders, }),
      },),
    };
  },),);
  for (const fill of filled) {
    /**
     The decision whose matrix this fills.
     */
    const decision = next[fill.decisionIndex];
    if (decision === undefined) continue;
    next[fill.decisionIndex] = {
      ...decision,
      matrix: fill.matrix,
    };
  }
  /**
   The checks that moved, as ids.
   */
  const movedIds = choice.moved;
  /**
   The checks that moved, as words in the plan's log line.
   */
  const movedText = movedIds.length === 0 ? 'none' : movedIds.join(' ',);
  /**
   The expected times and sources of every selected movable check, as words in the plan's log line.
   */
  const expectedText = expectedLines.length === 0 ? '' : `; expected: ${expectedLines.join('; ',)}`;
  /**
   The assumed times, as words in the plan's log line.
   */
  const assumedText = assumptions.size === 0 ? '' : `; assumed: ${[...assumptions,].join('; ',)}`;
  /**
   The plan's log line about the run's end and what moved.
   */
  const log = `run end: ${durationTextOf(choice.githubEndMilliseconds,)} on GitHub's machines, ${durationTextOf(choice.namespaceEndMilliseconds,)} with the moved checks; moved: ${movedText}${expectedText}${assumedText}`;
  return {
    decisions: next,
    log,
  };
}
