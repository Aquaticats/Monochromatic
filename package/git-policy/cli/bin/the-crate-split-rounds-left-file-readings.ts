/**
 Rounds 3, 9 and 10 of the crate split, read out of one file of the tree each: the file-loop allow list round 3 empties,
 the folder-rule allow list round 9 empties, and the test-folders library's own manifest beside the list of libraries the
 plan lifts.
 */
import { join, } from 'node:path';

import {
  FILE_RULE_ALLOW_LIST,
  FILE_USES_ENTRY,
  FOLDER_RULE_ALLOW_LIST,
  CORE_RUST_FOLDER,
  type ReadingContext,
  type RoundReading,
  TEST_FOLDERS_LIBRARY,
} from './the-crate-split-rounds-left-reading.ts';
import {
  entryLines,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { liftedLibrariesReadingOf, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  manifestStands,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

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

 The library stands when its package folder holds a manifest of its own, under the location the owner answered for on
 2026-11-15: `package/<job>/core-rust`. This round is one of the rounds that read the list of lifted libraries
 (`layout-placement/the-libraries-the-split-lifts.json`), so a list that cannot be read keeps it not done: a manifest in
 a folder no lift names is no proof that the move's own library stands.

 @param root - repository root the package folder and the decision are read from

 @returns the reading, done when the manifest stands and the list of lifted libraries names the libraries to lift

 @example
 ```ts
 const reading = await roundTen({ root: '/repo' });
 ```
 */
export async function roundTen({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The manifest the library would publish itself with.
   */
  const manifest = join(
    root,
    'package',
    TEST_FOLDERS_LIBRARY,
    CORE_RUST_FOLDER,
    'Cargo.toml',
  );
  /**
   Whether that manifest stands.
   */
  const stands = await manifestStands({ path: manifest, },);
  /**
   The plan's own list of the libraries it lifts, and why it holds none when it does not.
   */
  const lists = await liftedLibrariesReadingOf({ root, },);
  /**
   What the line says about the manifest, which stands or does not.
   */
  const named = nameInTree({
    root,
    path: manifest,
  },);
  return {
    number: 10,
    round: 'split-test-folders-library',
    done: stands && (lists.problem === undefined),
    read: {
      count: 1,
      noun: 'entry',
    },
    reason: lists.problem === undefined
      ? stands ? `${named} stands` : `no manifest stands at ${named}`
      : `${stands ? `${named} stands` : `no manifest stands at ${named}`}, and no lift is known: ${lists.problem}`,
  };
}
