/**
 Sharding for the package tests check: how many matrix jobs a run starts from the measured package and file times, and
 which packages or package parts each shard builds and tests.

 @module
 */

import {
  listedFoldersOf,
  longestFirstShardItemsOf,
  shardCountOfWork,
  shardMatrixOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';
import {
  PACKAGE_PART_TARGET_MILLISECONDS,
  type PackageTestPartition,
} from './ci-push-checks-package-test-parts.ts';
import {
  packageTestWorksOfSelection,
  type PackageTestWork,
} from './ci-push-checks-package-test-parts-of-packages.ts';
import {
  TESTED_PACKAGE_FILE_MILLISECONDS,
} from './ci-push-checks-tested-package-file-times.data.ts';
import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';
import { PACKAGE_TEST_RUNNER_NEEDS, } from './ci-push-checks-tested-package-runner-needs.data.ts';
import {
  namespaceCanMeetNeedsOf,
  takesNamespaceMachineForTheTypeScriptJobs,
} from './ci-push-checks-where-the-typescript-jobs-run.ts';

export {
  PACKAGE_PART_TARGET_MILLISECONDS,
  type PackageTestPartition,
} from './ci-push-checks-package-test-parts.ts';
export {
  packageTestWorkPartOf,
  packageTestWorksOf,
  packageTestWorksOfSelection,
  workKeyOf,
  type PackageTestWork,
} from './ci-push-checks-package-test-parts-of-packages.ts';
export { testedPackageMillisecondsOf, } from './ci-push-checks-package-test-file-times.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for. With 15 minutes the two legs of run 51965270788 took 15 and 12 on 2026-12-26, while the
 other checks of a push end in about ten once the Rust checks run several crates at once. A long package divides into
 parts, so none holds a leg longer. A further leg costs a setup on a machine this repository does not pay for.
 */
export const PACKAGE_TESTS_SHARD_TARGET_MILLISECONDS: number = 600_000;

/**
 The wall time one shard aims for in a run that needs few shards. In the push runs 52022474361, 52021915777 and
 52019247938 of 2026-12-26 the shards ended last with 561 to 640 s, while the longest other job took 445 to 450 s.
 */
export const PACKAGE_TESTS_SHORT_SHARD_TARGET_MILLISECONDS: number = 420_000;

/**
 The most shards a run starts to reach the shorter time: GitHub's 20 jobs at once, less the 6 that other runs held at
 their busiest beside a push run on 2026-12-26 (run 52021915777), and less the 8 that such a run starts beside its shards.
 A run that needs more shards for the longer time keeps them: more would only wait for a machine.
 */
export const PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE: number = 6;

/**
 The time one shard spends before its first package starts: between 74 s and 104 s in the legs of runs 51682254846 and
 51688631828 that installed no locked tool.
 */
export const PACKAGE_TESTS_SETUP_MILLISECONDS: number = 100_000;

//endregion The measured shard sizing

//region Sizing and filling the shards

export { TYPE_CHECK_MILLISECONDS, } from './ci-push-checks-package-test-file-times.ts';

/**
 Each work item one selected package list makes, in package order.

 @param packages - the plan's package list, or empty when nothing is selected

 @param cwd - the checkout root

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @returns each work item

 @example
 ```ts
 packageTestWorksOfPackages({ packages: 'package/a/core' });
 ```
 */
function packageTestWorksOfPackages({
  packages,
  cwd,
  fileTimes,
  targetMilliseconds,
}: {
  readonly packages: string;
  readonly cwd: string;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
},): readonly PackageTestWork[] {
  return packageTestWorksOfSelection({
    folders: orderedFoldersOf(listedFoldersOf({ packages, },),),
    cwd,
    ...(fileTimes === undefined ? {} : { fileTimes, }),
    ...(targetMilliseconds === undefined ? {} : { targetMilliseconds, }),
  },);
}

/**
 Which machine a matrix leg of the package tests check takes, when the plan split the selection by what a Namespace machine
 can meet.
 */
export type PackageTestLegGroup = 'github' | 'namespace';

/**
 The machine group one `GROUP` environment value names, or nothing when the leg carries no group.

 @param text - the `GROUP` value, empty when the leg is not split by machine

 @returns the group, or nothing

 @throws {@link Error} When the value names neither group

 @example
 ```ts
 packageTestLegGroupOf({ text: 'namespace' }); // 'namespace'
 ```
 */
export function packageTestLegGroupOf({ text, }: { readonly text: string; },): PackageTestLegGroup | undefined {
  /**
   The value without surrounding whitespace.
   */
  const trimmed = text.trim();
  if (trimmed === '') return undefined;
  if ((trimmed === 'github') || (trimmed === 'namespace')) return trimmed;
  throw new Error(`GROUP takes github or namespace, not ${JSON.stringify(trimmed,)}`,);
}

/**
 How many shards some work items need, by the same targets the whole selection uses.

 @param items - the work items

 @returns at least one shard
 */
function shardCountOfWorkItemsOf({ items, }: { readonly items: readonly PackageTestWork[]; },): number {
  /**
   What they are estimated to take.
   */
  const estimated = items.reduce(
    function addWork(
      total: number,
      work: PackageTestWork,
    ): number {
      return total + work.milliseconds;
    },
    0,
  );
  /**
   How many shards that work fills when each aims for one wall time.

   @param target - the wall time one shard aims for

   @returns at least one shard, and no more than there are work items
   */
  function shardsAimingFor(target: number,): number {
    return shardCountOfWork({
      estimatedMilliseconds: estimated,
      targetMilliseconds: target,
      setupMilliseconds: PACKAGE_TESTS_SETUP_MILLISECONDS,
      packageCount: items.length,
    },);
  }
  return Math.max(
    shardsAimingFor(PACKAGE_TESTS_SHARD_TARGET_MILLISECONDS,),
    Math.min(
      shardsAimingFor(PACKAGE_TESTS_SHORT_SHARD_TARGET_MILLISECONDS,),
      PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE,
    ),
  );
}

/**
 How many shards one machine group of work items needs, none when the group holds no work.

 @param works - the group's work items

 @returns zero for an empty group, otherwise at least one shard
 */
function shardCountOfGroupOf({ works, }: { readonly works: readonly PackageTestWork[]; },): number {
  return works.length === 0 ? 0 : shardCountOfWorkItemsOf({ items: works, },);
}

/**
 The work items of one selection split by whether a Namespace machine can meet their packages' needs.

 @param works - every work item of the selection

 @param needs - the runner needs data

 @returns the work items of GitHub-only packages and those of Namespace-capable packages
 */
function worksByMachineOf({
  works,
  needs,
}: {
  readonly works: readonly PackageTestWork[];
  readonly needs: readonly PackageRunnerNeed[];
},): {
  readonly github: readonly PackageTestWork[];
  readonly namespace: readonly PackageTestWork[];
} {
  /**
   Whether each package folder can run on a Namespace machine, read once per folder.
   */
  const takesNamespaceByFolder = new Map<string, boolean>();
  /**
   The work items of packages a Namespace machine cannot meet.
   */
  const github: PackageTestWork[] = [];
  /**
   The work items of packages a Namespace machine can meet.
   */
  const namespace: PackageTestWork[] = [];
  for (const work of works) {
    /**
     Whether this package folder can run on a Namespace machine.
     */
    let takesNamespace = takesNamespaceByFolder.get(work.folder,);
    if (takesNamespace === undefined) {
      takesNamespace = namespaceCanMeetNeedsOf({
        folders: [work.folder,],
        needs,
      },);
      takesNamespaceByFolder.set(
        work.folder,
        takesNamespace,
      );
    }
    (takesNamespace ? namespace : github).push(work,);
  }
  return {
    github,
    namespace,
  };
}

/**
 How many shards one run's selected packages and their parts need.

 @param packages - the plan's package list, or empty when nothing is selected

 @param cwd - the checkout root

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @returns at least one shard

 @example
 ```ts
 packageTestsShardCountOf({ packages: 'package/a/core' }); // 1
 ```
 */
export function packageTestsShardCountOf({
  packages,
  cwd = process.cwd(),
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS,
  works,
}: {
  readonly packages: string;
  readonly cwd?: string;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
  readonly works?: readonly PackageTestWork[];
},): number {
  /**
   Each work item the selected packages make.
   */
  const items = works ?? packageTestWorksOfPackages({
    packages,
    cwd,
    fileTimes,
    targetMilliseconds,
  },);
  return shardCountOfWorkItemsOf({ items, },);
}

/**
 The matrix a workflow's `fromJSON` reads for the package tests shards.

 When the plan did not ask for a Namespace machine, every leg stays on GitHub with all the selected packages. When it
 asked, the work splits by whether a Namespace machine can meet its packages' needs: one leg holds only packages that can
 run there and takes a Namespace machine, and another holds only packages that cannot and stays on GitHub. Each group is
 sharded on its own, and every leg carries its group so its steps read only that group's packages.

 @param packages - the plan's package list, or empty when nothing is selected

 @param cwd - the checkout root

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @param machines - the machine choice the hand-started run asked for

 @param runnerName - the name of the runner the plan runs on

 @param needs - the runner needs data

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 packageTestsShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function packageTestsShardMatrixOf({
  packages,
  cwd = process.cwd(),
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS,
  machines = 'github',
  runnerName = '',
  needs = PACKAGE_TEST_RUNNER_NEEDS,
}: {
  readonly packages: string;
  readonly cwd?: string;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
  readonly machines?: string;
  readonly runnerName?: string;
  readonly needs?: readonly PackageRunnerNeed[];
},): string {
  /**
   Each work item the selected packages make.
   */
  const works = packageTestWorksOfPackages({
    packages,
    cwd,
    fileTimes,
    targetMilliseconds,
  },);
  /**
   How many shards the selection needs.
   */
  const shards = packageTestsShardCountOf({
    packages,
    cwd,
    fileTimes,
    targetMilliseconds,
    works,
  },);
  /**
   Whether this run asks the TypeScript jobs for Namespace machines.
   */
  const asksForNamespace = takesNamespaceMachineForTheTypeScriptJobs({
    runnerName,
    machines,
  },);
  if (!asksForNamespace) return shardMatrixOf({ shards, },);
  if (works.length === 0) return shardMatrixOf({ shards: 1, },);
  /**
   The work items split by the machine a leg may take.
   */
  const groups = worksByMachineOf({
    works,
    needs,
  },);
  /**
   How many legs the GitHub-only packages need.
   */
  const githubShards = shardCountOfGroupOf({ works: groups.github, },);
  /**
   How many legs the Namespace-capable packages need.
   */
  const namespaceShards = shardCountOfGroupOf({ works: groups.namespace, },);
  return shardMatrixOf({
    shards: githubShards + namespaceShards,
    namespaceOf: function legTakesNamespace(index: number,): boolean {
      return index >= githubShards;
    },
    fieldsOf: function legGroup(index: number,): Readonly<Record<string, unknown>> {
      return {
        group: index < githubShards ? 'github' : 'namespace',
      };
    },
  },);
}

