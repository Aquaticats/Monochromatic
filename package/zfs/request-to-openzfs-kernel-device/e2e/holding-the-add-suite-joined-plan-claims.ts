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
  hold,
} from './the-claims-a-check-holds.ts';

/**
 How many module cache key lines the workflow holds: the module job's restore and save, one share's restore and
 save, and the restart job's restore and save.
 */
const EXPECTED_CACHE_KEY_LINES = 6;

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
   Every key line that names neither cache.
   */
  const otherKeys = keyLines.filter(function otherKey(line: string,): boolean {
    return (!line.startsWith('zfs-module-',)) && (!line.startsWith('zfs-restart-cargo-',));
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
    claim: 'the workflow uses the same module cache key in every module restore and save, one cargo cache key in the restart restore and save, and a share saves its own miss quietly',
    holds: await workflowCacheShape(),
  },);
}
