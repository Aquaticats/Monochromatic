/**
 When the Rust checks end on GitHub's machines and on Namespace machines, longest shard and setup included.

 The shard matrices, shard readers and measured lists decide each end, so the namespace choice compares the same times
 the jobs are built from. A selected package with no measured time counts at its list's default, which the plan names in
 its log line.

 @module
 */

import type { PackageShard, } from './ci-push-checks-per-package-shards.ts';
import {
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER,
} from './ci-push-checks-closure-package-times.data.ts';
import {
  closurePackageMillisecondsOf,
  closureShardFoldersOf,
  closureShardMatrixOf,
  CLOSURE_MEASURED_SETUP_MILLISECONDS,
  CLOSURE_TIMES_FASTER_ON_NAMESPACE,
} from './ci-push-checks-closure-shards.ts';
import {
  legCountOf,
  longestShardEndOf,
  selectedFoldersOf,
  sumOf,
  measuredTimeSourcesOf,
  overTaskLimitOf,
  unmeasuredAssumptionOf,
  type CheckEnds,
} from './ci-push-checks-check-ends-shared.ts';
import { PART_LIMIT_MILLISECONDS, } from './ci-push-checks-package-tests-task.ts';
import {
  crateTestMillisecondsOf,
  RUST_TESTS_SETUP_MILLISECONDS,
  RUST_TESTS_TIMES_FASTER_ON_NAMESPACE,
  rustTestsShardFoldersOf,
  rustTestsShardMatrixOf,
} from './ci-push-checks-rust-tests-shards.ts';
import {
  DEFAULT_CRATE_TEST_MILLISECONDS,
  CRATE_TEST_MILLISECONDS,
} from './ci-push-checks-rust-tests-times.data.ts';
import {
  rustLintMillisecondsOf,
  RUST_LINT_SETUP_MILLISECONDS,
  RUST_LINT_TIMES_FASTER_ON_NAMESPACE,
  RUST_LINT_TIMES_LONGER_IN_A_PART_RUN,
  rustLintShardFoldersOf,
  rustLintShardMatrixOf,
} from './ci-push-checks-rust-lint-shards.ts';
import {
  DEFAULT_RUST_LINT_MILLISECONDS,
  RUST_LINT_MILLISECONDS,
} from './ci-push-checks-rust-lint-times.data.ts';
import { namespaceMachineCountOf, } from './ci-push-checks-where-the-rust-jobs-run.ts';

/**
 One crate's measured tests time.

 @param folder - the crate folder

 @returns the time in milliseconds
 */
function crateMillisecondsOf(folder: string,): number {
  return crateTestMillisecondsOf(folder,);
}

/**
 One crate's measured lint time.

 @param folder - the crate folder

 @returns the time in milliseconds
 */
function lintMillisecondsOf(folder: string,): number {
  return rustLintMillisecondsOf({ folder, },);
}

/**
 One package's measured closure time.

 @param folder - the package folder

 @returns the time in milliseconds
 */
function closureMillisecondsOf(folder: string,): number {
  return closurePackageMillisecondsOf({ folder, },);
}

/**
 When the Rust tests check ends on both machines.

 @param packages - the plan's crate list

 @param canTakeNamespace - whether this run may send the check to Namespace machines

 @returns the check's ends and assumptions

 @example
 ```ts
 rustTestsEndsOf({ packages: 'package/or-throw/core-rust', canTakeNamespace: true });
 ```
 */
export function rustTestsEndsOf({
  packages,
  canTakeNamespace,
}: {
  readonly packages: string;
  readonly canTakeNamespace: boolean;
},): CheckEnds {
  /**
   The selected crates.
   */
  const folders = selectedFoldersOf({ packages, },);
  /**
   What the crates are estimated to take one after another on GitHub.
   */
  const estimated = sumOf({
    items: folders,
    millisecondsOf: crateMillisecondsOf,
  },);
  /**
   The GitHub matrix's shard count.
   */
  const githubShards = legCountOf(rustTestsShardMatrixOf({
    packages,
    takesNamespaceMachine: false,
  },),);
  return {
    githubEndMilliseconds: longestShardEndOf({
      shards: githubShards,
      setupMilliseconds: RUST_TESTS_SETUP_MILLISECONDS,
      workOfShard: function workOf(shard: PackageShard,): number {
        return sumOf({
          items: rustTestsShardFoldersOf({
            packages,
            shard,
          },),
          millisecondsOf: crateMillisecondsOf,
        },);
      },
    },),
    ...(canTakeNamespace
      ? {
        namespaceEndMilliseconds: longestShardEndOf({
          shards: namespaceMachineCountOf({
            estimatedMilliseconds: estimated,
            timesFaster: RUST_TESTS_TIMES_FASTER_ON_NAMESPACE,
            takesNamespaceMachine: true,
            packageCount: folders.length,
          },),
          setupMilliseconds: RUST_TESTS_SETUP_MILLISECONDS,
          workOfShard: function namespaceWorkOf(shard: PackageShard,): number {
            return sumOf({
              items: rustTestsShardFoldersOf({
                packages,
                shard,
              },),
              millisecondsOf: crateMillisecondsOf,
            },) / RUST_TESTS_TIMES_FASTER_ON_NAMESPACE;
          },
        },),
      }
      : {}),
    assumptions: unmeasuredAssumptionOf({
      id: 'rust-tests',
      items: folders,
      measured: CRATE_TEST_MILLISECONDS,
      defaultMilliseconds: DEFAULT_CRATE_TEST_MILLISECONDS,
    },),
    sources: measuredTimeSourcesOf({
      id: 'rust-tests',
      list: 'rust-tests',
      items: folders,
      measured: CRATE_TEST_MILLISECONDS,
      defaultMilliseconds: DEFAULT_CRATE_TEST_MILLISECONDS,
    },),
    overTaskLimit: overTaskLimitOf({
      items: folders,
      millisecondsOf: crateMillisecondsOf,
      limitMilliseconds: PART_LIMIT_MILLISECONDS,
    },),
  };
}

