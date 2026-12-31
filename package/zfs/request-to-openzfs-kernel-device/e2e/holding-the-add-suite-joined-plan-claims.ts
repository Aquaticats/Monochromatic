// Plan and workflow claims for the joined modules and the workflow's share concurrency.

import {
  readFile,
} from 'node:fs/promises';

import {
  addSuitePlanOf,
} from './the-add-suite-share-plan.ts';
import {
  moduleCacheMissLine,
} from './preparing-the-module-cache-on-this-machine.ts';
import {
  joinedModuleEnvironmentWords,
} from './the-step-10-arm-paths.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

/**
 How many module cache key lines the workflow holds: the module job's restore and save, the present shares' restore
 and save, one library share's restore and save, and the restart job's restore and save.
 */
const EXPECTED_CACHE_KEY_LINES = 8;

/**
 The full nextest name of the step 22 measurement test.
 */
const MEASUREMENT_TEST_NAME = 'zfs_step_22_measurement::the_step_22_guest_measurements';

/**
 A fake archive list naming the add family, one joined module and the step 22 measurement.
 */
const MEASUREMENT_PLAN_LIST = JSON.stringify({
  'rust-suites': {
    'pkg::native_binary': {
      testcases: {
        'zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts': {},
        'zfs_adoption_guest::a_joined_test': {},
        [MEASUREMENT_TEST_NAME]: {},
      },
    },
  },
},);

/**
 Whether the measurement word gives its module alone.

 @returns whether the plan has that one share and one test
 */
function measurementWordGivesOnlyItsModule(): boolean {
  try {
    /**
     The plan the measurement word makes on the workflow's joined path.
     */
    const plan = addSuitePlanOf({
      listJson: MEASUREMENT_PLAN_LIST,
      suiteOnly: 'zfs_step_22_measurement',
      includeJoined: true,
    },);
    /**
     The plan's shares and selected names.
     */
    const {
      shares,
      names,
    } = plan;
    /**
     The plan's first share, the only one when the word selects one module.
     */
    const [share,] = shares;
    if ((shares.length !== 1) || (share === undefined))
      return false;
    if (share.module !== 'zfs_step_22_measurement')
      return false;
    if (names.length !== 1)
      return false;
    return names[0] === MEASUREMENT_TEST_NAME;
  }
  catch (error) {
    console.log(String(error,),);
    return false;
  }
}

/**
 Whether every plan without the measurement word keeps its archive test out of every share.

 @returns whether no plan without that word gives the measurement module a share
 */
function plansWithoutWordKeepMeasurementOut(): boolean {
  try {
    /**
     The plans without the word: nightly joined, joined word, ordinary manual and another module's word.
     */
    const plans = [
      addSuitePlanOf({
        listJson: MEASUREMENT_PLAN_LIST,
        includeJoined: true,
      },),
      addSuitePlanOf({
        listJson: MEASUREMENT_PLAN_LIST,
        includeJoined: true,
        suiteOnly: 'joined-modules',
      },),
      addSuitePlanOf({ listJson: MEASUREMENT_PLAN_LIST, },),
      addSuitePlanOf({
        listJson: MEASUREMENT_PLAN_LIST,
        includeJoined: true,
        suiteOnly: 'zfs_adoption_guest',
      },),
    ];
    for (const plan of plans) {
      /**
       The plan's archive names, selected names and shares.
       */
      const {
        wholeNames,
        names,
        shares,
      } = plan;
      if (!wholeNames.includes(MEASUREMENT_TEST_NAME,))
        return false;
      if (names.includes(MEASUREMENT_TEST_NAME,))
        return false;
      if (shares.some(function namesMeasurement(share: { readonly module: string },): boolean {
        return share.module === 'zfs_step_22_measurement';
      },))
        return false;
    }
    return true;
  }
  catch (error) {
    console.log(String(error,),);
    return false;
  }
}

