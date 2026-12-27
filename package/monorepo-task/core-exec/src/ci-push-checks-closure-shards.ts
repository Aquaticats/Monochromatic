/**
 Sharding for the closure rule check: how many matrix jobs a run starts from the measured package times, and the
 matrix the workflow expands.

 The packages of one shard run in a bounded pool, families beside each other and the packages of one family one after
 another in a Cargo target folder of the family's own. The packages of one folder below `package/`, such as the crates of
 `package/git-policy`, depend on much the same, so a family that fits one leg stays together: split over shards, each
 shard compiles those dependencies again. A family whose listed time beside the shared build a cut repeats is past what
 a leg aims for is cut into its largest crate against the rest, and the parts are filled longest first onto the lightest
 shard.

 @module
 */

import {
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER,
} from './ci-push-checks-closure-package-times.data.ts';
import {
  longestFirstShardFoldersOf,
  namespaceMachineMatrix,
  shardCountOfWork,
  shardMatrixOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import { takesNamespaceMachine, } from './ci-push-checks-where-the-rust-jobs-run.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for, one third of a 60-minute target beside the job's 90-minute limit.
 */
export const CLOSURE_SHARD_TARGET_MILLISECONDS: number = 1_200_000;

/**
 The wall time one shard aims for while GitHub has machines to spare. In push run 52049689372 of 2026-12-27 UTC the
 closure rule ran on one machine for 849 seconds and ended last, 205 seconds after the longest other check, and no job had
 waited more than 32 seconds for a machine.
 */
export const CLOSURE_SHORT_SHARD_TARGET_MILLISECONDS: number = 600_000;

/**
 The most shards a run starts to reach the shorter time. A run starts six shards of the TypeScript tests and three of the
 Android app beside about eight other jobs, and GitHub runs 20 jobs at once.
 */
export const CLOSURE_SHARDS_WHILE_MACHINES_ARE_FREE: number = 2;

/**
 The time one shard spends before its first package is checked: checkout, system libraries, tool install and the warm
 run, which builds the rule's library and the Dylint driver. The three shards of GitHub Actions run 51794114335 on
 2026-12-25 took 156, 185 and 372 seconds, the longest of them preparing `package-paused/terminal/app`.
 */
export const CLOSURE_MEASURED_SETUP_MILLISECONDS: number = 180_000;

/**
 The time the shared crates of a cut family, `package/git-policy/cli` and its dependencies, take to build again on the
 leg that takes the larger crate: about 30 seconds on a GitHub machine. Push run 52093709795 of 2026-12-27 UTC checked
 `cli.mutation` alone in 309.4 seconds against its 415.95 seconds warm in run 52077064578, whose warm Cargo builds ran
 1.44 times slower than this run's, leaving the shared build a small share of the check.
 */
export const CLOSURE_CUT_FAMILY_SHARED_BUILD_MILLISECONDS: number = 30_000;

/**
 How many times faster one Namespace machine of 16 processors checks packages than the list of GitHub's measured times
 says. Run 51983480556 checked all 80 packages in 598 seconds with six families beside each other on one machine of 16
 processors and 32 GiB, where the list sums to 2,659 seconds and the sequential run 51970761269 took 835 seconds. It is
 4.45 times faster than the list, rounded down to four; it is 1.40 times faster than the sequential run and did not reach
 the two times the task asked for.
 */
export const CLOSURE_TIMES_FASTER_ON_NAMESPACE: number = 4;

//endregion The measured shard sizing

//region Sizing the shards

/**
 The estimated closure check time of one Rust package folder.

 @param folder - repository-relative package folder

 @returns estimated milliseconds, from the measured table or the small-package default

 @example
 ```ts
 closurePackageMillisecondsOf({ folder: 'package/git-policy/cli' }); // 235000
 ```
 */
export function closurePackageMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER[folder] ?? CLOSURE_MEASURED_PACKAGE_MILLISECONDS;
}

/**
 The package folders a space-separated plan package list names, without repeats and sorted by path.

 @param packages - the plan's package list

 @returns each named folder once, sorted by path

 @example
 ```ts
 selectedFoldersOf({ packages: 'package/b/core package/a/core package/b/core' }); // ['package/a/core', 'package/b/core']
 ```
 */
