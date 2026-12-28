/**
 Reads the repository's excuse list and speed-test entries from a checkout, empty when the tree holds none.

 @module
 */

import {
  EXCUSE_LIST,
  excuseListOf,
  type ExcuseList,
} from './package-test-kinds-excuses.ts';
import {
  SPEED_TEST_ENTRIES,
  speedTestEntryListOf,
  type SpeedTestEntryList,
} from './package-test-kinds-speed-entries.ts';
import type { CheckoutTree, } from './package-test-kinds-tree.ts';

/**
 Reads the excuse list of a tree, empty when the tree holds none.

 @param tree - the checkout

 @returns the list

 @example
 ```ts
 await excuseListOfTree(tree);
 ```
 */
export async function excuseListOfTree(tree: CheckoutTree,): Promise<ExcuseList> {
  if (!tree.paths
    .includes(EXCUSE_LIST,)) return {
      excuses: [],
      problems: [],
    };
  return excuseListOf({ text: await tree.textOf(EXCUSE_LIST,), },);
}

/**
 Reads the speed-test entries of a tree, empty when the tree holds none.

 @param tree - the checkout

 @returns the list

 @example
 ```ts
 await speedTestEntryListOfTree(tree);
 ```
 */
export async function speedTestEntryListOfTree(tree: CheckoutTree,): Promise<SpeedTestEntryList> {
  if (!tree.paths
    .includes(SPEED_TEST_ENTRIES,)) return {
      entries: [],
      problems: [],
    };
  return speedTestEntryListOf({ text: await tree.textOf(SPEED_TEST_ENTRIES,), },);
}
