// Holds the this-machine guest guard and the measured share plan without a guest.

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import { THE_TARGET_FOLDER_LINE, } from './building-the-add-tests-archive-here.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import {
  resolveGuestBackend,
} from './guest-backend.ts';
import {
  MEASURED_ADD_SUITE_SECONDS,
} from './measured-add-suite-times.ts';
import {
  addSuiteTestNamesFromListJson,
} from './reading-the-add-suite-test-names-from-a-list.ts';
import {
  narrowAddSuiteTests,
} from './the-add-suite-narrowing.ts';
import {
  addSuiteCoverageProblemsOf,
} from './the-add-suite-ran-name-coverage.ts';
import {
  addSuiteListFilterset,
  addSuiteMeasuredKeyOf,
  isAddSuiteTestName,
} from './the-add-suite-selected-modules.ts';
import {
  addSuitePlanOf,
  addSuiteShareAssignedNamesOf,
  addSuiteShareCountOf,
  suiteOnlyWordOf,
} from './the-add-suite-share-plan.ts';
import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';
import {
  assertThisMachineIsAThrowawayGitHubRunner,
  refusalOfThisMachine,
  thisMachineModuleStep,
} from './this-machine-guest.ts';

// The subjects get a home of their own before any of them starts, so nothing here can write under the caller's.
await useTheHomeACheckWritesUnder({ name: 'add-suite-on-this-machine', },);

//region Constants

/**
 A small number below any floating-point difference of equal ratios.
 */
const RATIO_EPSILON = 1e-9;

/**
 A fake archive list JSON naming two tests the measured map holds and the account arm.
 */
const SAMPLE_LIST = JSON.stringify({
  'rust-suites': {
    'pkg::native_binary': {
      testcases: {
        'zfs_add_guest::grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy': {},
        'zfs_add_guest::the_add_makes_a_verified_clone_and_a_second_add_refuses': {},
        'zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts': {},
      },
    },
  },
},);

/**
 The measured test names with their module prefix.
 */
const MEASURED_NAMES: readonly string[] = Object.keys(MEASURED_ADD_SUITE_SECONDS,)
  .map(function fullName(name: string,): string {
    return `zfs_add_guest::${name}`;
  },);

/**
 The tests of the other add-suite modules, each in its own selected module.
 */
const OTHER_SELECTED_TEST_NAMES: readonly string[] = [
  'zfs_add_changed_kind_guest::a_changed_kind_test',
  'zfs_add_large_files_guest::a_large_files_test',
  'zfs_landed_untouched_ignored_file_guest::a_landed_test',
];

/**
 A fake archive list JSON naming every selected module and one unrelated test.
 */
const SAMPLE_ALL_MODULES_LIST = JSON.stringify({
  'rust-suites': {
    'pkg::native_binary': {
      testcases: {
        'zfs_add_guest::the_add_makes_a_verified_clone_and_a_second_add_refuses': {},
        ...Object.fromEntries(OTHER_SELECTED_TEST_NAMES.map(function oneCase(name: string,): readonly [string, object] {
          return [name, {},];
        },),),
        'other::x': {},
      },
    },
  },
},);

//endregion Constants

//region The claims

