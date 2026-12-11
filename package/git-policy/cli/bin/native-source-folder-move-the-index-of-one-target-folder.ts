/**
 The index one target folder gets from this move: the index it already holds, merged with the `mod` lines and `use` items of
 every index the move lands there, or the index the move writes where the folder holds none.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  carriedLinesOf,
  type FilePlacement,
  type PlacementData,
  type SplitIndexPlacement,
  splitIndex,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import { textOrNothing, } from './native-source-folder-move-applying-a-move.ts';
import {
  dependencyOrder,
  docEntriesOf,
  entryLine,
  indexListOf,
  indexWithEntries,
  indexWithList,
} from './native-source-folder-move-an-indexs-file-list.ts';
import {
  filesOfTargetFolder,
  filesStandingBeside,
  mergedIndex,
  sentenceOfBlock,
} from './native-source-folder-move-the-files-a-target-folder-holds.ts';
import {
  lastSegment,
  targetsOf,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  type IndexReport,
  NO_FILE_AT_THE_PATH,
  type TargetBlock,
  type TargetFolderFile,
  SourceFolderMoveRefusalError,
} from './native-source-folder-move-types.ts';

/**
 The sentinel of a target folder this move lands no index of its own in, which its caller leaves as it stands.
 */
export const NO_INDEX_FOR_THIS_FOLDER: unique symbol = Symbol('target folder that gets no index of its own');

/**
 One target folder's index after the move, with the text the move writes there and every index the merge replaced.
 */
export type OneTargetsIndex = {
  /**
   What the folder's index carries, and the order the block and the index give.
   */
  readonly report: IndexReport;
  /**
   The text the move writes at the index's path, or nothing when the index stands as it is.
   */
  readonly text?: string;
  /**
   Each index this merge replaced, with the target path and the lines it carries.
   */
  readonly merged: readonly SplitIndexPlacement[];
};

/**
 The index one target folder gets from this move.

 @param target - the target folder the line names

 @param placements - every placed file, with the rule that placed it

 @param blocks - every target folder's block, keyed by the folder's path under `src/`

 @param newSourceText - every source file's text after the move, keyed by the path it stood at

 @param crateRoot - the crate's root

 @param group - the shelf each target folder stands under

 @param data - the planning data, which places every file this move reads

 @param testOnly - the paths only tests compile, which a use inside one is proved against

 @returns the folder's report, the text it owes and the indexes the merge replaced, or nothing when the move lands no index
 there

 @throws SourceFolderMoveRefusalError when the splitting module cannot split an index the merge reads

 @example
 ```ts
 const one = await theIndexOfOneTargetFolder({ target, placements, blocks, newSourceText, crateRoot, group, data, testOnly });
 ```
 */
