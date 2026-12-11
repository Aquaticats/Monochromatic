/**
 The indexes of a folder whose files leave it: one for each target folder that receives a module of it.
 */

import {
  dirname,
  join,
} from 'node:path';
import {
  carriedItemsOf,
} from './native-one-index-per-target-folder-carrying-the-lines.ts';
import type {
  DeclaredModulePlacement,
} from './native-one-index-per-target-folder-parts.ts';
import {
  parseOldIndex,
} from './native-one-index-per-target-folder-reading-an-old-index.ts';
import {
  oneIndexPerTargetFolder,
} from './native-one-index-per-target-folder.ts';
import {
  type FilePlacement,
  preamblesOf,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  indexListOf,
  dependencyOrder,
  entryLine,
  docEntriesOf,
  indexWithEntries,
} from './native-source-folder-move-an-indexs-file-list.ts';
import {
  textOrNothing,
} from './native-source-folder-move-applying-a-move.ts';
import {
  lineOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import type {
  TheFilesLeaving,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  isATestFile,
} from './native-source-folder-move-the-files-a-move-rewrites.ts';
import {
  filesOfTargetFolder,
  filesStandingBeside,
  namesOfBlock,
  sentenceOfBlock,
  mergedIndex,
} from './native-source-folder-move-the-files-a-target-folder-holds.ts';
import {
  type IndexReport,
  NO_FILE_AT_THE_PATH,
  SourceFolderMoveRefusalError,
  type TargetFolderFile,
  type TargetBlock,
} from './native-source-folder-move-types.ts';

/**
 The two indexes a move of some files rewrites: the folder they leave, which keeps standing, and each target folder they
 land in.

 A folder that keeps some of its files keeps its own index, and no sentence of its top doc is replaced: the move takes the
 `mod` lines, the `pub use` items and the list entries of the modules that leave, and every other line stays as it stands.
 The folder a module lands in gains that module's `mod` line and its `pub use` items, and its list is written in the
 dependency order of every file it holds. A target folder the tree did not hold gets its index as a folder's first move
 writes one, its top doc being the sentence the group file gives the folder.

 @param crateRoot - the crate's root

 @param placements - every placed file, with the rule that placed it

 @param blocks - every target folder's block, keyed by the folder's path under `src/`

 @param newSourceText - every source file's text after the move, keyed by the path it stood at

 @param group - the shelf each target folder stands under

 @param rewrittenTexts - the texts the move already rewrote, keyed by the path they stood at

 @param leaving - the files the folder keeps, which a move of some of its files leaves standing

 @param testOnly - the paths only tests compile, which a use inside one is proved against

 @returns one report for each index the move writes, and each index's new text

 @throws SourceFolderMoveRefusalError when a target folder receives no `mod` line, or is a folder no record gives a sentence for

 @example
 ```ts
 await theIndexesOfTheFilesLeaving({ crateRoot, placements, blocks, newSourceText, group, rewrittenTexts, leaving, testOnly });
 ```
 */
export async function theIndexesOfTheFilesLeaving({
  crateRoot,
  placements,
  blocks,
  newSourceText,
  group,
  rewrittenTexts,
  leaving,
  testOnly,
}: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly group: TheGroupOfEachTargetFolder;
  readonly rewrittenTexts: ReadonlyMap<string, string>;
  readonly leaving: TheFilesLeaving;
  readonly testOnly: ReadonlySet<string>;
},): Promise<{
  readonly reports: readonly IndexReport[];
  readonly texts: ReadonlyMap<string, string>;
}> {
  /**
   The placements of the files that leave, and of the files the folder keeps.
   */
  const leavingPlacements: readonly FilePlacement[] = placements.filter(function leaves(placement): boolean {
    return leaving.sources
      .includes(placement.source,);
  },);
  /**
   The old index's path and the text it holds after this move's rewrites, or nothing when the folder holds no index.
   */
  const oldIndexPath: string = `src/${leaving.folder}/mod.rs`;
  /**
   The old index's own text as it stands now, or nothing when the folder holds no index.
   */
  const oldText = await textOrNothing({ path: join(
    crateRoot,
    oldIndexPath,
  ), },);
  if (oldText === NO_FILE_AT_THE_PATH) return {
    reports: [],
    texts: new Map(),
  };
  /**
   The old index's text after this move's rewrites, which every new index is split from.
   */
  const oldNext: string = rewrittenTexts.get(oldIndexPath,)
    ?? oldText;
  /**
   The old index, read into the items and the list entries it holds.
   */
  const parsed = parseOldIndex({ text: oldNext, },);
  /**
   The placement of each module that leaves, keyed by the module's name, which the carried lines are read by.
   */
  const leavingModules: ReadonlyMap<string, DeclaredModulePlacement> = new Map(leavingPlacements.map(function pair(placement): [
    string,
    DeclaredModulePlacement
  ] {
    return [
      placement.module,
      {
        targetFolder: placement.targetFolder,
        targetModule: placement.targetModule,
      },
    ];
  },),);
  /**
   The `mod` lines and the `pub use` items of the modules that leave, each already renamed for its target folder.
   */
  const carried = carriedItemsOf({
    parsed,
    placements: leavingModules,
  },);
  /**
   One report for each target folder's index, in the order the folders are read.
   */
  const reports: IndexReport[] = [];
  /**
   The index text the move writes for each target folder, keyed by its path.
   */
  const texts = new Map<string, string>();
  for (const target of [...new Set(leavingPlacements.map(function folderOf(placement): string {
    return placement.targetFolder;
  },),),].toSorted()) {
    /**
     A file of the folder that lands here, whose own folder is the target folder this index stands in.
     */
    const indexPlacement = leavingPlacements.find(function landsHere(placement): boolean {
      return placement.targetFolder === target;
    },);
    if (indexPlacement === undefined) continue;
    /**
     The target folder's own index, under the crate's root.
     */
    const path: string = `src/${dirname(indexPlacement.target,)}/mod.rs`;
    /**
     The block the target tree's page gives this folder, and the sentence and `uses/` row a report prints.
     */
    const block = blocks.get(target,);
    /**
     The files of the target folder after the move, each with the module it declares then.
     */
    const files: readonly TargetFolderFile[] = filesOfTargetFolder({
      placements,
      newSourceText,
      target,
      testOnly,
    },);
    /**
     The names this move writes into the folder, in code unit order.
     */
    const writing: ReadonlySet<string> = new Set(files.map(function nameOf(file): string {
      return file.name;
    },),);
    /**
     The target folder's standing index, or nothing when the folder holds none.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each target folder's standing index is read before it is written
    const standing = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    if (standing === NO_FILE_AT_THE_PATH) {
      /**
       The folder's own index, as a folder's first move writes one: the group file's sentence, the linter's marker, the
       entries of the files that land here, and the `mod` lines and `pub use` items they carry.
       */
      const split = oneIndexPerTargetFolder({
        text: oldNext,
        folder: leaving.folder,
        placements: leavingModules,
        preambles: preamblesOf({
          placements: leavingPlacements,
          group,
        },),
      },);
      /**
       The refusal the splitting module reported for this target folder, when it reported one.
       */
      const reported = split.reportedTargetFolders
        .find(function isHere(report): boolean {
          return report.targetFolder === target;
        },)
        ?.message;
      if (reported !== undefined) throw new SourceFolderMoveRefusalError(reported,);
      /**
       The one index the splitting module answered for this target folder.
       */
      const one = split.indexes
        .find(function isHere(index): boolean {
          return index.targetFolder === target;
        },);
      if (one === undefined) {
        throw new SourceFolderMoveRefusalError(
          `the file ${indexPlacement.source} lands in the target folder '${target}', and the index read from '${leaving.folder}/mod.rs' placed no line there`,
        );
      }
      texts.set(
        path,
        one.text,
      );
      reports.push({
        path,
        blockOrder: namesOfBlock(block === undefined ? {} : { block, },),
        writtenOrder: dependencyOrder({ files, },),
        wroteList: true,
        ...(block?.jobSentence === undefined ? {} : { jobSentence: block.jobSentence, }),
        ...(block?.usesRow === undefined ? {} : { usesRow: block.usesRow, }),
      },);
      continue;
    }
    /**
     The files the standing index lists that still stand beside it, whose order the top-doc rule reads.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the files beside a standing index are read before it is written
    const beside: readonly TargetFolderFile[] = await filesStandingBeside({
      crateRoot,
      folderPath: dirname(path,),
      listed: indexListOf({ text: standing, },),
      writing,
    },);
    /**
     The list the written index holds: the dependency order of every file the folder holds after the move.
     */
    const writtenOrder: readonly string[] = dependencyOrder({ files: [
      ...files,
      ...beside,
    ], },);
    /**
     The entry lines the standing index already carries, keyed by the file each names.
     */
    const own: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: standing, },);
    /**
     The entry each file's own list line, which an entry the standing index already carries keeps as it stands.
     */
    const entries: readonly (readonly string[])[] = writtenOrder.map(function entry(name): readonly string[] {
      /**
       The entry the standing index already carries for this file.
       */
      const held = own.get(name,);
      if (held !== undefined) return held;
      return [entryLine({
        name,
        sentence: sentenceOfBlock({
          ...(block === undefined ? {} : { block, }),
          name,
        },),
      },),];
    },);
    texts.set(
      path,
      mergedIndex({
        standing: indexWithEntries({
          text: standing,
          entries,
        },),
        carried: [
          ...carried.mods,
          ...carried.uses,
        ].filter(function landsHere(item): boolean {
          return item.targetFolder === target;
        },)
          .toSorted(function inTheBodyOrder(
            left,
            right
          ): number {
            return left.order - right.order;
          },)
          .flatMap(function linesOf(item): readonly string[] {
            return item.lines;
          },),
      },),
    );
    reports.push({
      path,
      blockOrder: namesOfBlock(block === undefined ? {} : { block, },),
      writtenOrder,
      wroteList: true,
      ...(block?.jobSentence === undefined ? {} : { jobSentence: block.jobSentence, }),
      ...(block?.usesRow === undefined ? {} : { usesRow: block.usesRow, }),
    },);
  }
  /**
   The lines the old folder's index loses: the `mod` line of each module that leaves with the comment lines above it, its
   `pub use` items, and its list entry, which the list is written again without.
   */
  const lost = new Set<number>();
  for (const item of parsed.items) {
    /**
     The item's whole text, which a `pub use` item's own name is read from.
     */
    const whole: string = item.kind === 'use' ? item.lines
      .join('\n',) : item.declaration;
    /**
     Whether the item names a module that leaves the folder.
     */
    const named: boolean = item.kind === 'mod'
      ? leaving.modules
        .includes(item.name,)
      : leaving.modules
        .some(function namesIt(module): boolean {
          return whole.includes(`${module}::`,);
        },);
    if (!named) continue;
    /**
     The first line the item occupies, with the comment lines above it.
     */
    const first: number = item.line
      - item.block
        .length;
    /**
     The last line the item occupies, which a `pub use` item takes more than one of.
     */
    const last: number = item.kind === 'use' ? (item.line
      + item.lines
        .length) - 1 : item.line;
    for (let at = first; at <= last; at += 1) lost.add(at,);
  }
  /**
   The old index's lines that stay, without the ones the modules that leave take with them.
   */
  const kept: readonly string[] = oldNext.split('\n',)
    .filter(function stays(
      _line,
      position
    ): boolean {
      return !lost.has(position + 1,);
    },);
  /**
   The entry lines of every file that stays, in the order the old index lists them.
   */
  const entries: readonly (readonly string[])[] = parsed.entries
    .filter(function notLeaving(entry): boolean {
      return (entry.file === undefined) || (!leaving.sources
        .includes(`${leaving.folder}/${entry.file}`,));
    },)
    .map(function linesOf(entry): readonly string[] {
      return entry.lines;
    },);
  texts.set(
    oldIndexPath,
    indexWithEntries({
      text: kept.join('\n',),
      entries,
    },),
  );
  return {
    reports,
    texts,
  };
}