/**
 When the Rust lint check ends on both machines.

 @param packages - the plan's crate list

 @param canTakeNamespace - whether this run may send the check to Namespace machines

 @returns the check's ends and assumptions

 @example
 ```ts
 rustLintEndsOf({ packages: 'package/or-throw/core-rust', canTakeNamespace: true });
 ```
 */
export function rustLintEndsOf({
  packages,
  canTakeNamespace,
}: {
  readonly packages: string;
  readonly canTakeNamespace: boolean;
},): CheckEnds {
  /**
   The selected crates.
   */
  const folders = selectedFoldersOf({ packages, },);
  /**
   What the crates are estimated to take one after another on a part run.
   */
  const estimated = sumOf({
    items: folders,
    millisecondsOf: lintMillisecondsOf,
  },) * RUST_LINT_TIMES_LONGER_IN_A_PART_RUN;
  /**
   The GitHub matrix's shard count.
   */
  const githubShards = legCountOf(rustLintShardMatrixOf({
    packages,
    takesNamespaceMachine: false,
  },),);
  return {
    githubEndMilliseconds: longestShardEndOf({
      shards: githubShards,
      setupMilliseconds: RUST_LINT_SETUP_MILLISECONDS,
      workOfShard: function workOf(shard: PackageShard,): number {
        return sumOf({
          items: rustLintShardFoldersOf({
            packages,
            shard,
          },),
          millisecondsOf: lintMillisecondsOf,
        },) * RUST_LINT_TIMES_LONGER_IN_A_PART_RUN;
      },
    },),
    ...(canTakeNamespace
      ? {
        namespaceEndMilliseconds: longestShardEndOf({
          shards: namespaceMachineCountOf({
            estimatedMilliseconds: estimated,
            timesFaster: RUST_LINT_TIMES_FASTER_ON_NAMESPACE,
            takesNamespaceMachine: true,
            packageCount: folders.length,
          },),
          setupMilliseconds: RUST_LINT_SETUP_MILLISECONDS,
          workOfShard: function namespaceWorkOf(shard: PackageShard,): number {
            return (sumOf({
              items: rustLintShardFoldersOf({
                packages,
                shard,
              },),
              millisecondsOf: lintMillisecondsOf,
            },) * RUST_LINT_TIMES_LONGER_IN_A_PART_RUN) / RUST_LINT_TIMES_FASTER_ON_NAMESPACE;
          },
        },),
      }
      : {}),
    assumptions: unmeasuredAssumptionOf({
      id: 'rust-lint',
      items: folders,
      measured: RUST_LINT_MILLISECONDS,
      defaultMilliseconds: DEFAULT_RUST_LINT_MILLISECONDS,
    },),
    sources: measuredTimeSourcesOf({
      id: 'rust-lint',
      list: 'rust-lint',
      items: folders,
      measured: RUST_LINT_MILLISECONDS,
      defaultMilliseconds: DEFAULT_RUST_LINT_MILLISECONDS,
    },),
    overTaskLimit: overTaskLimitOf({
      items: folders,
      millisecondsOf: lintMillisecondsOf,
      limitMilliseconds: PART_LIMIT_MILLISECONDS,
    },),
  };
}

/**
 When the closure rule check ends on both machines.

 @param packages - the plan's package list

 @param canTakeNamespace - whether this run may send the check to Namespace machines

 @returns the check's ends and assumptions

 @example
 ```ts
 closureRustEndsOf({ packages: 'package/wg/cli', canTakeNamespace: true });
 ```
 */
export function closureRustEndsOf({
  packages,
  canTakeNamespace,
}: {
  readonly packages: string;
  readonly canTakeNamespace: boolean;
},): CheckEnds {
  /**
   The selected packages.
   */
  const folders = selectedFoldersOf({ packages, },);
  /**
   What the packages are estimated to take one after another.
   */
  const estimated = sumOf({
    items: folders,
    millisecondsOf: closureMillisecondsOf,
  },);
  /**
   The GitHub matrix's shard count.
   */
  const githubShards = legCountOf(closureShardMatrixOf({
    packages,
    takesNamespaceMachine: false,
  },),);
  return {
    githubEndMilliseconds: longestShardEndOf({
      shards: githubShards,
      setupMilliseconds: CLOSURE_MEASURED_SETUP_MILLISECONDS,
      workOfShard: function workOf(shard: PackageShard,): number {
        return sumOf({
          items: closureShardFoldersOf({
            packages,
            shard,
          },),
          millisecondsOf: closureMillisecondsOf,
        },);
      },
    },),
    ...(canTakeNamespace
      ? {
        namespaceEndMilliseconds: CLOSURE_MEASURED_SETUP_MILLISECONDS
          + (estimated / CLOSURE_TIMES_FASTER_ON_NAMESPACE),
      }
      : {}),
    assumptions: unmeasuredAssumptionOf({
      id: 'closure-rust',
      items: folders,
      measured: CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER,
      defaultMilliseconds: CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
    },),
    sources: measuredTimeSourcesOf({
      id: 'closure-rust',
      list: 'closure-packages',
      items: folders,
      measured: CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER,
      defaultMilliseconds: CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
    },),
    overTaskLimit: overTaskLimitOf({
      items: folders,
      millisecondsOf: closureMillisecondsOf,
      limitMilliseconds: PART_LIMIT_MILLISECONDS,
    },),
  };
}
