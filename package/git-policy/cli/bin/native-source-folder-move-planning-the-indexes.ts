/**
 Each target folder's index after the move, with the file list the move wrote there.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import {
  type FilePlacement,
  type PlacementData,
  type SplitIndexPlacement,
  carriedLinesOf,
  splitIndex,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  indexListOf,
  dependencyOrder,
  indexWithList,
  entryLine,
  docEntriesOf,
  indexWithEntries,
} from './native-source-folder-move-an-indexs-file-list.ts';
import {
  textOrNothing,
} from './native-source-folder-move-applying-a-move.ts';
import type {
  TheFilesLeaving,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  filesOfTargetFolder,
  filesStandingBeside,
  namesOfBlock,
  sentenceOfBlock,
  mergedIndex,
  testOnlyNamesOf,
} from './native-source-folder-move-the-files-a-target-folder-holds.ts';
import {
  theIndexesOfTheFilesLeaving,
} from './native-source-folder-move-the-indexes-of-a-split-folder.ts';
import {
  NO_INDEX_FOR_THIS_FOLDER,
  type OneTargetsIndex,
  theIndexOfOneTargetFolder,
} from './native-source-folder-move-the-index-of-one-target-folder.ts';
import {
  targetsOf,
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  type IndexReport,
  NO_FILE_AT_THE_PATH,
  SourceFolderMoveRefusalError,
  type TargetFolderFile,
  type TargetBlock,
} from './native-source-folder-move-types.ts';

/**
 Each target folder's index, with the file list the move writes there and the order both readings give.

 The moved index keeps its hand-written top doc. Its list is written only where it names a file the target folder does not
 hold, leaves one out, or lists a file before a file it uses; the order written is then the dependency order the top-doc
 rule reads, and the block's own order is reported beside it.

 An index the folder's own index was split into is written whole where its target folder holds no index, so its own top doc
 and its own list stand. Where the target folder already holds one, that index keeps its top doc, its `mod` lines and its
 `use` items, and gains the carried items after them and the carried list entries in the dependency order of every file the
 folder holds after the move.

 @param crateRoot - the crate's root

 @param placements - every placed file, with the rule that placed it

 @param blocks - every target folder's block, keyed by the folder's path under `src/`

 @param newSourceText - every source file's text after the move, keyed by the path it stood at

 @param splitIndexes - each index the folder's own index was split into

 @param group - the shelf each target folder stands under

 @param data - the planning data, which places every file this move reads

 @param rewrittenTexts - the texts the move already rewrote, keyed by the path they stood at

 @param leaving - the files the folder keeps, which a move of some of its files leaves standing

 @returns each folder's report, the index text the move writes, each one-folder index merged into a standing index, and the
 paragraph of each index the move retires without carrying a line of it

 @example
 ```ts
 const indexes = await planIndexes({ crateRoot, placements, blocks, newSourceText, splitIndexes });
 ```
 */