/**
 Whether the ordinary manual plan keeps only the add family and the joined plan gives each joined module its own share.

 @returns whether both plans split as the workflow's input text says
 */
function joinedPlanSplit(): boolean {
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
}

/**
 Whether the workflow runs five shares on the nightly schedule and eight by hand or on a release call.

 @returns whether the workflow's max-parallel expression holds both numbers
 */
async function workflowShares(): Promise<boolean> {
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
  const expected = [
    'max-parallel: $',
    '{',
    "{ github.event_name == 'schedule' && 5 || 8 }",
    '}',
  ].join('',);
  return workflowText.includes(expected,);
}

/**
 The index `String#indexOf` answers when a marker is absent.
 */
const ABSENT_INDEX = -1;

/**
 The text of one workflow job section, from its heading to the next job heading.

 @param workflowText - the workflow file text

 @param startMarker - the job heading that opens the section

 @param endMarker - the next job heading that closes the section

 @returns the section text, or empty text when either heading is absent
 */
function workflowSectionBetween({
  workflowText,
  startMarker,
  endMarker,
}: {
  readonly workflowText: string;
  readonly startMarker: string;
  readonly endMarker: string;
},): string {
  /**
   Where the job section starts in the workflow text.
   */
  const start = workflowText.indexOf(startMarker,);
  if (start === ABSENT_INDEX)
    return '';
  /**
   Where the job section ends in the workflow text.
   */
  const end = workflowText.indexOf(endMarker,);
  if (end === ABSENT_INDEX)
    return '';
  if (end <= start)
    return '';
  return workflowText.slice(
    start,
    end,
  );
}

/**
 Whether the workflow has one module cache key in every restore and save, one cargo cache key in the restart job's
 restore and save, and a quiet save step in each share.

 @returns whether the workflow holds the cache shape the shares need
 */
async function workflowCacheShape(): Promise<boolean> {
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
   Every cache key line in the workflow, trimmed to its expression.
   */
  const keyLines = workflowText
    .split('\n',)
    .map(function keyOf(line: string,): string {
      /**
       This workflow line with its indentation removed, so an indented key line is read without a pattern.
       */
      const trimmed = line.trim();
      if (!trimmed.startsWith('key: ',))
        return '';
      return trimmed.slice('key:'.length,)
        .trim();
    },)
    .filter(function hasKey(line: string,): boolean {
      return line !== '';
    },);
  /**
   The shares job text, empty when its job is missing.
   */
  const sharesText = workflowSectionBetween({
    workflowText,
    startMarker: '\n  shares:',
    endMarker: '\n  check:',
  },);
  /**
   Whether a share has the restore id, a quiet save step and the success condition that saves only a built miss.
   */
  const hasShareSave = sharesText.includes('id: module-cache-restore',)
    && sharesText.includes('uses: actions/cache/save@',)
    && sharesText.includes('continue-on-error: true',)
    && sharesText.includes("steps.module-cache-restore.outputs.cache-hit != 'true'")
    && sharesText.includes("steps.share.outcome == 'success'");
  /**
   The module cache key lines, one for the module job, one for a share's restore and one for its save, and the
   restart job's restore and save.
   */
  const moduleKeys = keyLines.filter(function moduleKey(line: string,): boolean {
    return line.startsWith('zfs-module-',);
  },);
  /**
   The restart job's cargo cache key lines, one for its restore and one for its save.
   */
  const cargoKeys = keyLines.filter(function cargoKey(line: string,): boolean {
    return line.startsWith('zfs-restart-cargo-',);
  },);
  /**
   The stored repository cache key line every job uses through the workflow anchor.
   */
  const storedRepositoryKeys = keyLines.filter(function storedRepositoryKey(line: string,): boolean {
    return line.startsWith('stored-repository-',);
  },);
  /**
   Every key line that names none of the three caches.
   */
  const otherKeys = keyLines.filter(function otherKey(line: string,): boolean {
    return (!line.startsWith('zfs-module-',))
      && (!line.startsWith('zfs-restart-cargo-',))
      && (!line.startsWith('stored-repository-',));
  },);
  /**
   The first module key line, used to check every module key names the module cache version.
   */
  const [firstKey,] = moduleKeys;
  if (moduleKeys.length !== EXPECTED_CACHE_KEY_LINES)
    return false;
  if (new Set(moduleKeys,).size !== 1)
    return false;
  if ((firstKey === undefined) || (!firstKey.startsWith('zfs-module-',)))
    return false;
  if (cargoKeys.length !== 2)
    return false;
  if (new Set(cargoKeys,).size !== 1)
    return false;
  if (storedRepositoryKeys.length !== 1)
    return false;
  if (otherKeys.length > 0)
    return false;
  return hasShareSave;
}

