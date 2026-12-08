/**
 Rounds 3, 9 and 10 of the crate split, read out of one file of the tree each: the file-loop allow list round 3 empties,
 the folder-rule allow list round 9 empties, and the test-folders library's own lift beside the list of libraries the plan
 lifts.
 */
import { join, } from 'node:path';

import {
  FILE_RULE_ALLOW_LIST,
  FILE_USES_ENTRY,
  FOLDER_RULE_ALLOW_LIST,
  type CrateSources,
  type ReadingContext,
  type RoundReading,
  TEST_FOLDERS_LIBRARY,
} from './the-crate-split-rounds-left-reading.ts';
import { entryLines, } from './the-crate-split-rounds-left-lines.ts';
import { liftedLibrariesReadingOf, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  liftedLibraryReadingsOf,
} from './the-crate-split-rounds-left-whether-a-library-has-left.ts';
import { oneLibrarySentenceOf, } from './the-crate-split-rounds-left-the-sentence-a-librarys-line-prints.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

/**
 Round 3, `refactor/git-policy-cli-split-loop-breaks`: step 3's file loops.

 A tolerated file loop is one entry of the file-loop allow list, and the record of 2026-12-07 reads this round done for
 files from exactly that: the list holds no `file-uses` entry. The `index-item` entries of the same file are a different
 finding of the same rule, which no step of the plan names.

 The list is read, not inspected: a list that holds no entry at all reads done with its count of 0, because the round's
 work is the removal of the last `file-uses` entry and the round that removes it deletes the line it stood on. A list that
 cannot be read is a different answer, and the command reads it as this predicate's own refusal.

 @param root - repository root the allow list is read from

 @returns the reading, done when the allow list was read and holds no file-loop entry

 @example
 ```ts
 const reading = await roundThree({ root: '/repo' });
 ```
 */
export async function roundThree({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The allow list's entries.
   */
  const entries = entryLines({
    text: await readText({ path: join(
      root,
      FILE_RULE_ALLOW_LIST,
    ), },),
  },);
  /**
   The entries that record a file loop.
   */
  const loops = entries.filter(function isFileLoop(entry) {
    return entry.startsWith(`${FILE_USES_ENTRY} `,);
  },);
  return {
    number: 3,
    round: 'split-loop-breaks',
    done: loops.length === 0,
    read: {
      count: 1,
      noun: 'file',
    },
    reason: loops.length > 0
      ? `${String(loops.length,)} file loops are still tolerated in ${FILE_RULE_ALLOW_LIST}, of its ${
        String(entries.length,)
      } entries`
      : `${FILE_RULE_ALLOW_LIST} was read and holds ${String(entries.length,)} entries, none of them a file loop`,
  };
}

/**
 Round 9, `refactor/git-policy-cli-split-folder-lists-and-links`: the rest of step 8.

 The plan's own measure is the folder rule's allow list, which tolerates every link, file list and group summary the
 round has not written yet: done is no entry left.

 @param root - repository root the allow list is read from

 @returns the reading

 @example
 ```ts
 const reading = await roundNine({ root: '/repo' });
 ```
 */
export async function roundNine({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The allow list's entries.
   */
  const entries = entryLines({
    text: await readText({ path: join(
      root,
      FOLDER_RULE_ALLOW_LIST,
    ), },),
  },);
  return {
    number: 9,
    round: 'split-folder-lists-and-links',
    done: entries.length === 0,
    read: {
      count: 1,
      noun: 'file',
    },
    reason: entries.length === 0
      ? `no line is left in ${FOLDER_RULE_ALLOW_LIST}`
      : `${String(entries.length,)} findings are still tolerated in ${FOLDER_RULE_ALLOW_LIST}`,
  };
}

/**
 Round 10, `refactor/git-policy-cli-split-test-folders-library`: step 9's `disposable-test-folders`.

 The library has left the program crate when four things hold, which
 `the-crate-split-rounds-left-whether-a-library-has-left.ts` reads together: a manifest stands at
 `package/<job>/core-rust/Cargo.toml` and declares a package, the package holds source of its own, no file the placing
 gives the library still stands under the program crate's `src` folder, and the program's manifest names the library
 wherever a file of the program names its crate. A manifest alone is what a round can write before the files move, so a
 manifest in a folder no lift names is no proof that the move's own library stands either.

 This round is one of the rounds that read the list of lifted libraries
 (`layout-placement/the-libraries-the-split-lifts.json`), so a list that cannot be read keeps it not done beside the
 library's own reading.

 @param root - repository root the package folder and the decision are read from

 @param sources - the program crate's sources, read once for every predicate

 @returns the reading, done when the library has left the program crate and the list of lifted libraries was read

 @example
 ```ts
 const reading = await roundTen({ root: '/repo', sources });
 ```
 */
export async function roundTen({
  root,
  sources,
}: ReadingContext & {
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The plan's own list of the libraries it lifts, and why it holds none when it does not.
   */
  const lists = await liftedLibrariesReadingOf({ root, },);
  /**
   The library's lift, as the four facts of the tree answer it.
   */
  const [reading,] = await liftedLibraryReadingsOf({
    root,
    sources,
    libraries: [TEST_FOLDERS_LIBRARY,],
  },);
  if (reading === undefined)
    throw new Error(`no reading of ${TEST_FOLDERS_LIBRARY} was taken`,);
  /**
   What the line says about the library's lift, which stands or does not.
   */
  const said = oneLibrarySentenceOf({ reading, },);
  return {
    number: 10,
    round: 'split-test-folders-library',
    done: reading.lifted && (lists.problem === undefined),
    read: {
      count: 1,
      noun: 'entry',
    },
    reason: lists.problem === undefined ? said : `${said}, and no lift is known: ${lists.problem}`,
  };
}
