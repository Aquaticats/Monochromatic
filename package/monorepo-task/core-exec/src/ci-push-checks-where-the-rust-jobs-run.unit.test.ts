/**
 Which machine a Rust check of the push checks takes: a Namespace machine only where the plan runs on one and the check
 saves enough time there, and then one leg for everything the plan selected.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { closureShardMatrixOf, } from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  RUST_LINT_TIMES_FASTER_ON_NAMESPACE,
  rustLintMillisecondsOf,
  rustLintShardMatrixOf,
  SAVING_THAT_PAYS_MILLISECONDS,
  takesNamespaceMachine,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import { rustTestsShardMatrixOf, } from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 A runner name as Namespace gives it.
 */
const NAMESPACE_RUNNER = 'nsc-runner-0c9o7upvq14gi';

/**
 A runner name as GitHub gives it.
 */
const GITHUB_RUNNER = 'GitHub Actions 1000000001';

/**
 The one leg of a check on a Namespace machine.
 */
const ONE_NAMESPACE_LEG = [{
  shard: 1,
  shards: 1,
  namespace: true,
},];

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
  closureShardMatrixOf,
  rustLintShardMatrixOf,
  rustTestsShardMatrixOf,
].map(async function describeMatrix(matrixOf,): Promise<void> {
  await describe({
    name: matrixOf.name,
    children: [
      it({
        name: 'gives a long selection one leg on a Namespace machine, and several legs on GitHub without that mark',
        fn: async () => {
          /**
           The legs when the plan runs on a Namespace machine.
           */
          const onNamespace: unknown = JSON.parse(matrixOf({
            packages: MANY_CRATES,
            runnerName: NAMESPACE_RUNNER,
          },),);
          expect(onNamespace,).toStrictEqual(ONE_NAMESPACE_LEG,);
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
