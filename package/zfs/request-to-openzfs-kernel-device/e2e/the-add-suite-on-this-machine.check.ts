// Holds the this-machine guest guard and the measured share plan without a guest.

import { execFile, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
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
  addSuiteCoverageProblemsOf,
} from './the-add-suite-ran-name-coverage.ts';
import {
  holdTheAddSuiteSelectedModulesClaims,
} from './holding-the-add-suite-selected-modules-claims.ts';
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
  claim: 'an ordinary manual plan keeps the add family only and the joined plan gives each joined module its own share',
  holds: (function joinedPlanSplit(): boolean {
    /**
     A list with one add test and one joined module test.
     */
    const joinedList = JSON.stringify({
      'rust-suites': {
        'pkg::native_binary': {
          testcases: {
            'zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts': {},
            'zfs_adoption_guest::a_joined_test': {},
          },
        },
      },
    },);
    /**
     The plan an ordinary manual run makes.
     */
    const ordinary = addSuitePlanOf({ listJson: joinedList, },);
    /**
     The plan the schedule, a release call, or suite-only=joined-modules makes.
     */
    const withJoined = addSuitePlanOf({
      listJson: joinedList,
      includeJoined: true,
    },);
    /**
     The ordinary plan's selected names.
     */
    const ordinaryNames = ordinary.names;
    /**
     The joined plan's selected names.
     */
    const joinedNames = withJoined.names;
    /**
     Whether every ordinary share is the add family or the account arm.
     */
    const addFamilyOnly = ordinary.shares
      .every(function addFamily(share: { readonly module: string },): boolean {
        return (share.module === 'add-family') || (share.module === 'add-account');
      },);
    /**
     The joined plan's shares named by the joined module.
     */
    const adoptionShares = withJoined.shares
      .filter(function adoption(share: { readonly module: string },): boolean {
        return share.module === 'zfs_adoption_guest';
      },);
    /**
     Whether the ordinary plan keeps only the add family and the joined plan gives the joined module one share.
     */
    const facts: readonly boolean[] = [
      ordinaryNames.includes('zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts'),
      !ordinaryNames.includes('zfs_adoption_guest::a_joined_test'),
      addFamilyOnly,
      joinedNames.includes('zfs_adoption_guest::a_joined_test'),
      adoptionShares.length === 1,
    ];
    return facts.every(Boolean,);
  })(),
},);
hold({
  claim: 'the workflow runs five shares on the nightly schedule and eight by hand or on a release call',
  holds: await (async function workflowShares(): Promise<boolean> {
    /**
     The workflow file text.
     */
    const workflowText = await readFile(
      new URL(
        '../../../../.github/workflows/git-wrapper-zfs-worktree-tests.yml',
        import.meta.url,
      ),
      'utf8',
    );
    /**
     The max-parallel expression the workflow must hold.
     */
    const expected = `max-parallel: \${{ github.event_name == 'schedule' && 5 || 8 }}`;
    return workflowText.includes(expected,);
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

holdTheAddSuiteSelectedModulesClaims();

//endregion The claims

console.log(`the this-machine guest holds ${String(claimsHeld.length,)} claims`,);
