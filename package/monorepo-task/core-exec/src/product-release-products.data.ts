/**
 The products whose releases run their own Rust tests or speed tasks, with the crate folders each is built from.

 The IDE release tests `package/ide/app` and every crate it reaches through `path =` entries. The music player's release
 tests `package/music-player/desktop-app` and `package/music-player/android-app` and every crate they reach; its Android
 host checks run in the Android job before the release key is read.

 Imports only `node:` modules and sibling files that do, because the release jobs run it with the runner's own Node.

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
};

/**
 The products, one entry for each release workflow that runs Rust tests.
 */
export const RELEASED_PRODUCTS: readonly ReleasedProduct[] = [
  {
    id: 'browser-selector',
    title: 'Browser Selector',
    crateRoots: ['package/browser-selector/desktop-app',],
  },
  {
    id: 'ide',
    title: 'IDE',
    crateRoots: ['package/ide/app',],
  },
  {
    id: 'music-player',
    title: 'music player',
    crateRoots: [
      'package/music-player/desktop-app',
      'package/music-player/android-app',
    ],
  },
  {
    id: 'system-monitor',
    title: 'system monitor',
    crateRoots: ['package/system-monitor/app',],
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
    throw new Error(`RELEASED_PRODUCT is ${id}, and product-release-products.data.ts names no such product`,);
  return product;
}
