/**
 Which machine a Rust check of the push checks takes: a Namespace machine only where the plan runs on one and the check
 saves enough time there, two when the time expected there is above ten minutes, and the crates cut over those machines.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { closureShardMatrixOf, } from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  namespaceMachineCountOf,
  RUST_LINT_TIMES_FASTER_ON_NAMESPACE,
  RUST_LINT_TIMES_LONGER_IN_A_PART_RUN,
  rustLintMillisecondsOf,
  rustLintShardFoldersOf,
  rustLintShardMatrixOf,
  SAVING_THAT_PAYS_MILLISECONDS,
  SECOND_MACHINE_MILLISECONDS,
  takesNamespaceMachine,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import {
  DEFAULT_CRATE_TEST_MILLISECONDS,
  RUST_TESTS_TIMES_FASTER_ON_NAMESPACE,
  rustTestsShardFoldersOf,
  rustTestsShardMatrixOf,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 A runner name as Namespace gives it.
 */
const NAMESPACE_RUNNER = 'nsc-runner-0c9o7upvq14gi';

/**
 A runner name as GitHub gives it.
 */
const GITHUB_RUNNER = 'GitHub Actions 1000000001';

/**
 The one leg of a check on one Namespace machine.
 */
const ONE_NAMESPACE_LEG = [{
  shard: 1,
  shards: 1,
  namespace: true,
},];

/**
 The two legs of a check on two Namespace machines.
 */
const TWO_NAMESPACE_LEGS = [
  {
    shard: 1,
    shards: 2,
    namespace: true,
  },
  {
    shard: 2,
    shards: 2,
    namespace: true,
  },
];

/**
 Crates nobody measured, enough that each check takes hours of one GitHub machine after another.
 */
const MANY_CRATES = Array.from(
  { length: 400, },
  function crateAt(
    _value: unknown,
    at: number,
  ): string {
    return `package/p-${String(at,)}/core`;
  },
)
  .join(' ',);

/**
 The measured time of a crate no list names, as one part of a lint list.
 */
const LINT_DEFAULT_MILLISECONDS = rustLintMillisecondsOf({ folder: 'package/no-run/core', },);

/**
 The crates whose lint time on one Namespace machine is below ten minutes, and those above it.
 */
const LINT_CRATES_BELOW = Math.floor(
  (SECOND_MACHINE_MILLISECONDS * RUST_LINT_TIMES_FASTER_ON_NAMESPACE)
    / (LINT_DEFAULT_MILLISECONDS * RUST_LINT_TIMES_LONGER_IN_A_PART_RUN),
) - 1;
/**
 The crates whose lint time on one Namespace machine is above ten minutes.
 */
const LINT_CRATES_ABOVE = LINT_CRATES_BELOW + 2;

/**
 The crates whose test time on one Namespace machine is below ten minutes, and those above it.
 */
const TEST_CRATES_BELOW = Math.floor(
  (SECOND_MACHINE_MILLISECONDS * RUST_TESTS_TIMES_FASTER_ON_NAMESPACE) / DEFAULT_CRATE_TEST_MILLISECONDS,
) - 1;
/**
 The crates whose test time on one Namespace machine is above ten minutes.
 */
const TEST_CRATES_ABOVE = TEST_CRATES_BELOW + 2;

/**
 Some crates no measured list names, each folder unique.

 @param count - how many crates to name

 @returns their space-separated folders

 @example
 ```ts
 cratesOf(2); // 'package/p-0/core package/p-1/core'
 ```
 */
function cratesOf(count: number,): string {
  return Array.from(
    { length: count, },
    function crateAt(
      _value: unknown,
      at: number,
    ): string {
      return `package/p-${String(at,)}/core`;
    },
  )
    .join(' ',);
}

/**
 The parsed legs a check's matrix holds.

 @param matrixOf - the check's matrix function

 @param packages - the plan's package list

 @returns the matrix's legs, as JSON parsed

 @example
 ```ts
 namespaceLegsOf({ matrixOf: rustLintShardMatrixOf, packages: cratesOf(3) });
 ```
 */
function namespaceLegsOf({
  matrixOf,
  packages,
}: {
  readonly matrixOf: (input: { readonly packages: string; readonly runnerName: string; },) => string;
  readonly packages: string;
},): unknown {
  return JSON.parse(matrixOf({
    packages,
    runnerName: NAMESPACE_RUNNER,
  },),);
}

/**
 The folders a check's matrix legs cover, read through its shard reader.

 @param matrixOf - the check's matrix function

 @param foldersOf - the check's shard reader

 @param packages - the plan's package list

 @returns every folder of every leg, in leg order

 @example
 ```ts
 await cratesInLegsOf({ matrixOf: rustLintShardMatrixOf, foldersOf: rustLintShardFoldersOf, packages: cratesOf(3) });
 ```
 */
