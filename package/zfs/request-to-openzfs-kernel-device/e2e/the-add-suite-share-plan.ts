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
  ADD_FAMILY_MODULE_NAMES,
  ADD_SUITE_MAIN_MODULE,
  ADD_SUITE_MODULES,
  isMeasurementOnlyTestName,
  isRemovalLineageArmTestName,
  REMOVAL_LINEAGE_ARM_MODULE_NAME,
  REMOVAL_LINEAGE_ARM_TEST_NAMES,
} from './the-add-suite-selected-modules.ts';
import {
  partitionAddSuiteTests,
  weightOfTest,
} from './the-add-suite-split-across-guests.ts';
import {
  MEASURED_ADD_SUITE_FULL_TEST_NAMES,
} from './measured-add-suite-full-test-names.data.ts';

//region Constants

/**
 The full nextest name of the delegated account arm, which runs in its own share.
 */
export const ACCOUNT_TEST_NAME: string = `${ADD_SUITE_MAIN_MODULE}::${asAccount}`;

/**
 A small number below any floating-point difference of equal ratios.
 */
const RATIO_EPSILON = 1e-9;

//endregion Constants

//region The share plan

/**
 One share of the GitHub job matrix, named by its module or add-family role.
 */
export type AddSuiteShareEntry = {
  readonly index: number;
  readonly module: string;
};

/**
 One share and the tests assigned to it.
 */
export type AddSuiteShare = {
  readonly index: number;
  readonly module: string;
  readonly names: readonly string[];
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
  readonly shares: readonly AddSuiteShare[];
};

/**
 The selected module a full nextest name belongs to.

 @param name - full nextest test name

 @returns the selected module name
 */
function selectedModuleOf(name: string,): string {
  if (isRemovalLineageArmTestName(name,))
    return REMOVAL_LINEAGE_ARM_MODULE_NAME;
  for (const { name: module, } of ADD_SUITE_MODULES) {
    if (name.startsWith(`${module}::`,))
      return module;
  }
  return name.split('::',)[0] ?? name;
}

/**
 Every share of one run: the add family split by measured time, the account share, and one fresh share per joined module.

 @param names - every selected test name

 @returns each share with its module label and assigned names

 @example
 ```ts
 addSuiteSharesOf({ names: ['zfs_add_guest::a'] });
 ```
 */
export function addSuiteSharesOf({
  names,
}: {
  readonly names: readonly string[];
},): readonly AddSuiteShare[] {
  /**
   The add family's module names.
   */
  const addFamily = new Set(ADD_FAMILY_MODULE_NAMES,);
  /**
   The add family's selected tests without the delegated account arm.
   */
  const addTests = names.filter(function inAddFamily(name: string,): boolean {
    return (name !== ACCOUNT_TEST_NAME) && addFamily.has(selectedModuleOf(name,),);
  },);
  /**
   How many add-family shares the measured times ask for.
   */
  const addShareCount = addSuiteShareCountOf(addTests,);
  /**
   The add-family test lists one per share.
   */
  const addParts = (addShareCount === 0)
    ? []
    : partitionAddSuiteTests({
      names: addTests,
      guestCount: addShareCount,
    },);
  /**
   The shares in index order.
   */
  const shares: AddSuiteShare[] = [];
  for (let index = 0; index < addShareCount; index += 1) {
    shares.push({
      index: shares.length,
      module: 'add-family',
      names: addParts[index] ?? [],
    },);
  }
  if (names.includes(ACCOUNT_TEST_NAME,)) {
    shares.push({
      index: shares.length,
      module: 'add-account',
      names: [],
    },);
  }
  for (const { name: module, } of ADD_SUITE_MODULES) {
    if (addFamily.has(module,))
      continue;
    /**
     The selected tests of this joined module.
     */
    const moduleNames = names.filter(function inModule(name: string,): boolean {
      return name.startsWith(`${module}::`,);
    },);
    if (moduleNames.length > 0) {
      shares.push({
        index: shares.length,
        module,
        names: moduleNames,
      },);
    }
  }
  /**
   The removal-lineage library arms selected for this run.
   */
  const removalLineageNames = names.filter(function removalArm(name: string,): boolean {
    return isRemovalLineageArmTestName(name,);
  },);
  if (removalLineageNames.length > 0) {
    shares.push({
      index: shares.length,
      module: REMOVAL_LINEAGE_ARM_MODULE_NAME,
      names: removalLineageNames,
    },);
  }
  return shares;
}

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
  /**
   Every selected test’s measured weight and the slowest one, so the count needs no running totals.
   */
  const weights = testNames.map(function weightOf(name: string,): number {
    return weightOfTest(name,);
  },);
  /**
   Summed measured seconds, the numerator of the share count.
   */
  const total = weights.reduce(
    function add(
      left: number,
      right: number,
    ): number {
      return left + right;
    },
    0
  );
  /**
   The slowest measured test, the denominator that caps one share at one test.
   */
  const longest = weights.reduce(
    function slowest(
      left: number,
      right: number,
    ): number {
      return Math.max(
        left,
        right,
      );
    },
    0
  );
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
 
 @param suiteOnly - an optional word narrowing the selected test names

 @param includeJoined - whether joined modules outside the add family run in this plan

 @param includePresentProgram - whether the present native_binary program runs in this plan

 @param includeLibraryProgram - whether the removal-lineage library program runs in this plan

 @returns the selected names, whole names, share count and job matrix

 @example
 ```ts
 addSuitePlanOf({ listJson });
 ```
 */