export async function planIndexes({
  crateRoot,
  placements,
  blocks,
  newSourceText,
  splitIndexes,
  group,
  data,
  rewrittenTexts,
  leaving,
}: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
  readonly rewrittenTexts: ReadonlyMap<string, string>;
  readonly leaving?: TheFilesLeaving;
},): Promise<{
  readonly reports: readonly IndexReport[];
  readonly texts: ReadonlyMap<string, string>;
  readonly merged: readonly SplitIndexPlacement[];
}> {
  /**
   The files a `#[cfg(test)]` declaration mounts, which the layout rules read as no module of the folder they stand in.
   */
  const testOnly: ReadonlySet<string> = testOnlyNamesOf({ texts: newSourceText, },);
  /**
   The index text the move writes for each target folder, keyed by the index's path under the crate's root.
   */
  const texts = new Map<string, string>();
  /**
   Each target folder's report, and the text the move writes for its index.
   */
  const reports: IndexReport[] = [];
  /**
   Each one-folder index this move merged into an index that already stood, which the page of replaced top docs keeps the
   paragraph of.
   */
  const merged: SplitIndexPlacement[] = [];
  if ((leaving !== undefined) && (!leaving.theFolderGoes)) {
    /**
     The reports and the index texts of a folder that keeps standing, which its remaining files' index is written from.
     */
    const indexes = await theIndexesOfTheFilesLeaving({
      crateRoot,
      placements,
      blocks,
      newSourceText,
      group,
      rewrittenTexts,
      leaving,
      testOnly,
    },);
    return {
      reports: indexes.reports,
      texts: indexes.texts,
      merged: [],
    };
  }
  for (const target of targetsOf({ placements, },)) {
    /**
     The one target folder's own index, and nothing when the move lands no index there.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one folder's index is read before the next folder's
    const one = await theIndexOfOneTargetFolder({
      target,
      placements,
      blocks,
      newSourceText,
      crateRoot,
      group,
      data,
      testOnly,
    },);
    if (one === NO_INDEX_FOR_THIS_FOLDER) continue;
    reports.push(one.report,);
    if (one.text !== undefined) texts.set(
      one.report
        .path,
      one.text,
    );
    merged.push(...one.merged,);
  }
  for (const split of splitIndexes) {
    /**
     The new index's path under the crate's root, and the block the target tree's page gives its folder.
     */
    const path: string = `src/${split.target}`;
    /**
     The block the target tree's page gives this folder, and the sentence and `uses/` row a report prints.
     */
    const block = blocks.get(split.targetFolder,);
    /**
     The file the target folder already holds for its index, and nothing when the folder holds none.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each target folder's own index is read before it is merged
    const standing = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    /**
     The files of the target folder after the move, each with the module it declares then.
     */
    const files: readonly TargetFolderFile[] = filesOfTargetFolder({
      placements,
      newSourceText,
      target: split.targetFolder,
      testOnly,
    },);
    /**
     The names this move writes into the folder, which a list entry it already holds names too.
     */
    const writing: ReadonlySet<string> = new Set(files.map(function nameOf(file): string {
      return file.name;
    },),);
    /**
     The files the standing index lists that still stand beside it, which the list of a merged index must name too.
     */
    const beside: readonly TargetFolderFile[] = standing === NO_FILE_AT_THE_PATH
      ? []
      // oxlint-disable-next-line eslint/no-await-in-loop -- the files beside a standing index are read before it is written
      : await filesStandingBeside({
        crateRoot,
        folderPath: dirname(path,),
        listed: indexListOf({ text: standing, },),
        writing,
      },);
    /**
     The entry lines the standing index already carries, and the ones the split carries, each keyed by its file.
     */
    const own: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: standing === NO_FILE_AT_THE_PATH ? '' : standing, },);
    /**
     The entry lines the new index's own text carries, keyed by the file each names.
     */
    const carried: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: split.text, },);
    /**
     The list the written index holds: the dependency order of every file the folder holds after the move.
     */
    const writtenOrder: readonly string[] = dependencyOrder({ files: [
      ...files,
      ...beside,
    ], },);
    /**
     The entry each file's own list line, which an entry the standing index already carries keeps as it stands.
     */
    const entries: readonly (readonly string[])[] = writtenOrder.map(function entry(name): readonly string[] {
      /**
       The entry the standing index or the split already carries for this file.
       */
      const held = own.get(name,)
        ?? carried.get(name,);
      if (held !== undefined) return held;
      return [entryLine({
        name,
        sentence: sentenceOfBlock({
          ...(block === undefined ? {} : { block, }),
          name,
        },),
      },),];
    },);
    /**
     The index the move writes: the splitting module's own text where the folder holds no index, and the standing index
     with the carried items after its own and the list of every file where it holds one.
     */
    const written: string = standing === NO_FILE_AT_THE_PATH
      ? split.text
      : mergedIndex({
        standing: indexWithEntries({
          text: standing,
          entries,
        },),
        carried: split.carried,
      },);
    texts.set(
      path,
      written,
    );
    reports.push({
      path,
      blockOrder: namesOfBlock(block === undefined ? {} : { block, },),
      writtenOrder,
      wroteList: standing !== NO_FILE_AT_THE_PATH,
      ...(block?.jobSentence === undefined ? {} : { jobSentence: block.jobSentence, }),
      ...(block?.usesRow === undefined ? {} : { usesRow: block.usesRow, }),
    },);
  }
  /**
   Each child folder that lands inside a target folder this move writes an index for, declared in that index.

   A child folder's `mod` line is dropped from the index it left, because a folder that leaves the crate root for a shelf
   is declared by the shelf's index or by the crate root. A child folder that stays inside its parent lands in the parent's
   own target folder, which is the one folder that declares it, and no other line declares it anywhere.
   */
  for (const [path, text] of texts) {
    /**
     The target folder's own path under the crate's root, which a child folder's own index stands inside.
     */
    const folder: string = dirname(path,)
      .startsWith('src/',)
      ? dirname(path,)
        .slice('src/'.length,)
      : dirname(path,);
    for (const child of placements) {
      if ((!child.target
        .endsWith('/mod.rs',)) || (child.target === path)) continue;
      /**
       The child folder's own path, which stands inside this target folder.
       */
      const inside: string = dirname(child.target,);
      if (dirname(inside,) !== folder) continue;
      /**
       The name the folder is declared by, which its own last segment gives.
       */
      const name: string = lastSegment({ path: inside, },);
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder's own name is a pattern and a module line is read as a whole word, which no string API spells; input: one index file's text; backtracking: the name is an identifier and both boundaries are one character each, so no repetition can nest
      if (new RegExp(
        `\\bmod ${name};`,
        'u',
      ).test(text,)) continue;
      texts.set(
        path,
        `${text.endsWith('\n',) ? text : `${text}\n`}\npub mod ${name};\n`,
      );
    }
  }
  return {
    reports,
    texts,
    merged,
  };
}