hold({
  claim: 'the this-machine backend refuses a machine without GITHUB_ACTIONS true',
  holds: refusalOfThisMachine({
    env: {},
    existingPools: [],
  },)
    .includes('GITHUB_ACTIONS',),
},);
hold({
  claim: 'the this-machine backend refuses a runner that is not GitHub-hosted',
  holds: refusalOfThisMachine({
    env: {
      GITHUB_ACTIONS: 'true',
      RUNNER_ENVIRONMENT: 'self-hosted',
    },
    existingPools: [],
  },)
    .includes('RUNNER_ENVIRONMENT',),
},);
hold({
  claim: 'the this-machine backend refuses a machine that already has a pool',
  holds: refusalOfThisMachine({
    env: {
      GITHUB_ACTIONS: 'true',
      RUNNER_ENVIRONMENT: 'github-hosted',
    },
    existingPools: ['tank',],
  },)
    .includes('tank',),
},);
hold({
  claim: 'the this-machine backend accepts a throwaway GitHub runner with no pool',
  holds: refusalOfThisMachine({
    env: {
      GITHUB_ACTIONS: 'true',
      RUNNER_ENVIRONMENT: 'github-hosted',
    },
    existingPools: [],
  },)
    === '',
},);
hold({
  claim: 'resolving this-machine off GitHub refuses before any step runs',
  holds: await (async function refuses(): Promise<boolean> {
    try {
      await resolveGuestBackend({
        raw: 'this-machine',
        env: {},
      },);
      return false;
    }
    catch (caught) {
      return String(caught,)
        .includes('GitHub runner',);
    }
  })(),
},);
hold({
  claim: 'the module check names the running module and its type information',
  holds: thisMachineModuleStep()
    .join('\n',)
    .includes('/sys/kernel/btf/zfs',),
},);
hold({
  claim: 'the share count comes from the measured times rather than a typed number',
  holds: (function countDerived(): boolean {
    /**
     Summed measured seconds, the numerator of the share count.
     */
    let total = 0;
    /**
     The slowest measured test, the denominator that caps one share at one test.
     */
    let longest = 0;
    for (const name of MEASURED_NAMES) {
      /**
       One test’s measured weight, read from the map that a measured run produced.
       */
      const seconds = MEASURED_ADD_SUITE_SECONDS[name.replace(
        'zfs_add_guest::',
        '',
      )] ?? 0;
      total += seconds;
      if (seconds > longest)
        longest = seconds;
    }
    /**
     The archive names as a set, so rows from another archive are recognised as foreign.
     */
    const expected = Math.max(
      1,
      Math.ceil((total / longest) - RATIO_EPSILON,),
    );
    return addSuiteShareCountOf(MEASURED_NAMES,)
      === expected;
  })(),
},);
hold({
  claim: 'the measured suite splits over every share the plan asks for, each test exactly once',
  holds: (function splitsEveryShare(): boolean {
    /**
     How many shares the measured times imply, recomputed from the names rather than trusted from the plan.
     */
    const shareCount = addSuiteShareCountOf(MEASURED_NAMES,);
    if (shareCount <= 0)
      return false;
    /**
     Every test name handed to a share, gathered so duplicates and omissions are visible.
     */
    const assigned: string[] = [];
    for (let shareIndex = 0; shareIndex < shareCount; shareIndex += 1) {
      /**
       One share’s tests, read back so the union over shares can be checked.
       */
      const part = addSuiteShareAssignedNamesOf({
        testNames: MEASURED_NAMES,
        shareIndex,
        accountSelected: false,
      },);
      assigned.push(...part,);
    }
    return (assigned.length === MEASURED_NAMES.length)
      && (new Set(assigned,).size === MEASURED_NAMES.length);
  })(),
},);
hold({
  claim: 'the check names an archive test taken out of the share logs as never ran',
  holds: addSuiteCoverageProblemsOf({
    expectedNames: [
      'zfs_add_guest::a',
      'zfs_add_guest::b',
    ],
    ranNames: ['zfs_add_guest::a',],
  },)
    .includes('never ran: zfs_add_guest::b',),
},);
hold({
  claim: 'the check names a test whose name ran twice in the share logs',
  holds: addSuiteCoverageProblemsOf({
    expectedNames: ['zfs_add_guest::a',],
    ranNames: [
      'zfs_add_guest::a',
      'zfs_add_guest::a',
    ],
  },)
    .includes('ran 2 times: zfs_add_guest::a',),
},);
hold({
  claim: 'one short test gets one share and no account share when the account is not selected',
  holds: addSuitePlanOf({
    listJson: SAMPLE_LIST,
    suiteOnly: 'a_dirty_checkout_add_counts_the_git_listings_it_starts',
  },)
    .matrix
    .length
    === 1,
},);
/**
 The plan for the three-name sample list, the object the share claims read tests and counts from.
 */
const samplePlan = addSuitePlanOf({ listJson: SAMPLE_LIST, },);
hold({
  claim: 'a plan with the account test adds its account share after the test shares',
  holds: (samplePlan.accountSelected)
    && (samplePlan.matrix
      .length
      === (samplePlan.shareCount + 1))
    && (samplePlan.matrix
      .at(-1,)
      ?.index
      === samplePlan.shareCount),
},);
hold({
  claim: 'each test gets exactly one share and the account share gets no test names',
  holds: (function everyTestOnce(): boolean {
    /**
     Every test name handed to a share, gathered so duplicates and omissions are visible.
     */
    const assigned: string[] = [];
    for (let shareIndex = 0; shareIndex < samplePlan.shareCount; shareIndex += 1)
      assigned.push(...addSuiteShareAssignedNamesOf({
        testNames: samplePlan.testNames,
        shareIndex,
        accountSelected: samplePlan.accountSelected,
      },),);
    return (assigned.length
      === samplePlan.testNames
        .length)
      && (new Set(assigned,).size
        === samplePlan.testNames
          .length)
      && (addSuiteShareAssignedNamesOf({
        testNames: samplePlan.testNames,
        shareIndex: samplePlan.shareCount,
        accountSelected: true,
      },)
        .length
        === 0);
  })(),
},);
hold({
  claim: 'an empty SUITE_ONLY input runs the whole suite while a word narrows it',
  holds: (suiteOnlyWordOf({ env: { SUITE_ONLY: '', }, },) === '')
    && (suiteOnlyWordOf({ env: { SUITE_ONLY: '::a', }, },) === '::a'),
},);
hold({
  claim: 'asserting the runner guard throws on a non-GitHub environment',
  holds: await (async function refuses(): Promise<boolean> {
    try {
      await assertThisMachineIsAThrowawayGitHubRunner({
        env: {},
        existingPools: [],
      },);
      return false;
    }
    catch (caught) {
      return String(caught,)
        .includes('GitHub runner',);
    }
  })(),
},);

