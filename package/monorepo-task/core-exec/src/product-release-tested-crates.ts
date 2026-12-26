/**
 Which crates' Rust tests one released product runs, read from a commit.

 The selection is every crate in the released files whose code the product is built from, closed through `path =`
 entries, that the Rust tests check tests.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import { manifestsOf, } from './ci-push-checks-manifest-reads.ts';
import {
  coveredFoldersOf,
  type DependencyGraph,
} from './ci-push-checks-manifests.ts';
import { packageInputsOf, } from './ci-push-checks-plan-package-inputs.ts';
import type { TestableCrates, } from './ci-push-checks-rust-tests-targets.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';
import type { ReleasedProduct, } from './product-release-products.data.ts';

/**
 What one release's crates are, with what the released commit says about them.
 */
export type ProductTestedCrates = {
  /**
   The released commit.
   */
  readonly commit: string;
  /**
   The crates the Rust tests check runs, ordered.
   */
  readonly crates: readonly string[];
  /**
   What the Rust tests check can test at the released commit.
   */
  readonly testable: TestableCrates;
  /**
   The released commit's dependency graph, which the selection closes over.
   */
  readonly graph: DependencyGraph;
};

/**
 The crates one product's release runs the Rust tests of, read from the released commit.

 @param product - the released product

 @param commit - the released commit, which this repository holds

 @param runner - the program every read goes through

 @returns the crates, what the Rust tests check can test, and the dependency graph

 @throws {@link SelectionError} when a crate of the product has its tests run by another check, or when the Rust tests
 check tests no crate of the product

 @example
 ```ts
 await testedCratesOfProduct({ product, commit, runner });
 ```
 */
export async function testedCratesOfProduct({
  product,
  commit,
  runner,
}: {
  readonly product: ReleasedProduct;
  readonly commit: string;
  readonly runner: ProgramRunner;
},): Promise<ProductTestedCrates> {
  /**
   Every manifest the released commit holds.
   */
  const manifests = await manifestsOf({
    commit,
    runner,
  },);
  /**
   What the Rust tests check can test at that commit.
   */
  const { testableCrates, } = await packageInputsOf({
    commit,
    runner,
    namedChecks: '',
    manifests,
  },);
  /**
   Every crate folder whose code is in the released files.
   */
  const built = coveredFoldersOf({
    subjects: product.crateRoots,
    graph: testableCrates.cargoGraph,
  },);
  /**
   The ones whose tests the Rust tests check leaves to another check, whose pass this program does not know to ask for.
   */
  const elsewhere = built.filter(function isLeftOut(folder: string,): boolean {
    return testableCrates.leftOut
      .has(folder,);
  },);
  if (elsewhere.length > 0)
    throw new SelectionError(`the ${product.title} is built from ${elsewhere.join(' ',)}, whose tests the Rust tests check leaves to another check, so its release cannot know whether they passed; product-release-tested-crates.ts has to ask that check`,);
  /**
   Every crate in the released files that the Rust tests check tests.
   */
  const crates = built
    .filter(function isTested(folder: string,): boolean {
      return testableCrates.tested
        .has(folder,);
    },)
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
  if (crates.length === 0)
    throw new SelectionError(`the Rust tests check tests no crate of the ${product.title} at ${commit}, so there is nothing to test; its crate folders are named in product-release-products.data.ts`,);
  return {
    commit,
    crates,
    testable: testableCrates,
    graph: testableCrates.cargoGraph,
  };
}