/**
 The estimated time of one work item.

 @param work - the work item

 @returns its estimated time in milliseconds
 */
function millisecondsOfWork(work: PackageTestWork,): number {
  return work.milliseconds;
}

/**
 What names one work item among a selection's work items.

 @param work - the work item

 @returns its package folder and, for a part, its part number
 */
function keyOfWork(work: PackageTestWork,): string {
  return `${work.folder}#${String(work.partIndex,)}/${String(work.partCount,)}`;
}

/**
 How two work items of a result are ordered.

 @param left - one work item

 @param right - the other work item

 @returns the package folder and part order of the two
 */
function compareWorks({
  left,
  right,
}: {
  readonly left: PackageTestWork;
  readonly right: PackageTestWork;
},): number {
  /**
   The difference between the two package folders.
   */
  const byFolder = left.folder
    .localeCompare(right.folder,);
  if (byFolder !== 0) return byFolder;
  if (left.partIndex !== right.partIndex) return left.partIndex - right.partIndex;
  return 0;
}

/**
 The work items and local shard one matrix leg takes from the whole selection.

 @param allWorks - every work item of the selection

 @param shard - the leg's shard, with its global index and total

 @param group - the leg's machine group, or nothing when the run did not split the selection

 @param needs - the runner needs data

 @returns the group's work items and the leg's shard within that group
 */