function selectedFoldersOf({ packages, }: { readonly packages: string; },): readonly string[] {
  /**
   The named folders, each kept once.
   */
  const unique = [...new Set(packages.split(' ',)
    .filter(function hasText(folder: string,): boolean {
      return folder !== '';
    },),),];
  return unique.toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

/**
 One folder's measured check time, as the shared assignment reads it.

 @param folder - the package folder

 @returns the time in milliseconds

 @example
 ```ts
 millisecondsOfClosureFolder('package/wg/cli-quicker-exempt');
 ```
 */
function millisecondsOfClosureFolder(folder: string,): number {
  return closurePackageMillisecondsOf({ folder, },);
}

/**
 The family a Rust package folder belongs to: the folder below `package/` that holds it.

 @param folder - the package folder

 @returns the family, such as `package/git-policy`

 @example
 ```ts
 closureFamilyOf('package/git-policy/cli'); // 'package/git-policy'
 ```
 */
export function closureFamilyOf(folder: string,): string {
  /**
   The folder's first two segments, such as `package` and `git-policy`.
   */
  const segments = folder.split(
    '/',
    2,
  );
  return segments.join('/',);
}

/**
 One family of packages the pool checks, one package after another.
 */
export type ClosureFamilyItem = {
  readonly family: string;
  readonly folders: readonly string[];
};

/**
 One family or part of a cut family the shard assignment places.
 */
type ClosureShardPart = {
  readonly key: string;
  readonly folders: readonly string[];
  readonly milliseconds: number;
};

/**
 How long one family's packages take one after another, by their listed times.

 @param item - the family and its folders

 @returns the time in milliseconds

 @example
 ```ts
 familyMillisecondsOf({ family: 'package/a', folders: ['package/a/core'] });
 ```
 */
function familyMillisecondsOf(item: ClosureFamilyItem,): number {
  /**
   The family's packages.
   */
  const { folders, } = item;
  return folders.reduce(
    function addPackage(
      total: number,
      folder: string,
    ): number {
      return total + closurePackageMillisecondsOf({ folder, },);
    },
    0,
  );
}

/**
 The families of some packages, the one with the longest listed time first, so that it does not run on alone at the end
 of a leg that checks several families at once.

 @param folders - the package folders

 @returns each family with its folders in the order given

 @example
 ```ts
 closureFamiliesOf({ folders: ['package/a/core', 'package/a/cli'] }); // [{ family: 'package/a', folders: [...] }]
 ```
 */
export function closureFamiliesOf({ folders, }: { readonly folders: readonly string[]; },): readonly ClosureFamilyItem[] {
  /**
   The families, each with its folders in the order given.
   */
  const families = Map.groupBy(
    folders,
    closureFamilyOf,
  );
  return [...families.entries(),]
    .map(function familyItem(entry: readonly [
      string,
      readonly string[],
    ],): ClosureFamilyItem {
      /**
       The family name and its folders.
       */
      const [family, familyFolders,] = entry;
      return {
        family,
        folders: familyFolders,
      };
    },)
    .toSorted(function longerFirst(
      left: ClosureFamilyItem,
      right: ClosureFamilyItem,
    ): number {
      return familyMillisecondsOf(right,) - familyMillisecondsOf(left,);
    },);
}

/**
 The selected package folders, grouped by the folder below `package/` that holds them.

 @param packages - the plan's package list

 @returns each family, such as `package/git-policy`, with its folders sorted by path

 @example
 ```ts
 familiesOf({ packages: 'package/a/cli package/b/core package/a/core' });
 // Map { 'package/a' => ['package/a/cli', 'package/a/core'], 'package/b' => ['package/b/core'] }
 ```
 */
function familiesOf({ packages, }: { readonly packages: string; },): ReadonlyMap<string, readonly string[]> {
  return Map.groupBy(
    selectedFoldersOf({ packages, },),
    closureFamilyOf,
  );
}

/**
 The parts the shard assignment places: each family that fits a leg whole, and a longer family as its largest crate
 against the rest, with the shared build the cut repeats counted again in the rest's part.

 @param packages - the plan's package list

 @returns one part per family, or two for a family the cut divides

 @example
 ```ts
 shardPartsOf({ packages: 'package/a/core' }); // [{ key: 'package/a', folders: ['package/a/core'], milliseconds: 20000 }]
 ```
 */
function shardPartsOf({ packages, }: { readonly packages: string; },): readonly ClosureShardPart[] {
  /**
   The parts, one per family or two for a long family.
   */
  const parts: ClosureShardPart[] = [];
  for (const [family, folders,] of familiesOf({ packages, },)) {
    /**
     The listed time of the family's crates together.
     */
    let total = 0;
    /**
     The crate with the longest listed time.
     */
    let largest = folders[0] ?? '';
    /**
     The longest listed time of one crate.
     */
    let largestMilliseconds = 0;
    for (const folder of folders) {
      /**
       The listed time of this crate.
       */
      const milliseconds = millisecondsOfClosureFolder(folder,);
      total += milliseconds;
      if (milliseconds > largestMilliseconds) {
        largest = folder;
        largestMilliseconds = milliseconds;
      }
    }
    if (true
      || (folders.length < 2)
      || ((total + CLOSURE_CUT_FAMILY_SHARED_BUILD_MILLISECONDS) <= CLOSURE_SHORT_SHARD_TARGET_MILLISECONDS)) {
      parts.push({
        key: family,
        folders,
        milliseconds: total,
      },);
      continue;
    }
    parts.push(
      {
        key: `${family}#largest`,
        folders: [largest,],
        milliseconds: largestMilliseconds,
      },
      {
        key: `${family}#rest`,
        folders: folders.filter(function isNotLargest(folder: string,): boolean {
          return folder !== largest;
        },),
        milliseconds: (total - largestMilliseconds) + CLOSURE_CUT_FAMILY_SHARED_BUILD_MILLISECONDS,
      },
    );
  }
  return parts;
}

/**
 The package folders one matrix leg checks.

 The step that installs the system libraries and the step that checks the packages both ask here, so a leg installs
 what its own packages need and nothing else.

 @param packages - the plan's package list

 @param shard - the matrix leg

 @returns the leg's folders, sorted and kept once each

 @example
 ```ts
 closureShardFoldersOf({ packages: 'package/b/core package/a/core', shard: { index: 1, total: 2 } }); // ['package/a/core']
 ```
 */
export function closureShardFoldersOf({
  packages,
  shard,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
},): readonly string[] {
  /**
   The parts of the selection the shard assignment places.
   */
  const parts = shardPartsOf({ packages, },);
  /**
   Each part by the key the assignment names it with.
   */
  const partByKey = new Map(parts.map(function keyed(part: ClosureShardPart,): readonly [
    string,
    ClosureShardPart,
  ] {
    return [
      part.key,
      part,
    ];
  },),);
  /**
   The part keys this leg takes.
   */
  const taken = longestFirstShardFoldersOf({
    folders: parts.map(function keyOfPart(part: ClosureShardPart,): string {
      return part.key;
    },),
    shard,
    millisecondsOf: function millisecondsOfPart(key: string,): number {
      /**
       The part the key names.
       */
      const part = partByKey.get(key,);
      if (part === undefined) return 0;
      return part.milliseconds;
    },
  },);
  return taken
    .flatMap(function foldersOfPart(key: string,): readonly string[] {
      /**
       The part the key names.
       */
      const part = partByKey.get(key,);
      if (part === undefined) return [];
      return part.folders;
    },)
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

/**
 The estimated check time of one selected package list.

 @param packages - the plan's package list

 @returns the estimated milliseconds

 @example
 ```ts
 estimatedMillisecondsOf({ packages: 'package/wg/cli-quicker-exempt' }); // 1000
 ```
 */
function estimatedMillisecondsOf({ packages, }: { readonly packages: string; },): number {
  /**
   The total so far.
   */
  let total = 0;
  for (const folder of selectedFoldersOf({ packages, },)) {
    total += closurePackageMillisecondsOf({ folder, },);
  }
  return total;
}

/**
 How many shards one run's selected packages need, from the measured package times.

 An empty list gets one placeholder shard, because GitHub refuses an empty matrix before the job's condition can skip it.

 @param packages - the plan's package list, or empty when nothing is selected

 @returns at least one shard

 @example
 ```ts
 closureShardCountOf({ packages: '' }); // 1
 ```
 */
export function closureShardCountOf({ packages, }: { readonly packages: string; },): number {
  /**
   What the selected packages are estimated to take.
   */
  const estimated = estimatedMillisecondsOf({ packages, },);
  /**
   The selection's parts: a shard takes whole parts, so more shards than parts would leave one with nothing to check,
   which fails.
   */
  const parts = shardPartsOf({ packages, },);
  /**
   How many shards the selection needs so that each ends in the given time.

   @param target - the wall time a shard aims for, in milliseconds

   @returns at least one shard, and no more than there are families

   @example
   ```ts
   shardsAimingFor(CLOSURE_SHARD_TARGET_MILLISECONDS);
   ```
   */
  function shardsAimingFor(target: number,): number {
    return shardCountOfWork({
      estimatedMilliseconds: estimated,
      targetMilliseconds: target,
      setupMilliseconds: CLOSURE_MEASURED_SETUP_MILLISECONDS,
      packageCount: parts.length,
    },);
  }
  return Math.max(
    shardsAimingFor(CLOSURE_SHARD_TARGET_MILLISECONDS,),
    Math.min(
      shardsAimingFor(CLOSURE_SHORT_SHARD_TARGET_MILLISECONDS,),
      CLOSURE_SHARDS_WHILE_MACHINES_ARE_FREE,
    ),
  );
}

/**
 The matrix a workflow's `fromJSON` reads for the closure shards.

 @param packages - the plan's package list, or empty when nothing is selected

 @param runnerName - the name of the runner the plan runs on, or empty for a GitHub machine

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 closureShardMatrixOf({ packages: 'package/wg/cli-quicker-exempt' });
 // '[{"shard":1,"shards":1}]'
 ```
 */
export function closureShardMatrixOf({
  packages,
  runnerName = '',
}: {
  readonly packages: string;
  readonly runnerName?: string;
},): string {
  if (takesNamespaceMachine({
    estimatedMilliseconds: estimatedMillisecondsOf({ packages, },),
    timesFaster: CLOSURE_TIMES_FASTER_ON_NAMESPACE,
    runnerName,
  },)) return namespaceMachineMatrix();
  return shardMatrixOf({ shards: closureShardCountOf({ packages, },), },);
}

//endregion Sizing the shards
