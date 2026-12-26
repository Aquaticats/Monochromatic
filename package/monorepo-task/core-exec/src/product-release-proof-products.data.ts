/**
 The products whose release takes only a commit whose suites the push checks passed, with where those suites are.

 A release of one of them publishes only once one run of `push-checks.yml` on `main` has a passed result of every suite
 named here, at the released commit or at a commit those suites read the same (`product-release-proof-search.ts`).

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

/**
 One released product.
 */
export type ReleasedProduct = {
  /**
   The name its release workflow gives it.
   */
  readonly id: string;
  /**
   Plain words for a message.
   */
  readonly title: string;
  /**
   The crate folders its released files are built from. The Rust tests check must have passed them and every crate they
   reach through `path =` entries. Most of that code is in the files; a crate only tests use is among them too, because
   when a test helper is red, what it helped to prove is in doubt.
   */
  readonly crateRoots: readonly string[];
  /**
   The checks of the push checks that run a suite of it which is no crate's own test task, by their ids.
   */
  readonly checkIds: readonly string[];
};

/**
 The products, one entry for each release workflow that asks for proof.
 */
export const RELEASED_PRODUCTS: readonly ReleasedProduct[] = [
  {
    id: 'ide',
    title: 'IDE',
    crateRoots: ['package/ide/app',],
    checkIds: [],
  },
  {
    id: 'music-player',
    title: 'music player',
    crateRoots: [
      'package/music-player/desktop-app',
      'package/music-player/android-app',
    ],
    checkIds: ['music-player-android-app',],
  },
  {
    id: 'system-monitor',
    title: 'system monitor',
    crateRoots: ['package/system-monitor/app',],
    checkIds: [],
  },
];

/**
 The released product of one id.

 @param id - its id

 @returns the product

 @throws Error for an id no released product has

 @example
 ```ts
 releasedProductNamed('ide');
 ```
 */
export function releasedProductNamed(id: string,): ReleasedProduct {
  /**
   The entry of that id.
   */
  const product = RELEASED_PRODUCTS.find(function isNamed(candidate: ReleasedProduct,): boolean {
    return candidate.id === id;
  },);
  if (product === undefined)
    throw new Error(`RELEASED_PRODUCT is ${id}, and product-release-proof-products.data.ts names no such product`,);
  return product;
}
