// Plan and workflow claims for the joined modules and the workflow's share concurrency.

import {
  readFile,
} from 'node:fs/promises';

import {
  addSuitePlanOf,
} from './the-add-suite-share-plan.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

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
 Hold the claims that an ordinary manual plan keeps only the add family, a joined plan gives each joined module
 one share, and the workflow runs five shares nightly and eight by hand or on a release call.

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
}