/**
 What a shell makes of the target folder line when it starts with the given folder in its environment, or with none.

 @param given - environment entries beside the search path

 @returns the folder Cargo is given
 */
async function targetFolderFrom(given: Readonly<Record<string, string>>,): Promise<string> {
  /**
   `promisify` in the shape Node gives it for `execFile`, whose general shape trips strict-void-return.
   */
  const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
  /**
   The shell's answer, which is the folder and nothing else.
   */
  const { stdout, } = await promisifyExecFile(execFile,)(
    'sh',
    [
      '-ec',
      `${THE_TARGET_FOLDER_LINE}\nprintf '%s' "$CARGO_TARGET_DIR"`,
    ],
    {
      env: {
        PATH: process.env
          .PATH
          ?? '',
        ...given,
      },
    },
  );
  return stdout;
}
hold({
  claim: 'the archive build uses the target folder the job names, and target beside the crate when it names none',
  holds: ((await targetFolderFrom({},)) === 'target')
    && ((await targetFolderFrom({ CARGO_TARGET_DIR: '/a folder/of the job', },)) === '/a folder/of the job'),
},);

hold({
  claim: 'the archive list reader takes in every selected module and refuses an unrelated one',
  holds: (function readsEveryModule(): boolean {
    const names = addSuiteTestNamesFromListJson(SAMPLE_ALL_MODULES_LIST,);
    return OTHER_SELECTED_TEST_NAMES.every(function named(name: string,): boolean {
      return names.includes(name,);
    },)
      && names.includes('zfs_add_guest::the_add_makes_a_verified_clone_and_a_second_add_refuses',)
      && !names.includes('other::x',);
  })(),
},);
hold({
  claim: 'the plan takes in the tests of every selected module',
  holds: (function plansEveryModule(): boolean {
    try {
      const plan = addSuitePlanOf({ listJson: SAMPLE_ALL_MODULES_LIST, },);
      return OTHER_SELECTED_TEST_NAMES.every(function named(name: string,): boolean {
        return plan.names.includes(name,);
      },);
    }
    catch {
      return false;
    }
  })(),
},);
hold({
  claim: 'the narrowing word matches a test in any selected module',
  holds: (function narrowsAfterTheNewModule(): boolean {
    try {
      return narrowAddSuiteTests({
        allNames: addSuiteTestNamesFromListJson(SAMPLE_ALL_MODULES_LIST,),
        only: 'landed_untouched_ignored_file',
      },)
        .includes('zfs_landed_untouched_ignored_file_guest::a_landed_test',);
    }
    catch {
      return false;
    }
  })(),
},);
hold({
  claim: 'the narrowing refusal names every selected module',
  holds: (function refusalNamesModules(): boolean {
    try {
      narrowAddSuiteTests({
        allNames: ['zfs_add_guest::a',],
        only: 'no-such-test',
      },);
      return false;
    }
    catch (caught) {
      const text = String(caught,);
      return OTHER_SELECTED_TEST_NAMES.every(function moduleOf(name: string,): boolean {
        return text.includes(name.split('::',)[0] ?? '',);
      },);
    }
  })(),
},);
hold({
  claim: 'the shared list filterset selects every selected module',
  holds: OTHER_SELECTED_TEST_NAMES.every(function moduleOf(name: string,): boolean {
    return addSuiteListFilterset()
      .includes(`test(${name.split('::',)[0] ?? ''}::)`,);
  })
    && addSuiteListFilterset()
      .includes('test(zfs_add_guest::)',),
},);
hold({
  claim: 'the measured-time key drops every selected module prefix',
  holds: OTHER_SELECTED_TEST_NAMES.every(function keyOf(name: string,): boolean {
    return addSuiteMeasuredKeyOf(name,) === (name.split('::',)[1] ?? '');
  },),
},);
hold({
  claim: 'every selected module test name is taken in by the selection',
  holds: OTHER_SELECTED_TEST_NAMES.every(function selected(name: string,): boolean {
    return isAddSuiteTestName(name,);
  },),
},);

//endregion The claims

console.log(`the this-machine guest holds ${String(claimsHeld.length,)} claims`,);
