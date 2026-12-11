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
} from './native-source-folder-move-the-files-a-target-folder-holds.ts';
import {
  theIndexesOfTheFilesLeaving,
  testOnlyNamesOf,
} from './native-source-folder-move-the-indexes-of-a-split-folder.ts';
import {
  targetsOf,
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  type IndexReport,
  SourceFolderMoveRefusal,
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

 @param options - the crate's root, the placement, the blocks, the rewritten sources, the indexes a split answered, the
 group file and the planning data, whose folder table names a child folder that already stands at its own target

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
  readonly leaving?: TheFilesLeaving | undefined;
},): Promise<{
  readonly reports: readonly IndexReport[];
  readonly texts: ReadonlyMap<string, string>;
  readonly merged: readonly SplitIndexPlacement[];
}> {
  /**
   The files a `#[cfg(test)]` declaration mounts, which the layout rules read as no module of the folder they stand in.
   */
  const testOnly: ReadonlySet<string> = testOnlyNamesOf({ texts: newSourceText, },);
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
     Every index this move lands in the target folder, which is one index for a folder of one target and can be two when
     the move's walk reads a folder inside the moved one, as a parent folder and its child folder are.
     */
    const indexesHere: readonly FilePlacement[] = placements.filter(function isIndex(placement): boolean {
      return (placement.targetFolder === target)
        && placement.target
          .endsWith('/mod.rs',);
    },);
    if (indexesHere.length === 0) continue;
    /**
     The index the folder's index is read from: the one whose source folder is the target folder's own, and otherwise the
     shallowest, so the order the walk found them in decides nothing.
     */
    const indexMoved: FilePlacement = [...indexesHere,].toSorted(function baseFirst(
      left,
      right
    ): number {
      /**
       Whether each index's source folder is the target folder's own name.
       */
      const leftIsTheFolder: boolean = lastSegment({ path: dirname(left.source,), },) === target;
      const rightIsTheFolder: boolean = lastSegment({ path: dirname(right.source,), },) === target;
      if (leftIsTheFolder !== rightIsTheFolder) return leftIsTheFolder ? -1 : 1;
      return left.source
        .length
        - right.source
          .length;
    },)[0] ?? indexesHere[0] as FilePlacement;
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
    const block: TargetBlock | undefined = blocks.get(target,);
    const blockOrder: readonly string[] = block === undefined ? [] : block.files
      .map(function nameOf(row): string {
        return row.name;
      },);
    const path: string = `src/${indexMoved.target}`;
    /**
     The index the target folder already holds, read before anything moves: an earlier move's index, or an index the tree
     held before any move. A file that already stands at its own target holds itself, and no merge is made of it.
     */
    const standing: string | null = indexMoved.source === indexMoved.target
      ? null
      : await textOrNothing({ path: join(
        crateRoot,
        path,
      ), },);
    if ((standing !== null) || (otherIndexes.length > 0)) {
      /**
       The index the folder's top doc and list are read from: the index that already stands, and otherwise the base
       index's own text, which one move of a parent folder and a child folder writes for the first time.
       */
      const base: string = standing ?? await readFile(
        join(
          crateRoot,
          'src',
          indexMoved.source,
        ),
        'utf8',
      );
      /**
       Every index this merge replaces, read as one index for the one target folder it lands in: an index that already
       stands is replaced by the merge, and an index this move carries is replaced by the folder's one index.
       */
      const replacing: readonly FilePlacement[] = standing === null ? otherIndexes : [
        indexMoved,
        ...otherIndexes,
      ];
      const carried: SplitIndexPlacement[] = [];
      for (const each of replacing) {
        const split: ReturnType<typeof splitIndex> = splitIndex({
          file: {
            path: each.source,
            module: each.module,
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
        if ('refusals' in split) throw new SourceFolderMoveRefusal(split.refusals
          .join('\n',),);
        /**
         This folder's own index for the target folder, and nothing when the splitting module placed none there.
         */
        const one: SplitIndexPlacement | undefined = split.indexes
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
      const carriedEntries: ReadonlyMap<string, readonly string[]> = new Map(carried.flatMap(function entries(one): readonly (readonly [
        string,
        readonly string[]
      ])[] {
        return [...docEntriesOf({ text: one.text, },),];
      },),);
      const entries: readonly (readonly string[])[] = writtenOrder.map(function entry(name): readonly string[] {
        const held: readonly string[] | undefined = own.get(name,)
          ?? carriedEntries.get(name,);
        if (held !== undefined) return held;
        return [entryLine({
          name,
          sentence: sentenceOfBlock({
            block,
            name,
          },),
        },),];
      },);
      /**
       The index the move writes: the standing index's top doc and list, with this folder's `mod` lines and `use` items
       after its own.
       */
      texts.set(
        path,
        mergedIndex({
          standing: indexWithEntries({
            text: base,
            entries,
          },),
          carried: carried.flatMap(function lines(one): readonly string[] {
            return carriedLinesOf({ text: one.text, },);
          },),
        },),
      );
      reports.push({
        path,
        blockOrder,
        writtenOrder,
        wroteList: true,
        jobSentence: block?.jobSentence,
        usesRow: block?.usesRow,
      },);
      merged.push(...carried,);
      continue;
    }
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
    const listed: readonly string[] = indexListOf({ text, },);
    const wrong: boolean = (listed.length !== writtenOrder.length)
      || writtenOrder.some(function outOfOrder(
        name,
        position
      ): boolean {
        return listed[position] !== name;
      },);
    const report: IndexReport = {
      path,
      blockOrder,
      writtenOrder,
      wroteList: wrong,
      jobSentence: block?.jobSentence,
      usesRow: block?.usesRow,
    };
    reports.push(report,);
    if (!wrong) continue;
    texts.set(
      path,
      indexWithList({
        text,
        order: writtenOrder,
        block,
      },),
    );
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
    const beside: readonly TargetFolderFile[] = standing === null
      ? []
      : await filesStandingBeside({
        crateRoot,
        folderPath: dirname(path,),
        listed: indexListOf({ text: standing, },),
        writing,
      },);
    /**
     The entry lines the standing index already carries, and the ones the split carries, each keyed by its file.
     */
    const own: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: standing ?? '', },);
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
      const held: readonly string[] | undefined = own.get(name,)
        ?? carried.get(name,);
      if (held !== undefined) return held;
      return [entryLine({
        name,
        sentence: sentenceOfBlock({
          block,
          name,
        },),
      },),];
    },);
    /**
     The index the move writes: the splitting module's own text where the folder holds no index, and the standing index
     with the carried items after its own and the list of every file where it holds one.
     */
    const written: string = standing === null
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
      blockOrder: namesOfBlock({ block, },),
      writtenOrder,
      wroteList: standing !== null,
      jobSentence: block?.jobSentence,
      usesRow: block?.usesRow,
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
      .replace(
      /^src\//u,
      '',
      );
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
