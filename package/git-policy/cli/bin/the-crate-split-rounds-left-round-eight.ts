/**
 Round 8 of the crate split, `refactor/git-policy-cli-split-byte-tests`: debt ledger item 12, the copied byte tests.

 This file holds the round's reading while the round's cases are written, so the cases are proved red on the rule the
 branch was made from: a declaration of one of the eight names stands in exactly one file, and that file declares at least
 the four bodies.
 */
import { byteTestDeclarations, } from './the-crate-split-rounds-left-code-scans.ts';
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import type {
  CrateSources,
  RoundReading,
} from './the-crate-split-rounds-left-reading.ts';

/**
 How many of those names one file must declare to be the shared home item 12 asks for: one test for each of the four
 bodies (`*byte == 0`, `b'\n'`, `b'/'`, `b' '`).
 */
const BYTE_TESTS = 4;

/**
 Round 8, `refactor/git-policy-cli-split-byte-tests`: debt ledger item 12, the copied byte tests.

 Done when exactly one file declares any of the eight names and that file declares at least the four bodies, which is the
 one shared home the item asks for. A copy left in a second file is a finding whether the shared home exists or not.

 @param root - repository root, which the reason names a file against

 @param sources - the crate's sources, read once for every predicate

 @returns the reading

 @example
 ```ts
 const reading = roundEight({ root: '/repo', sources });
 ```
 */
export function roundEight({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): RoundReading {
  /**
   Each file that declares one of the names, and how many declarations it holds.
   */
  const declaring = new Map<string, number>();
  for (const [path, text] of sources.texts) {
    /**
     The declarations this file holds.
     */
    const here = byteTestDeclarations({ text, },);
    if (here > 0)
      declaring.set(
        path,
        here,
      );
  }
  /**
   The one file every declaration stands in, when there is exactly one such file.
   */
  const only = declaring.size === 1 ? [...declaring.entries(),][0] : undefined;
  /**
   Whether that single file is the shared home item 12 asks for.
   */
  const done = (only !== undefined) && ((only[1] ?? 0) >= BYTE_TESTS);
  /**
   How many declarations stand in the tree.
   */
  const declarations = [...declaring.values(),]
    .reduce(
    function added(
      total,
      count
    ) {
      return total + count;
    },
    0,
    );
  return {
    number: 8,
    round: 'split-byte-tests',
    done,
    read: {
      count: sources.sources
        .length,
      noun: 'source files',
    },
    reason: done && (only !== undefined)
      ? `${String(only[1] ?? 0,)} byte tests stand in one file, ${
        nameInTree({
          root,
          path: only[0],
        },)
      }`
      : `${String(declarations,)} declarations of a byte test stand in ${String(declaring.size,)} files, ${
        firstFew([...declaring.keys(),].map(function named(path) {
          return nameInTree({
            root,
            path,
          },);
        },),)
      }`,
  };
}