/**
 Hold the claims that an ordinary manual plan keeps only the add family, a joined plan gives each joined module
 one share, the workflow runs five shares nightly and eight by hand or on a release call, the cache miss line names
 the running kernel and what follows, and every workflow cache key is the same.

 @example
 ```ts
 await holdTheJoinedPlanClaims();
 ```
 */
export async function holdTheJoinedPlanClaims(): Promise<void> {
  /**
   The environment words the step 22 measurement module reads.
   */
  const measurementWords = joinedModuleEnvironmentWords({
    module: 'zfs_step_22_measurement',
    hostname: 'a-guest',
    sbin: '/opt/openzfs-2.4.4/sbin',
  },);
  hold({
    claim: 'the zfs_step_22_measurement word gives that module alone with its own variables',
    holds: measurementWordGivesOnlyItsModule()
      && measurementWords.includes('CLI_GIT_ZFS_STEP22_GUEST=a-guest',)
      && measurementWords.includes('CLI_GIT_ZFS_STEP22_POOL=zfsstep22',)
      && measurementWords.includes('CLI_GIT_ZFS_STEP22_SBIN=/opt/openzfs-2.4.4/sbin',)
      && measurementWords.includes('CLI_GIT_ZFS_STEP22_ROOT=/root/step22-checkout',)
      && measurementWords.some(function hasWorkload(word: string,): boolean {
        return word.startsWith('CLI_GIT_ZFS_STEP22_WORKLOAD=',);
      },),
  },);
  hold({
    claim: 'without the zfs_step_22_measurement word the archive holds the measurement test and no share holds it',
    holds: plansWithoutWordKeepMeasurementOut(),
  },);
  hold({
    claim: 'an ordinary manual plan keeps the add family only and the joined plan gives each joined module its own share',
    holds: joinedPlanSplit(),
  },);
  hold({
    claim: 'the workflow runs five shares on the nightly schedule and eight by hand or on a release call',
    holds: await workflowShares(),
  },);
  hold({
    claim: 'a cache miss names the running kernel, the kernels the cache holds and the build that follows',
    holds: [
      moduleCacheMissLine({
        release: '7.0.0-1024-azure',
        cachedReleases: ['7.0.0-1021-aws',],
      },),
      moduleCacheMissLine({
        release: '7.0.0-1024-azure',
        cachedReleases: [],
      },),
    ].every(function namesWhatHolds(line: string,): boolean {
      return line.includes('7.0.0-1024-azure',)
        && line.includes('about six minutes',)
        && line.includes('builds OpenZFS',);
    },)
      && moduleCacheMissLine({
        release: '7.0.0-1024-azure',
        cachedReleases: ['7.0.0-1021-aws',],
      },)
        .includes('the cache holds modules for 7.0.0-1021-aws',)
      && moduleCacheMissLine({
        release: '7.0.0-1024-azure',
        cachedReleases: [],
      },)
        .includes('the cache holds no built module for any kernel',),
  },);
  hold({
    claim: 'the workflow uses the same module cache key in every module restore and save, one stored repository cache key, one cargo cache key in the restart restore and save, and a share saves its own miss quietly',
    holds: await workflowCacheShape(),
  },);
}
