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
  SourceFolderMoveRefusal,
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

 @param options - the crate's root, the placements of the folder, the target tree's blocks, the rewritten sources, the
 group file, the texts the move already rewrote and the files that leave

 @returns one report for each index the move writes, and each index's new text

 @throws SourceFolderMoveRefusal when a target folder receives no `mod` line, or is a folder no record gives a sentence for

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
  const oldText: string | null = await textOrNothing({ path: join(
    crateRoot,
    oldIndexPath,
  ), },);
  if (oldText === null) return {
    reports: [],
    texts: new Map(),
  };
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
  const reports: IndexReport[] = [];
  const texts = new Map<string, string>();
  for (const target of [...new Set(leavingPlacements.map(function folderOf(placement): string {
    return placement.targetFolder;
  },),),].toSorted()) {
    /**
     A file of the folder that lands here, whose own folder is the target folder this index stands in.
     */
    const indexPlacement: FilePlacement | undefined = leavingPlacements.find(function landsHere(placement): boolean {
      return placement.targetFolder === target;
    },);
    if (indexPlacement === undefined) continue;
    const path: string = `src/${dirname(indexPlacement.target,)}/mod.rs`;
    const block: TargetBlock | undefined = blocks.get(target,);
    const files: readonly TargetFolderFile[] = filesOfTargetFolder({
      placements,
      newSourceText,
      target,
      testOnly,
    },);
    const writing: ReadonlySet<string> = new Set(files.map(function nameOf(file): string {
      return file.name;
    },),);
    const standing: string | null = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    if (standing === null) {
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
      const reported: string | undefined = split.reportedTargetFolders
        .find(function isHere(report): boolean {
          return report.targetFolder === target;
        },)
        ?.message;
      if (reported !== undefined) throw new SourceFolderMoveRefusal(reported,);
      const one = split.indexes
        .find(function isHere(index): boolean {
          return index.targetFolder === target;
        },);
      if (one === undefined) {
        throw new SourceFolderMoveRefusal(
          `the file ${indexPlacement.source} lands in the target folder '${target}', and the index read from '${leaving.folder}/mod.rs' placed no line there`,
        );
      }
      texts.set(
        path,
        one.text,
      );
      reports.push({
        path,
        blockOrder: namesOfBlock({ block, },),
        writtenOrder: dependencyOrder({ files, },),
        wroteList: true,
        jobSentence: block?.jobSentence,
        usesRow: block?.usesRow,
      },);
      continue;
    }
    /**
     The files the standing index lists that still stand beside it, whose order the top-doc rule reads.
     */
    const beside: readonly TargetFolderFile[] = await filesStandingBeside({
      crateRoot,
      folderPath: dirname(path,),
      listed: indexListOf({ text: standing, },),
      writing,
    },);
    const writtenOrder: readonly string[] = dependencyOrder({ files: [
      ...files,
      ...beside,
    ], },);
    const own: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: standing, },);
    const entries: readonly (readonly string[])[] = writtenOrder.map(function entry(name): readonly string[] {
      const held: readonly string[] | undefined = own.get(name,);
      if (held !== undefined) return held;
      return [entryLine({
        name,
        sentence: sentenceOfBlock({
          block,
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
      blockOrder: namesOfBlock({ block, },),
      writtenOrder,
      wroteList: true,
      jobSentence: block?.jobSentence,
      usesRow: block?.usesRow,
    },);
  }
  /**
   The lines the old folder's index loses: the `mod` line of each module that leaves with the comment lines above it, its
   `pub use` items, and its list entry, which the list is written again without.
   */
  const lost = new Set<number>();
  for (const item of parsed.items) {
    const whole: string = item.kind === 'use' ? item.lines
      .join('\n',) : item.declaration;
    const named: boolean = item.kind === 'mod'
      ? leaving.modules
        .includes(item.name,)
      : leaving.modules
        .some(function namesIt(module): boolean {
          return whole.includes(`${module}::`,);
        },);
    if (!named) continue;
    const first: number = item.line
      - item.block
        .length;
    const last: number = item.kind === 'use' ? (item.line
      + item.lines
        .length) - 1 : item.line;
    for (let at = first; at <= last; at += 1) lost.add(at,);
  }
  const kept: readonly string[] = oldNext.split('\n',)
    .filter(function stays(
      _line,
      position
    ): boolean {
      return !lost.has(position + 1,);
    },);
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

/**
 Every file one `#[cfg(test)]` declaration mounts, keyed by the folder the mounting file stands in and the file's name.

 A sidecar a production file mounts under `#[cfg(test)]` is no module of the folder: the layout rules read production
 code only, so the module tree holds no such file and an index that lists it names a file the rule does not read.

 @param options - every source file's text after the move, keyed by the path it stood at

 @returns each mounted file's `folder/name`, the folder being the mounting file's own folder before the move

 @example
 ```ts
 testOnlyNamesOf({ texts }); // Set { 'src/native/source_folder/odd_guest_tests.rs' }
 ```
 */
export function testOnlyNamesOf({ texts, }: {
  readonly texts: ReadonlyMap<string, string>;
},): ReadonlySet<string> {
  /**
   Each file a test-only declaration mounts.
   */
  const names = new Set<string>();
  for (const [path, text] of texts) {
    if ((!path.endsWith('.rs',)) || isATestFile({ path, },)) continue;
    /**
     The file's lines, which the gate and the declaration stand in.
     */
    const lines: readonly string[] = text.split('\n',);
    for (let at = 0; at < lines.length; at += 1) {
      if (lineOf({
        lines,
        position: at,
      },)
        .trim()
        !== '#[cfg(test)]') continue;
      /**
       The file the gate mounts, by its `#[path]` value or by the module name a `mod` line gives.
       */
      let mounted = '';
      for (let next = at + 1; (next < lines.length) && (next <= (at
        + 3)); next += 1) {
        /**
         The line under the gate, without the spaces in front of it.
         */
        const line: string = lineOf({
          lines,
          position: next,
        },)
          .trim();
        /**
         The `#[path]` value the gate writes, which is the file's own name relative to the mounting file.
         */
        const pathAttribute: string | undefined = /^#\[path = "([^"]+)"\]$/u.exec(line,)?.[1];
        if (pathAttribute !== undefined) {
          mounted = pathAttribute.split('/',)
            .at(-1,)
            ?? '';
          continue;
        }
        /**
         The module a `mod` line declares, which is its own file beside the mounting file.
         */
        const module: string | undefined = /^(?:pub(?:\([^)]*\))?\s+)?mod ([a-z0-9_]+);$/u.exec(line,)?.[1];
        if (module !== undefined) {
          if (mounted === '') mounted = `${module}.rs`;
          break;
        }
        if (!line.startsWith('#[',)) break;
      }
      if (mounted !== '') names.add(`${dirname(path,)}/${mounted}`,);
    }
  }
  return names;
}
