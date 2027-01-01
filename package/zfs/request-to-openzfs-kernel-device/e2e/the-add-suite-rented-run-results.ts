// Reading the rented archive's plan and forming each plan share's log part and coverage problems.

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  PULLED_LIST_JSON,
} from './moving-the-fetched-add-tests-files.ts';
import type {
  ArchiveOutcome,
  GuestShare,
  GuestShareResult,
} from './one-add-suite-guest-share.ts';
import {
  addSuitePlanOf,
  type AddSuitePlan,
} from './the-add-suite-share-plan.ts';
import {
  addSuiteCoverageProblemsOf,
} from './the-add-suite-ran-name-coverage.ts';
import {
  resultNamesOfLog,
} from './the-add-suite-result-rows.ts';
import {
  suiteOnlySelectsLibraryProgram,
  suiteOnlySelectsPresentProgram,
} from './the-add-suite-selected-modules.ts';
import type {
  AddSuitePartLog,
} from './the-add-suite-split-across-guests.ts';

//region Constants

/**
 The empty plan an archive failure leaves, so no share runs and no test is expected.
 */
const EMPTY_ADD_SUITE_PLAN: AddSuitePlan = {
  shareCount: 0,
  accountSelected: false,
  testNames: [],
  names: [],
  wholeNames: [],
  matrix: [],
  shares: [],
};

//endregion Constants

//region The rented plan

/**
 Read the archive's list and make the plan the workflow makes for the same words.

 @param outcome - what the archive build answered

 @param buildDirectory - folder the archive list was written into

 @param suiteOnly - the narrowing word, empty for the whole suite

 @param includeJoined - whether joined modules outside the add family run

 @returns the plan, empty when the archive failed

 @example
 ```ts
 await rentedPlanOfArchive({ outcome, buildDirectory, suiteOnly: '', includeJoined: false });
 ```
 */
export async function rentedPlanOfArchive({
  outcome,
  buildDirectory,
  suiteOnly,
  includeJoined,
}: {
  readonly outcome: ArchiveOutcome;
  readonly buildDirectory: string;
  readonly suiteOnly: string;
  readonly includeJoined: boolean;
},): Promise<AddSuitePlan> {
  if (!outcome.ok)
    return EMPTY_ADD_SUITE_PLAN;
  /**
   The rented machine's own test list.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      PULLED_LIST_JSON,
    ),
    'utf8',
  );
  return addSuitePlanOf({
    listJson,
    includeJoined,
    includePresentProgram: suiteOnlySelectsPresentProgram(suiteOnly,),
    includeLibraryProgram: suiteOnlySelectsLibraryProgram(suiteOnly,),
    ...((suiteOnly === '') ? {} : { suiteOnly, }),
  },);
}

//endregion The rented plan

//region The shares' log parts and coverage

/**
 Form each plan share's log part from its guest result, naming what kept a share from returning a log.

 @param shares - every share of the plan

 @param results - each share's result, in plan order

 @returns one log part per share

 @example
 ```ts
 partsOfRentedShares({ shares, results });
 ```
 */
export function partsOfRentedShares({
  shares,
  results,
}: {
  readonly shares: readonly GuestShare[];
  readonly results: readonly GuestShareResult[];
},): readonly AddSuitePartLog[] {
  return shares.map(function partOf(
    share: GuestShare,
    index: number,
  ): AddSuitePartLog {
    /**
     This share's result, when its guest returned one.
     */
    const result = results[index];
    if (share.accountOnly) {
      return {
        label: `${share.module} (share-${String(share.index,)})`,
        assignedNames: share.names,
        ...((result?.accountText === undefined)
          ? { failureReason: result?.log
            .failureReason
            ?? 'the guest carrying the account arm returned no account log', }
          : { text: result.accountText, }),
      };
    }
    /**
     This share's log, absent when its attempts returned none.
     */
    const log = result?.log;
    return {
      label: `${share.module} (share-${String(share.index,)})`,
      assignedNames: share.names,
      ...((log?.text === undefined)
        ? { failureReason: log?.failureReason ?? 'no log came back', }
        : { text: log.text, }),
      ...((log?.cutOff === true) ? { cutOff: true, } : {}),
    };
  },);
}

/**
 Compare the result rows in every share log with the plan's tests and repeat count.

 @param plan - the plan this run made

 @param parts - every share's log part

 @param suiteRepeats - how many result rows each selected test must have

 @returns one problem per missing, repeated or unknown test name

 @example
 ```ts
 coverageProblemsOfRentedRun({ plan, parts, suiteRepeats: 1 });
 ```
 */
export function coverageProblemsOfRentedRun({
  plan,
  parts,
  suiteRepeats,
}: {
  readonly plan: AddSuitePlan;
  readonly parts: readonly AddSuitePartLog[];
  readonly suiteRepeats: number;
},): readonly string[] {
  /**
   Every test name a result row in the share logs named, in log order.
   */
  const ranNames: string[] = parts.flatMap(function namesOfPart(part: AddSuitePartLog,): readonly string[] {
    return (part.text === undefined) ? [] : resultNamesOfLog(part.text,);
  },);
  return addSuiteCoverageProblemsOf({
    expectedNames: plan.names,
    ranNames,
    expectedRuns: suiteRepeats,
  },);
}

//endregion The shares' log parts and coverage
