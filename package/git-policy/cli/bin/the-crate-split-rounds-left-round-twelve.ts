/**
 Round 12 of the crate split, read out of the crate's own ledger of test waits given no bound, and out of the guard that
 reads that ledger.

 Debt ledger item 7 is the work: a test that waits without an end, and a sleep used where a wait belongs. The tree's own
 count of them is the ledger the guard reads, because the guard fails on a wait the ledger does not name and on a line
 whose site the file no longer holds. An empty ledger with the guard in place is therefore the round done, and an empty
 ledger with no guard is not.

 Both files are found by name and never by path, because round 7 moves every source folder.
 */
import {
  type CrateSources,
  type RoundReading,
  UNBOUNDED_WAIT_LEDGER,
  WAIT_GUARD,
} from './the-crate-split-rounds-left-reading.ts';
import {
  entryLines,
  lastSegmentOf,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

/**
 The file of the crate whose name is the one a reading looks for.

 @param sources - the crate's sources, read once for every predicate

 @param name - the file name to find

 @returns the file's absolute path, which is absent when the crate holds none

 @example
 ```ts
 const ledger = fileNamed({ sources, name: 'test_waits_not_yet_bounded.txt' });
 ```
 */
function fileNamed({
  sources,
  name,
}: {
  readonly sources: CrateSources;
  readonly name: string;
},): { readonly path?: string } {
  /**
   The file of that name the crate holds, when it holds one.
   */
  const found = sources.files
    .find(function isNamed(file) {
      return lastSegmentOf(file,) === name;
    },);
  return found === undefined ? {} : { path: found, };
}

/**
 Round 12, `refactor/git-policy-cli-split-test-waits-<folder>`: debt ledger item 7.

 @param root - repository root, which the reason names the ledger against

 @param sources - the crate's sources, read once for every predicate

 @returns the reading

 @example
 ```ts
 const reading = await roundTwelve({ root: '/repo', sources });
 ```
 */
export async function roundTwelve({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The ledger file, when the crate holds one.
   */
  const found = fileNamed({
    sources,
    name: UNBOUNDED_WAIT_LEDGER,
  },);
  /**
   The guard, when the crate holds one.
   */
  const guard = fileNamed({
    sources,
    name: WAIT_GUARD,
  },);
  /**
   The ledger's own absolute path, which the reading names its entries against.
   */
  const ledger = found.path;
  if (ledger === undefined) {
    return {
      number: 12,
      round: 'split-test-waits-<folder>',
      done: false,
      read: {
        count: sources.files
          .length,
        noun: 'files',
      },
      reason: `no file named ${UNBOUNDED_WAIT_LEDGER} stands under the crate's sources`,
      toolFailure: `no file named ${UNBOUNDED_WAIT_LEDGER} stands under the crate's sources, so the waits this round `
        + 'closes cannot be counted',
    };
  }
  /**
   The ledger's own entries, read from the file itself because the walk holds the Rust sources' text alone.
   */
  const entries = entryLines({ text: await readText({ path: ledger, },), },);
  return {
    number: 12,
    round: 'split-test-waits-<folder>',
    done: (entries.length === 0) && (guard.path !== undefined),
    read: {
      count: sources.files
        .length,
      noun: 'files',
    },
    reason: entries.length > 0
      ? `${String(entries.length,)} waits are given no bound in ${
        nameInTree({
          root,
          path: ledger,
        },)
      }`
      : guard.path === undefined
        ? 'the ledger is empty and no guard reads it'
        : 'the ledger of unbounded waits is empty and its guard stands',
  };
}