export async function theIndexOfOneTargetFolder({
  target,
  placements,
  blocks,
  newSourceText,
  crateRoot,
  group,
  data,
  testOnly,
}: {
  readonly target: string;
  readonly placements: readonly FilePlacement[];
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
  readonly testOnly: ReadonlySet<string>;
},): Promise<OneTargetsIndex | typeof NO_INDEX_FOR_THIS_FOLDER> {
    /**
     Every index this move lands in the target folder, which is one index for a folder of one target and can be two when
     the move's walk reads a folder inside the moved one, as a parent folder and its child folder are.
     */
  const indexesHere: readonly FilePlacement[] = placements.filter(function isIndex(placement): boolean {
    return (placement.targetFolder === target)
      && placement.target
        .endsWith('/mod.rs',);
  },);
  if (indexesHere.length === 0) return NO_INDEX_FOR_THIS_FOLDER;
    /**
     The index the folder's index is read from: the one whose source folder is the target folder's own, and otherwise the
     shallowest, so the order the walk found them in decides nothing.
     */
  const [firstIndex,] = [...indexesHere,].toSorted(function baseFirst(
    left,
    right
  ): number {
      /**
       Whether each index's source folder is the target folder's own name.
       */
    const leftIsTheFolder: boolean = lastSegment({ path: dirname(left.source,), },) === target;
    /**
     Whether the right file's own folder is the target folder, which sorts the pair by the folder it lands in.
     */
    const rightIsTheFolder: boolean = lastSegment({ path: dirname(right.source,), },) === target;
    if (leftIsTheFolder !== rightIsTheFolder) return leftIsTheFolder ? -1 : 1;
    return left.source
      .length
      - right.source
        .length;
  },);
  if (firstIndex === undefined) throw new SourceFolderMoveRefusalError('the target folder\'s index is read from a file the walk found, and the early return above proves one stands',);
  /**
   The index the folder's index is read from.
   */
  const indexMoved: FilePlacement = firstIndex;
    /**
     Every other index the move lands here, whose `mod` lines and `use` items the folder's index carries after its own.
     */
  const otherIndexes: readonly FilePlacement[] = indexesHere.filter(function isAnother(placement): boolean {
    return placement !== indexMoved;
  },);
    /**
     The files of the target folder, each with the module it declares after the move.
     */
  const files: readonly TargetFolderFile[] = filesOfTargetFolder({
    placements,
    newSourceText,
    target,
    testOnly,
  },);
  /**
   The block the target tree's page gives this folder, and the sentence and `uses/` row a report prints.
   */
  const block = blocks.get(target,);
  /**
   The files the block lists, in the block's own order.
   */
  const blockOrder: readonly string[] = block === undefined ? [] : block.files
    .map(function nameOf(row): string {
      return row.name;
    },);
  /**
   The target folder's own index, under the crate's root.
   */
  const path: string = `src/${indexMoved.target}`;
    /**
     The index the target folder already holds, read before anything moves: an earlier move's index, or an index the tree
     held before any move. A file that already stands at its own target holds itself, and no merge is made of it.
     */
  const standing = indexMoved.source === indexMoved.target
    ? NO_FILE_AT_THE_PATH
    : await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
  if ((standing !== NO_FILE_AT_THE_PATH) || (otherIndexes.length > 0)) {
      /**
       The index the folder's top doc and list are read from: the index that already stands, and otherwise the base
       index's own text, which one move of a parent folder and a child folder writes for the first time.
       */
    const base: string = standing === NO_FILE_AT_THE_PATH
      ? await readFile(
        join(
          crateRoot,
          'src',
          indexMoved.source,
        ),
        'utf8',
      )
      : standing;
      /**
       Every index this merge replaces, read as one index for the one target folder it lands in: an index that already
       stands is replaced by the merge, and an index this move carries is replaced by the folder's one index.
       */
    const replacing: readonly FilePlacement[] = standing === NO_FILE_AT_THE_PATH ? otherIndexes : [
      indexMoved,
      ...otherIndexes,
    ];
    /**
     Each index the move split out of an index that already stood, and merged into this one.
     */
    const carried: SplitIndexPlacement[] = [];
    for (const each of replacing) {
      /**
       One index the splitting module answered for a folder whose index this move retires.
       */
      const split: ReturnType<typeof splitIndex> = splitIndex({
        file: {
          path: each.source,
          module: each.module,
          // oxlint-disable-next-line eslint/no-await-in-loop -- each index of the merge is read before the next
          text: await readFile(
            join(
              crateRoot,
              'src',
              each.source,
            ),
            'utf8',
          ),
          sidecar: false,
          testTarget: false,
          declaredBy: [],
        },
        placements,
        group,
        data,
      },);
      if ('refusals' in split) throw new SourceFolderMoveRefusalError(split.refusals
        .join('\n',),);
        /**
         This folder's own index for the target folder, and nothing when the splitting module placed none there.
         */
      const one = split.indexes
        .find(function isHere(here): boolean {
          return here.targetFolder === target;
        },);
        /**
         An index whose every line belongs to a folder of the target folder itself contributes no line here: the folder's
         own index is the target's, and a group folder's index is merged into it with nothing added.
         */
      if (one === undefined) continue;
      carried.push(one,);
    }
      /**
       The names this move writes into the folder, which a list entry the base index already holds names too.
       */
    const writing: ReadonlySet<string> = new Set(files.map(function nameOf(file): string {
      return file.name;
    },),);
      /**
       The files the base index lists that still stand beside it, which the merged list names too.
       */
    const beside: readonly TargetFolderFile[] = await filesStandingBeside({
      crateRoot,
      folderPath: dirname(path,),
      listed: indexListOf({ text: base, },),
      writing,
    },);
      /**
       The list the merged index holds: the dependency order of every file the folder holds after the move, whichever
       folder's move wrote it.
       */
    const writtenOrder: readonly string[] = dependencyOrder({ files: [
      ...files,
      ...beside,
    ], },);
      /**
       The entry lines the base index already carries, and the ones every index this merge replaces carries.
       */
    const own: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: base, },);
    /**
     The entry lines the indexes this move merged already carry, keyed by the file each names.
     */
    const carriedEntries: ReadonlyMap<string, readonly string[]> = new Map(carried.flatMap(function entries(one): readonly (readonly [
      string,
      readonly string[]
    ])[] {
      return [...docEntriesOf({ text: one.text, },),];
    },),);
    /**
     The entry each file's own list line, which an entry a standing index or a merged one already carries keeps as it
     stands.
     */
    const entries: readonly (readonly string[])[] = writtenOrder.map(function entry(name): readonly string[] {
      /**
       The entry a standing index or a merged one already carries for this file.
       */
      const held = own.get(name,)
        ?? carriedEntries.get(name,);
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
       The index the move writes: the standing index's top doc and list, with this folder's `mod` lines and `use` items
       after its own.
       */
    return {
      report: {
        path,
        blockOrder,
        writtenOrder,
        wroteList: true,
        ...(block?.jobSentence === undefined ? {} : { jobSentence: block.jobSentence, }),
        ...(block?.usesRow === undefined ? {} : { usesRow: block.usesRow, }),
      },
      text: mergedIndex({
        standing: indexWithEntries({
          text: base,
          entries,
        },),
        carried: carried.flatMap(function lines(one): readonly string[] {
          return carriedLinesOf({ text: one.text, },);
        },),
      },),
      merged: carried,
    };
  }
  /**
   The list the written index holds: the dependency order of every file the folder holds after the move.
   */
  const writtenOrder: readonly string[] = dependencyOrder({ files, },);
    /**
     The moved index's text as the move rewrote it: its own path rewrites stand there, and a text read from disk would
     write the folder the index left in front of every path the rewrite already answered.
     */
  const text: string = newSourceText.get(`src/${indexMoved.source}`,)
    ?? await readFile(
      join(
        crateRoot,
        'src',
        indexMoved.source,
      ),
      'utf8',
    );
  /**
   The files the index lists, in the order it lists them.
   */
  const listed: readonly string[] = indexListOf({ text, },);
  /**
   Whether the index's own list is wrong, which is the one case this move writes the list.
   */
  const wrong: boolean = (listed.length !== writtenOrder.length)
    || writtenOrder.some(function outOfOrder(
      name,
      position
    ): boolean {
      return listed[position] !== name;
    },);
  /**
   What this target folder's index carries, which the caller prints and the plan holds.
   */
  const report: IndexReport = {
    path,
    blockOrder,
    writtenOrder,
    wroteList: wrong,
    ...(block?.jobSentence === undefined ? {} : { jobSentence: block.jobSentence, }),
    ...(block?.usesRow === undefined ? {} : { usesRow: block.usesRow, }),
  };
  if (!wrong) return {
    report,
    merged: [],
  };
  return {
    report,
    text: indexWithList({
      text,
      order: writtenOrder,
      ...(block === undefined ? {} : { block, }),
    },),
    merged: [],
  };
}
