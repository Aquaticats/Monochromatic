/**
 What the package test kinds check refuses about each Rust crate: one whose format no task checks, one whose Rust tests no
 push check runs, and a task that compiles Rust tests for release without a reason.

 @module
 */

import type { Finding, } from './package-test-kinds-judging.ts';
import type { Repository, } from './package-test-kinds-repository.ts';
import {
  RUST_FORMAT_EXCUSE_KIND,
  rustFormatChecksOf,
} from './package-test-kinds-rust-format.ts';
import {
  RUST_TESTS_FOR_RELEASE_EXCUSE_KIND,
  rustTestsForReleaseOf,
} from './package-test-kinds-rust-test-profile.ts';
import {
  RUST_TESTS_NOT_RUN_EXCUSE_KIND,
  rustCratesWithoutRunTestsOf,
} from './package-test-kinds-rust-tests-run.ts';
import type { CheckoutTree, } from './package-test-kinds-tree.ts';

/**
 Asks the list of excuses about one thing of one package, and marks what it finds as used.
 */
export type Excusing = (asked: {
  readonly folder: string;
  readonly kind: string;
  readonly covers: (name: string,) => boolean;
},) => boolean;

/**
 What an entry that leaves a crate without a format check, or without another system's Clippy, covers: the crate, which
 is all it can name.

 @returns true

 @example
 ```ts
 coversTheCrate(); // true
 ```
 */
export function coversTheCrate(): boolean {
  return true;
}

/**
 Everything refused about the Rust crates.

 @param tree - the checkout

 @param repository - everything read from the tree

 @param excusing - asks the list of excuses

 @returns the findings no entry excuses

 @example
 ```ts
 await rustCrateFindingsOf({ tree, repository, excusing });
 ```
 */
export async function rustCrateFindingsOf({
  tree,
  repository,
  excusing,
}: {
  readonly tree: CheckoutTree;
  readonly repository: Repository;
  readonly excusing: Excusing;
},): Promise<readonly Finding[]> {
  /**
   What is refused.
   */
  const findings: Finding[] = [];
  /**
   The crates no task checks the format of.
   */
  const format = rustFormatChecksOf({ repository, },);
  for (const folder of format.unchecked) {
    if (excusing({
      folder,
      kind: RUST_FORMAT_EXCUSE_KIND,
      covers: coversTheCrate,
    },)) continue;
    findings.push({
      problem: 'no-format-check',
      folder,
      example: format.example,
    },);
  }
  /**
   The crates whose Rust tests no push check runs.
   */
  const withoutRun = await rustCratesWithoutRunTestsOf({
    tree,
    repository,
  },);
  for (const folder of withoutRun) {
    if (excusing({
      folder,
      kind: RUST_TESTS_NOT_RUN_EXCUSE_KIND,
      covers: coversTheCrate,
    },)) continue;
    findings.push({
      problem: 'no-run-rust-tests',
      folder,
    },);
  }
  /**
   The tasks and programs that compile Rust tests for release.
   */
  const forRelease = await rustTestsForReleaseOf({
    tree,
    repository,
  },);
  for (const {
    folder,
    place,
  } of forRelease) {
    if (excusing({
      folder,
      kind: RUST_TESTS_FOR_RELEASE_EXCUSE_KIND,
      covers: function isThatPlace(name,): boolean {
        return name === place;
      },
    },)) continue;
    findings.push({
      problem: 'rust-tests-for-release',
      folder,
      place,
    },);
  }
  return findings;
}