function cratesInLegsOf({
  matrixOf,
  foldersOf,
  packages,
}: {
  readonly matrixOf: (input: { readonly packages: string; readonly runnerName: string; },) => string;
  readonly foldersOf: (input: {
    readonly packages: string;
    readonly shard: { readonly index: number; readonly total: number };
  },) => readonly string[];
  readonly packages: string;
},): readonly string[] {
  /**
   The legs the matrix holds.
   */
  const legs = JSON.parse(matrixOf({
    packages,
    runnerName: NAMESPACE_RUNNER,
  },),) as readonly {
    readonly shard: number;
    readonly shards: number;
  }[];
  return legs.flatMap(function foldersOfLeg(leg,): readonly string[] {
    return foldersOf({
      packages,
      shard: {
        index: leg.shard,
        total: leg.shards,
      },
    },);
  },);
}

await describe({
  name: takesNamespaceMachine.name,
  children: [
    it({
      name: 'takes one from the saving that pays on, and none for a millisecond less',
      fn: async () => {
        /**
         The work of which a machine twice as fast saves exactly the time that pays.
         */
        const estimatedMilliseconds = SAVING_THAT_PAYS_MILLISECONDS * 2;
        expect(takesNamespaceMachine({
          estimatedMilliseconds,
          timesFaster: 2,
          runnerName: NAMESPACE_RUNNER,
        },),).toBe(true,);
        expect(takesNamespaceMachine({
          estimatedMilliseconds: estimatedMilliseconds - 2,
          timesFaster: 2,
          runnerName: NAMESPACE_RUNNER,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'takes none when the plan runs on a GitHub machine or on one without a name',
      fn: async () => {
        for (const runnerName of [GITHUB_RUNNER, '',]) {
          expect(takesNamespaceMachine({
            estimatedMilliseconds: SAVING_THAT_PAYS_MILLISECONDS * 100,
            timesFaster: 2,
            runnerName,
          },),).toBe(false,);
        }
      },
    },),
  ],
},);

await describe({
  name: namespaceMachineCountOf.name,
  children: [
    it({
      name: 'takes one below ten expected minutes and two above it',
      fn: async () => {
        expect(namespaceMachineCountOf({
          estimatedMilliseconds: SECOND_MACHINE_MILLISECONDS * 4,
          timesFaster: 4,
          runnerName: NAMESPACE_RUNNER,
          packageCount: 10,
        },),).toBe(1,);
        expect(namespaceMachineCountOf({
          estimatedMilliseconds: (SECOND_MACHINE_MILLISECONDS * 4) + 4,
          timesFaster: 4,
          runnerName: NAMESPACE_RUNNER,
          packageCount: 10,
        },),).toBe(2,);
      },
    },),
    it({
      name: 'takes none on GitHub and one for a single crate that alone would expect two machines',
      fn: async () => {
        expect(namespaceMachineCountOf({
          estimatedMilliseconds: SECOND_MACHINE_MILLISECONDS * 40,
          timesFaster: 4,
          runnerName: GITHUB_RUNNER,
          packageCount: 400,
        },),).toBe(0,);
        expect(namespaceMachineCountOf({
          estimatedMilliseconds: SECOND_MACHINE_MILLISECONDS * 40,
          timesFaster: 4,
          runnerName: NAMESPACE_RUNNER,
          packageCount: 1,
        },),).toBe(1,);
      },
    },),
  ],
},);

await describe({
  name: `${rustLintShardMatrixOf.name} on Namespace machines`,
  children: [
    it({
      name: 'keeps one machine below ten expected minutes and takes two above it',
      fn: async () => {
        expect(namespaceLegsOf({
          matrixOf: rustLintShardMatrixOf,
          packages: cratesOf(LINT_CRATES_BELOW,),
        },),).toStrictEqual(ONE_NAMESPACE_LEG,);
        expect(namespaceLegsOf({
          matrixOf: rustLintShardMatrixOf,
          packages: cratesOf(LINT_CRATES_ABOVE,),
        },),).toStrictEqual(TWO_NAMESPACE_LEGS,);
      },
    },),
    it({
      name: 'puts every crate in exactly one leg',
      fn: async () => {
        /**
         The crates of one plan.
         */
        const packages = cratesOf(LINT_CRATES_ABOVE * 2,);
        expect(cratesInLegsOf({
          matrixOf: rustLintShardMatrixOf,
          foldersOf: rustLintShardFoldersOf,
          packages,
        },).toSorted(),).toStrictEqual(packages.split(' ',)
          .toSorted(),);
      },
    },),
  ],
},);

await describe({
  name: `${rustTestsShardMatrixOf.name} on Namespace machines`,
  children: [
    it({
      name: 'keeps one machine below ten expected minutes and takes two above it',
      fn: async () => {
        expect(namespaceLegsOf({
          matrixOf: rustTestsShardMatrixOf,
          packages: cratesOf(TEST_CRATES_BELOW,),
        },),).toStrictEqual(ONE_NAMESPACE_LEG,);
        expect(namespaceLegsOf({
          matrixOf: rustTestsShardMatrixOf,
          packages: cratesOf(TEST_CRATES_ABOVE,),
        },),).toStrictEqual(TWO_NAMESPACE_LEGS,);
      },
    },),
    it({
      name: 'puts every crate in exactly one leg, and a crate that needs a machine alone in one leg',
      fn: async () => {
        /**
         The crates of one plan, with a crate whose needs make it run alone.
         */
        const alone = 'package/podman/lean';
        /**
         The plan's package list.
         */
        const packages = `${cratesOf(TEST_CRATES_ABOVE * 2,)} ${alone}`;
        /**
         Every folder the legs cover.
         */
        const placed = cratesInLegsOf({
          matrixOf: rustTestsShardMatrixOf,
          foldersOf: rustTestsShardFoldersOf,
          packages,
        },);
        expect(placed.toSorted(),).toStrictEqual(packages.split(' ',)
          .toSorted(),);
        expect(placed.filter(function isAlone(folder: string,): boolean {
          return folder === alone;
        },).length,).toBe(1,);
      },
    },),
  ],
},);

await describe({
  name: `${rustLintShardMatrixOf.name} for a part of the crates`,
  children: [
    it({
      name: 'counts them longer than the list says, which comes from runs over every crate',
      fn: async () => {
        /**
         Crates no list names, so each has the same time.
         */
        const crates = MANY_CRATES.split(' ',);
        /**
         The time of each.
         */
        const listed = rustLintMillisecondsOf({ folder: crates[0] ?? '', },);
        /**
         The most crates whose saving does not pay by the list alone.
         */
        const tooFewByTheList = crates.findIndex(function paysWithThisOne(
          _folder: string,
          at: number,
        ): boolean {
          return takesNamespaceMachine({
            estimatedMilliseconds: listed * (at + 1),
            timesFaster: RUST_LINT_TIMES_FASTER_ON_NAMESPACE,
            runnerName: NAMESPACE_RUNNER,
          },);
        },);
        /**
         The legs of that many crates.
         */
        const matrix = rustLintShardMatrixOf({
          packages: crates.slice(
            0,
            tooFewByTheList,
          )
            .join(' ',),
          runnerName: NAMESPACE_RUNNER,
        },);
        /**
         The same, read.
         */
        const legs: unknown = JSON.parse(matrix,);
        expect(legs,).toStrictEqual(ONE_NAMESPACE_LEG,);
      },
    },),
  ],
},);

await Promise.all([
  {
    matrixOf: closureShardMatrixOf,
    namespaceLegs: ONE_NAMESPACE_LEG,
  },
  {
    matrixOf: rustLintShardMatrixOf,
    namespaceLegs: TWO_NAMESPACE_LEGS,
  },
  {
    matrixOf: rustTestsShardMatrixOf,
    namespaceLegs: TWO_NAMESPACE_LEGS,
  },
].map(async function describeMatrix({ matrixOf, namespaceLegs, },): Promise<void> {
  await describe({
    name: matrixOf.name,
    children: [
      it({
        name: 'gives a long selection its Namespace legs, and several legs on GitHub without that mark',
        fn: async () => {
          /**
           The legs when the plan runs on a Namespace machine.
           */
          const onNamespace: unknown = JSON.parse(matrixOf({
            packages: MANY_CRATES,
            runnerName: NAMESPACE_RUNNER,
          },),);
          expect(onNamespace,).toStrictEqual(namespaceLegs,);
          /**
           The legs of the same selection when the plan runs on a GitHub machine.
           */
          const onGitHub = JSON.parse(matrixOf({
            packages: MANY_CRATES,
            runnerName: GITHUB_RUNNER,
          },),) as readonly object[];
          expect(onGitHub.length,).toBeGreaterThan(1,);
          for (const leg of onGitHub) expect(Object.keys(leg,),).toStrictEqual(['shard', 'shards',],);
        },
      },),
      it({
        name: 'leaves an empty and a short selection on GitHub',
        fn: async () => {
          for (const packages of ['', 'package/or-throw/core-rust',]) {
            expect(matrixOf({
              packages,
              runnerName: NAMESPACE_RUNNER,
            },),).toBe('[{"shard":1,"shards":1}]',);
          }
        },
      },),
    ],
  },);
},),);