export function addSuitePlanOf({
  listJson,
  suiteOnly,
  includeJoined = false,
  includePresentProgram = true,
  includeLibraryProgram = true,
}: {
  readonly listJson: string;
  readonly suiteOnly?: string;
  readonly includeJoined?: boolean;
  readonly includePresentProgram?: boolean;
  readonly includeLibraryProgram?: boolean;
},): AddSuitePlan {
  /**
   Every add-suite name the archive lists, before narrowing, so the run can report how much it selected.
   */
  const allNames = addSuiteTestNamesFromListJson(listJson,);
  /**
   The names of the test programs this run selected, as the workflow's job selection chooses them.
   */
  const wholeNames = allNames.filter(function selectedProgram(name: string,): boolean {
    return (includeLibraryProgram && isRemovalLineageArmTestName(name,))
      || (includePresentProgram && (!isRemovalLineageArmTestName(name,)));
  },);
  if (wholeNames.length === 0)
    throw new Error('the add suite selected no test program to run',);
  /**
   The names left after the suite-only word narrows them, the tests this run must account for.
   */
  const narrowedNames = narrowAddSuiteTests({
    allNames: wholeNames,
    ...((suiteOnly === undefined) ? {} : { only: suiteOnly, }),
  },);
  /**
   Whether a suite-only word asked for a measurement-only module, because a measurement runs only when named.
   */
  const asksForMeasurement = (suiteOnly !== undefined)
    && narrowedNames.some(function measurement(name: string,): boolean {
      return isMeasurementOnlyTestName(name,);
    },);
  /**
   The narrowed names without a measurement-only module unless the word asked for one.
   */
  const selectedNames = asksForMeasurement
    ? narrowedNames
    : narrowedNames.filter(function notMeasurement(name: string,): boolean {
      return !isMeasurementOnlyTestName(name,);
    },);
  /**
   The add-family names this plan keeps when joined modules are not selected for this run.
   */
  const addFamilyNames = new Set(ADD_FAMILY_MODULE_NAMES,);
  /**
   Every selected name this run keeps: the add family and the account arm always, and joined modules only where asked.
   */
  const names = includeJoined
    ? selectedNames
    : selectedNames.filter(function addFamilyAndRemovalArms(name: string,): boolean {
      return (name === ACCOUNT_TEST_NAME)
        || addFamilyNames.has(selectedModuleOf(name,),)
        || isRemovalLineageArmTestName(name,)
        || (asksForMeasurement && isMeasurementOnlyTestName(name,));
    },);
  /**
   Whether the delegated-account test is among the selected names and therefore needs its own share.
   */
  const accountSelected = names.includes(ACCOUNT_TEST_NAME,);
  /**
   The add-family module names.
   */
  const addFamily = new Set(ADD_FAMILY_MODULE_NAMES,);
  /**
   The selected add-family names without the delegated-account test.
   */
  const testNames = names.filter(function inAddFamily(name: string,): boolean {
    return (name !== ACCOUNT_TEST_NAME) && addFamily.has(selectedModuleOf(name,),);
  },);
  /**
   How many add-family shares the measured times imply, recomputed from the names rather than trusted from the plan.
   */
  const shareCount = addSuiteShareCountOf(testNames,);
  /**
   Every share in index order, including one fresh share for every joined module.
   */
  const shares = addSuiteSharesOf({ names, },);
  /**
   One entry per share job, in index order, so the workflow matrix and the checker agree on the count.
   */
  const matrix: AddSuiteShareEntry[] = shares.map(function entryOf(share: AddSuiteShare,): AddSuiteShareEntry {
    return {
      index: share.index,
      module: share.module,
    };
  },);
  return {
    shareCount,
    accountSelected,
    testNames,
    names,
    wholeNames,
    matrix,
    shares,
  };
}