function legWorksAndShardOf({
  allWorks,
  shard,
  group,
  needs,
}: {
  readonly allWorks: readonly PackageTestWork[];
  readonly shard: PackageShard;
  readonly group: PackageTestLegGroup | undefined;
  readonly needs: readonly PackageRunnerNeed[];
},): {
  readonly items: readonly PackageTestWork[];
  readonly shard: PackageShard;
} {
  if (group === undefined) return {
    items: allWorks,
    shard,
  };
  /**
   The work items split by the machine a leg may take.
   */
  const groups = worksByMachineOf({
    works: allWorks,
    needs,
  },);
  if (group === 'github') return {
    items: groups.github,
    shard: {
      index: shard.index,
      total: shardCountOfGroupOf({ works: groups.github, },),
    },
  };
  /**
   How many GitHub legs come before the Namespace legs.
   */
  const githubShards = shardCountOfGroupOf({ works: groups.github, },);
  return {
    items: groups.namespace,
    shard: {
      index: shard.index - githubShards,
      total: shardCountOfGroupOf({ works: groups.namespace, },),
    },
  };
}

/**
 The work items one matrix leg builds and tests, each package whole or one part of it.

 @param packages - the plan's package list

 @param shard - the matrix leg, with its global index and total

 @param cwd - the checkout root

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @param group - the leg's machine group, or nothing when the run did not split the selection

 @param needs - the runner needs data

 @returns the leg's work items, sorted by package folder and part

 @example
 ```ts
 packageTestsShardWorksOf({ packages: 'package/a/core', shard: { index: 1, total: 1 } });
 ```
 */
