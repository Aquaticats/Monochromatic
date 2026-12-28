// Dividing the measured add-suite tests into GitHub job shares and naming one share's tests.

import {
  asAccount,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  addSuiteTestNamesFromListJson,
} from './reading-the-add-suite-test-names-from-a-list.ts';
import {
  narrowAddSuiteTests,
} from './the-add-suite-narrowing.ts';
import {
  partitionAddSuiteTests,
  weightOfTest,
} from './the-add-suite-split-across-guests.ts';

//region Constants

/**
 The full nextest name of the delegated account arm, which runs in its own share.
 */
export const ACCOUNT_TEST_NAME: string = `zfs_add_guest::${asAccount}`;

/**
 A small number below any floating-point difference of equal ratios.
 */
const RATIO_EPSILON = 1e-9;

//endregion Constants

//region The share plan

/**
 One share of the GitHub job matrix.
 */
export type AddSuiteShareEntry = {
  readonly index: number;
};

/**
 The plan of one local suite run: how many test shares, whether the account share runs, and the matrix.
 */
export type AddSuitePlan = {
  readonly shareCount: number;
  readonly accountSelected: boolean;
  readonly testNames: readonly string[];
  readonly names: readonly string[];
  readonly wholeNames: readonly string[];
  readonly matrix: readonly AddSuiteShareEntry[];
};

/**
 How many test shares measured times ask for: the total measured seconds divided by the slowest measured test.

 @param testNames - the non-account tests selected for this run

 @returns at least one share, or zero when no test is selected

 @example
 ```ts
 addSuiteShareCountOf(['zfs_add_guest::a_test']);
 ```
 */
export function addSuiteShareCountOf(testNames: readonly string[],): number {
  if (testNames.length === 0)
    return 0;
  let total = 0;
  let longest = 0;
  for (const name of testNames) {
    const seconds = weightOfTest(name,);
    total += seconds;
    if (seconds > longest)
      longest = seconds;
  }
  if (longest <= 0)
    return 1;
  return Math.max(
    1,
    Math.ceil((total / longest) - RATIO_EPSILON,),
  );
}

/**
 Read the archive's list and make this run's plan.

 @param listJson - the `cargo nextest list --message-format json` text
 *
 @param suiteOnly - an optional word narrowing the selected test names

 @returns the selected names, whole names, share count and job matrix

 @example
 ```ts
 addSuitePlanOf({ listJson });
 ```
 */
export function addSuitePlanOf({
  listJson,
  suiteOnly,
}: {
  readonly listJson: string;
  readonly suiteOnly?: string;
},): AddSuitePlan {
  const wholeNames = addSuiteTestNamesFromListJson(listJson,);
  const names = narrowAddSuiteTests({
    allNames: wholeNames,
    ...((suiteOnly === undefined) ? {} : { only: suiteOnly, }),
  },);
  const accountSelected = names.includes(ACCOUNT_TEST_NAME,);
  const testNames = names.filter(function notAccount(name: string,): boolean {
    return name !== ACCOUNT_TEST_NAME;
  },);
  const shareCount = addSuiteShareCountOf(testNames,);
  const matrix: AddSuiteShareEntry[] = Array.from(
    { length: shareCount, },
    function oneShare(
      _unused: unknown,
      index: number,
    ): AddSuiteShareEntry {
      return { index, };
    },
  );
  if (accountSelected)
    matrix.push({ index: shareCount, },);
  return {
    shareCount,
    accountSelected,
    testNames,
    names,
    wholeNames,
    matrix,
  };
}

/**
 The tests assigned to one matrix share index.

 @param testNames - non-account tests
 *
 @param shareIndex - the matrix index; the account share has index equal to the share count
 *
 @param accountSelected - whether the account share exists in this plan

 @returns the assigned test names, or none for the account share

 @throws Error when the index names no share of this plan
 */
export function addSuiteShareAssignedNamesOf({
  testNames,
  shareIndex,
  accountSelected,
}: {
  readonly testNames: readonly string[];
  readonly shareIndex: number;
  readonly accountSelected: boolean;
},): readonly string[] {
  const shareCount = addSuiteShareCountOf(testNames,);
  if (accountSelected && (shareIndex === shareCount))
    return [];
  if ((!Number.isInteger(shareIndex,)) || (shareIndex < 0)
    || (shareIndex >= shareCount))
    throw new Error(`share index ${String(shareIndex,)} names no share of this plan (${String(shareCount,)} test shares${accountSelected ? ' and one account share' : ''})`,);
  // Each GitHub share is its own fresh job, not an mvm guest, so the rented-guest bound
  // (MAX_ADD_SUITE_GUESTS) does not cap this split: the measured share count is the bound.
  return partitionAddSuiteTests({
    names: testNames,
    guestCount: shareCount,
    guestBound: shareCount,
  },)[shareIndex] ?? [];
}

/**
 The suite-only word for a local run, read from the explicit option or the `SUITE_ONLY` environment input.

 @param explicit - the option `--suite-only` named, when any
 *
 @param env - the environment the workflow step gives

 @returns the word, or `undefined` for the whole suite

 @example
 ```ts
 suiteOnlyWordOf({ env: { SUITE_ONLY: '::a' } });
 ```
 */
export function suiteOnlyWordOf({
  explicit,
  env = process.env,
}: {
  readonly explicit?: string;
  readonly env?: Readonly<Record<string, string | undefined>>;
},): string | undefined {
  if (explicit !== undefined)
    return explicit;
  const fromEnvironment = env.SUITE_ONLY;
  if ((fromEnvironment === undefined) || (fromEnvironment === ''))
    return undefined;
  return fromEnvironment;
}

//endregion The share plan