/**
 The plan the measured times in the repository give before the archive's list exists.

 The archive's list is the only record of which tests the archive actually holds, so this plan is only the guess the
 suite starts guests for while the archive builds: once the list is here the suite reconciles the two by treating the
 same guest names as reusable and creating or destroying the difference.

 @returns the shares the measured run's list gives, or none when the measured list holds no test

 @example
 ```ts
 addSuitePlanBeforeTheArchiveListOf().shares;
 ```
 */
export function addSuitePlanBeforeTheArchiveListOf(): readonly AddSuiteShare[] {
  /**
   The measured tests plus the removal-lineage arms, in the shape nextest's list JSON has.
   */
  const listJson = JSON.stringify({
    'rust-suites': {
      'pkg::native_binary': {
        testcases: Object.fromEntries(MEASURED_ADD_SUITE_FULL_TEST_NAMES.map(function caseOf(name: string,): readonly [
          string,
          object,
        ] {
          return [
            name,
            {},
          ];
        },),),
      },
      pkg: {
        testcases: Object.fromEntries(REMOVAL_LINEAGE_ARM_TEST_NAMES.map(function caseOf(name: string,): readonly [
          string,
          object,
        ] {
          return [
            name,
            {},
          ];
        },),),
      },
    },
  },);
  /**
   The plan the measured list makes.
   */
  const plan = addSuitePlanOf({ listJson, },);
  return plan.shares;
}

/**
 The tests assigned to one matrix share index.

 @param testNames - non-account tests
 
 @param shareIndex - the matrix index; the account share has index equal to the share count
 
 @param accountSelected - whether the account share exists in this plan

 @returns the assigned test names, or none for the account share

 @throws Error when the index names no share of this plan

 @example
 ```ts
 addSuiteShareAssignedNamesOf({ testNames, shareIndex: 0, accountSelected: false });
 ```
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
  /**
   How many shares the measured times imply, recomputed from the names rather than trusted from the plan.
   */
  const shareCount = addSuiteShareCountOf(testNames,);
  if (accountSelected && (shareIndex === shareCount))
    return [];
  if ((!Number.isInteger(shareIndex,)) || (shareIndex < 0)
    || (shareIndex >= shareCount))
    throw new Error(`share index ${String(shareIndex,)} names no share of this plan (${String(shareCount,)} test shares${accountSelected ? ' and one account share' : ''})`,);
  // The plan's measured share count is the bound, on a GitHub job and a rented guest alike.
  return partitionAddSuiteTests({
    names: testNames,
    guestCount: shareCount,
  },)[shareIndex] ?? [];
}

/**
 The suite-only word for a local run, read from the explicit option or the `SUITE_ONLY` environment input.

 @param explicit - the option `--suite-only` named, when any
 
 @param env - the environment the workflow step gives

 @returns the word, or empty text for the whole suite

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
  readonly env?: Readonly<NodeJS.ProcessEnv>;
},): string {
  if (explicit !== undefined)
    return explicit;
  /**
   The run’s own suite-only word when the workflow set one, empty meaning the whole suite.
   */
  const fromEnvironment = env.SUITE_ONLY;
  if ((fromEnvironment === undefined) || (fromEnvironment === ''))
    return '';
  return fromEnvironment;
}

/**
 Whether joined modules outside the add family run in this suite run.

 The workflow sets its `INCLUDE_JOINED` variable to `1` for a schedule run, a release call and any non-empty
 suite-only word, and the command line adds `--include-joined` for a rented run that says so itself.

 @param explicit - whether `--include-joined` was given

 @param suiteOnly - the narrowing word, empty for the whole suite

 @param env - the environment the workflow step gives

 @returns whether this run includes the joined modules outside the add family

 @example
 ```ts
 includeJoinedModulesOf({ suiteOnly: 'joined-modules' }); // true
 ```
 */
export function includeJoinedModulesOf({
  explicit,
  suiteOnly,
  env = process.env,
}: {
  readonly explicit?: boolean;
  readonly suiteOnly: string;
  readonly env?: Readonly<NodeJS.ProcessEnv>;
},): boolean {
  if (explicit === true)
    return true;
  if (env.INCLUDE_JOINED === '1')
    return true;
  return suiteOnly !== '';
}

//endregion The share plan