export function packageTestsShardWorksOf({
  packages,
  shard,
  cwd = process.cwd(),
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS,
  works,
  group,
  needs = PACKAGE_TEST_RUNNER_NEEDS,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
  readonly cwd?: string;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
  readonly works?: readonly PackageTestWork[];
  readonly group?: PackageTestLegGroup;
  readonly needs?: readonly PackageRunnerNeed[];
},): readonly PackageTestWork[] {
  /**
   The leg's work items and local shard.
   */
  const leg = legWorksAndShardOf({
    allWorks: works ?? packageTestWorksOfPackages({
      packages,
      cwd,
      fileTimes,
      targetMilliseconds,
    },),
    shard,
    group,
    needs,
  },);
  return longestFirstShardItemsOf({
    items: leg.items,
    shard: leg.shard,
    millisecondsOf: millisecondsOfWork,
    keyOf: keyOfWork,
    compareOf: compareWorks,
  },);
}

/**
 The packages one matrix leg builds and tests.

 @param packages - the plan's package list

 @param shard - the matrix leg, with its global index and total

 @param cwd - the checkout root

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @param group - the leg's machine group, or nothing when the run did not split the selection

 @param needs - the runner needs data

 @returns the leg's packages, each once, sorted

 @example
 ```ts
 packageTestsShardFoldersOf({ packages: 'package/a/core', shard: { index: 1, total: 1 } }); // ['package/a/core']
 ```
 */
export function packageTestsShardFoldersOf({
  packages,
  shard,
  cwd = process.cwd(),
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS,
  works,
  group,
  needs = PACKAGE_TEST_RUNNER_NEEDS,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
  readonly cwd?: string;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
  readonly works?: readonly PackageTestWork[];
  readonly group?: PackageTestLegGroup;
  readonly needs?: readonly PackageRunnerNeed[];
},): readonly string[] {
  return [...new Set(packageTestsShardWorksOf({
    packages,
    shard,
    cwd,
    fileTimes,
    targetMilliseconds,
    ...(works === undefined ? {} : { works, }),
    ...(group === undefined ? {} : { group, }),
    needs,
  },)
    .map(function folderOfWork(work: PackageTestWork,): string {
      return work.folder;
    },),),].toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

//endregion Sizing and filling the shards
