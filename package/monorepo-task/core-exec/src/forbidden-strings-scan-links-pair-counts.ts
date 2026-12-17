/**
 Counting the link and gitlink entries a forbidden-strings scan listing holds.

 @module
 */

import {
  GITLINK_MODE,
  LINK_MODE,
} from './forbidden-strings-scan-changed-entries.ts';

/**
 Counts one pair list's links and gitlinks.

 @param modes - The mode of each pair, in order

 @returns How many pairs are links and how many are gitlinks

 @example
 ```ts
 const counts = countPairs({ modes: ['120000', '160000',], }); // { links: 1, gitlinks: 1 }
 ```
 */
export function countPairs({ modes, }: { readonly modes: readonly string[]; },): PairCounts {
  return {
    links: modes.filter(function isLink(mode: string,) {
      return mode === LINK_MODE;
    },)
      .length,
    gitlinks: modes.filter(function isGitlink(mode: string,) {
      return mode === GITLINK_MODE;
    },)
      .length,
  };
}

/**
 How many of one list's pairs are links and how many are gitlinks.
 */
export type PairCounts = {
  /**
   How many pairs are tracked links.
   */
  readonly links: number;
  /**
   How many pairs are submodule gitlinks.
   */
  readonly gitlinks: number;
};
