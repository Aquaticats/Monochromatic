/**
 When the TypeScript checks end on GitHub's machines, longest shard and setup included.

 @module
 */

import {
  legCountOf,
  longestShardEndOf,
  selectedFoldersOf,
  unmeasuredAssumptionOf,
  type CheckEnds,
} from './ci-push-checks-check-ends-shared.ts';
import {
  OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS,
  OXLINT_MEASURED_PACKAGE_MILLISECONDS,
  OXLINT_MEASURED_SETUP_MILLISECONDS,
  shardCountOf as oxlintShardCountOf,
} from './ci-push-checks-oxlint-shards.ts';
import {
  PACKAGE_TESTS_SETUP_MILLISECONDS,
  packageTestsShardCountOf,
  packageTestsShardWorksOf,
} from './ci-push-checks-package-tests-shards.ts';
import { packageTestWorksOfSelection, } from './ci-push-checks-package-test-parts-of-packages.ts';
import {
  DEFAULT_TESTED_PACKAGE_MILLISECONDS,
  TESTED_PACKAGE_MILLISECONDS,
} from './ci-push-checks-tested-package-times.data.ts';
import { listedFoldersOf, type PackageShard, } from './ci-push-checks-per-package-shards.ts';

/**
 When the package tests check ends on GitHub's machines.

 @param packages - the plan's package list

 @returns the check's end and assumptions

 @example
 ```ts
 packageTestsEndsOf({ packages: 'package/or-throw/core' });
 ```
 */
export function packageTestsEndsOf({ packages, }: { readonly packages: string; },): CheckEnds {
  /**
   The selected packages.
   */
  const folders = selectedFoldersOf({ packages, },);
  /**
   The work items the selection makes.
   */
  const works = packageTestWorksOfSelection({
    folders,
    cwd: process.cwd(),
  },);
  return {
    githubEndMilliseconds: longestShardEndOf({
      shards: packageTestsShardCountOf({
        packages,
        works,
      },),
      setupMilliseconds: PACKAGE_TESTS_SETUP_MILLISECONDS,
      workOfShard: function workOf(shard: PackageShard,): number {
        return packageTestsShardWorksOf({
          packages,
          works,
          shard,
        },)
          .reduce(
            function addWork(
              total: number,
              work,
            ): number {
              return total + work.milliseconds;
            },
            0,
          );
      },
    },),
    assumptions: unmeasuredAssumptionOf({
      id: 'package-tests',
      items: folders,
      measured: Object.fromEntries(TESTED_PACKAGE_MILLISECONDS,),
      defaultMilliseconds: DEFAULT_TESTED_PACKAGE_MILLISECONDS,
    },),
  };
}

/**
 When the Oxlint package check ends on GitHub's machines.

 @param packages - the plan's package list

 @returns the check's end and assumptions

 @example
 ```ts
 oxlintPackagesEndsOf({ packages: '*' });
 ```
 */
export function oxlintPackagesEndsOf({ packages, }: { readonly packages: string; },): CheckEnds {
  /**
   The package list without surrounding whitespace.
   */
  const trimmed = packages.trim();
  /**
   How many shards the selection needs.
   */
  const shards = oxlintShardCountOf({ packages, },);
  /**
   The most work one shard takes.
   */
  const maxWork = trimmed === '*'
    ? OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS / shards
    : Math.ceil(listedFoldersOf({ packages: trimmed, },).length / shards) * OXLINT_MEASURED_PACKAGE_MILLISECONDS;
  return {
    githubEndMilliseconds: OXLINT_MEASURED_SETUP_MILLISECONDS + maxWork,
    assumptions: [],
  };
}
