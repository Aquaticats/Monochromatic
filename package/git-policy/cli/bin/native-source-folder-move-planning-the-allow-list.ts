/**
 The folder rule's allow list after a move: every line it renames, deletes and adds, with the report a person reads.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';
import type {
  FilePlacement,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  refuseLinesNamingAFolderTheMoveTookAway,
  reconcileUseLines,
} from './native-source-folder-move-reconciling-the-allow-list.ts';
import {
  postMoveFolderGraph,
  linkPathsNow,
  firstOfEach,
  reportAddedLines,
  countByFirstWord,
} from './native-source-folder-move-the-allow-list-graph.ts';
import {
  allowLine,
} from './native-source-folder-move-the-allow-list-lines.ts';
import {
  withoutLevel,
  folderAfterTheMove,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  NO_ALLOW_LINE_ANSWER,
  type AddedAllowLine,
  type AllowLineAnswer,
  type AllowListReport,
  type MovedPath,
} from './native-source-folder-move-types.ts';

/**
 What the folder rule's allow list becomes, and what the move did to each line.

 The rule matches a raw key line by its whole text, so a line naming the moved folder is rewritten where the folder's own
 path stands. A `missing-link` line whose link the move wrote is deleted, because the finding it tolerated is gone. A
 `uses` line whose endpoint named the moved folder becomes one line per target folder the use reaches, and every added
 line carries the files that made the use before the move.

 @param crateRoot - the crate's root

 @param oldFolder - the old folder's name

 @param sourceFolder - the folder the move was handed

 @param placements - the files the move places

 @param links - every link the move writes

 @param removed - the paths the move removes

 @param oldSourceText - every source file's text before the move

 @param newSourceText - every source file's text after the move

 @param folderPaths - the path each target folder has after the move

 @param modulePaths - the segments each target folder is named by after the move

 @param levelTake - whether the move takes the source root's level

 @param sourceRoot - the source root the crate's sources stand below

 @param group - the group record each target folder belongs to

 @param splitIndexes - the indexes a split folder answered

 @returns the file's new text and what the move did to it

 @throws SourceFolderMoveRefusalError when a line naming the moved folder is a shape the tool does not rewrite

 @example
 ```ts
 const allowList = await planAllowList({ crateRoot, oldFolder, answer, links, oldSourceText, newSourceText });
 ```
 */
export async function planAllowList({
  crateRoot,
  oldFolder,
  sourceFolder,
  placements,
  links,
  removed,
  oldSourceText,
  newSourceText,
  folderPaths,
  modulePaths,
  levelTake,
  sourceRoot,
  group,
  splitIndexes,
}: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly sourceFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly links: readonly MovedPath[];
  readonly removed: readonly string[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly modulePaths: ReadonlyMap<string, string>;
  readonly levelTake: boolean;
  readonly sourceRoot: string;
  readonly group: TheGroupOfEachTargetFolder;
  readonly splitIndexes: readonly SplitIndexPlacement[];
},): Promise<{
  readonly path: string;
  readonly text: string;
  readonly report: AllowListReport
}> {
  /**
   The folder rule's list, which the move rewrites.
   */
  const path: string = join(
    crateRoot,
    'layout-allow-list',
    'folder-rule.txt',
  );
  /**
   The list's own text before the move.
   */
  const text: string = await readFile(
    path,
    'utf8',
  );
  /**
   The list's own lines.
   */
  const lines: readonly string[] = text.split('\n',);
  /**
   The lines before the list itself, which stay as they stand.
   */
  const headerEnd: number = lines.findIndex(function isData(line): boolean {
    return (line !== '') && (!line.startsWith('#',));
  },);
  /**
   The lines that stand before the list's own entries.
   */
  const header: readonly string[] = lines.slice(
    0,
    headerEnd,
  );
  /**
   The list's own entries, with every blank line left out.
   */
  const data: readonly string[] = lines.slice(headerEnd,)
    .filter(function isEntry(line): boolean {
      return line !== '';
    },);
  /**
   The new lines the move writes, each with what it reports.
   */
  const kept: string[] = [];
  /**
   Each line the move rewrites in place, with the lines it becomes.
   */
  const renamed: {
    readonly from: string;
    readonly to: readonly string[]
  }[] = [];
  /**
   Each line the move empties, whose finding it answers elsewhere.
   */
  const emptied: string[] = [];
  /**
   Each line the move adds, with the file pair that proves it.
   */
  const added: AddedAllowLine[] = [];
  for (const line of data) {
    /**
     The lines the branch reads the line as, and nothing when no branch of the list is this line's.
     */
    const next = allowLine({
      line,
      oldFolder,
      sourceFolder,
      placements,
      links,
      oldSourceText,
      newSourceText,
      folderPaths,
      modulePaths,
      crateRoot,
      sourceRoot,
      group,
      splitIndexes,
      levelTake,
    },);
    if (next === NO_ALLOW_LINE_ANSWER) {
      kept.push(line,);
      continue;
    }
    if (next.lines
      .length
      === 0) {
      emptied.push(line,);
      continue;
    }
    if ((next.lines
      .length
      > 0) && (next.lines[0] !== line)) {
      renamed.push({
        from: line,
        to: next.lines,
      },);
    }
    kept.push(...next.lines,);
    added.push(...next.added,);
  }
  /**
   One line with the source root's own level taken off every path, when this move takes it: a line names a folder of the
   crate, and every folder of the crate moves up with the level.

   @param line - the line as the list would hold it after the move

   @returns the line with the level taken off it
   */
  function withoutTheLevel(line: string): string {
    if (!levelTake) return line;
    return line.split(`src/${sourceRoot}/`,)
      .join('src/',)
      .split(`${sourceRoot}/`,)
      .join('',);
  }
  /**
   Every `uses/` link the move leaves, each by the path it stands at after the move: a link the move renames takes its new
   path, and every other link keeps its own with the source root's level taken off when this move takes it.
   */
  const linkPaths: ReadonlySet<string> = new Set([
    ...(await linkPathsNow({ crateRoot, },)).map(function afterTheMove(linkPath): string {
      /**
       The link's own new path, when this move renames it.
       */
      /**
       The link this one stands for after the move, and nothing when the move leaves it where it stands.
       */
      const movesTheLink = links.find(function fromThatPath(link): boolean {
        return link.from === linkPath;
      },);
      if (movesTheLink !== undefined) return movesTheLink.to;
      return levelTake ? withoutLevel({
        path: linkPath,
        sourceRoot,
      },) : linkPath;
    },),
    ...links.map(function newPath(link): string {
      return link.to;
    },),
  ],);
  /**
   The path under `src/` each target folder has after the move, which a line's end names.
   */
  const targetPaths: ReadonlySet<string> = new Set([...new Set(folderPaths.values(),),].map(function underSrc(folderPath): string {
    return `src/${folderPath}`;
  },),);
  /**
   The list's `uses` and `missing-link` lines, read against the folder graph the move leaves.
   */
  const reconciled: {
    readonly lines: readonly string[];
    readonly added: readonly AddedAllowLine[];
    readonly deleted: readonly string[]
  } = reconcileUseLines({
    lines: kept.map(withoutTheLevel,),
    graph: postMoveFolderGraph({
      placements,
      newSourceText,
      levelTake,
      sourceRoot,
      unlinked: new Set(removed,),
    },),
    targetPaths,
    linkPaths,
  },);
  /**
   The lines the list keeps after the reconciliation.
   */
  const usedLines: readonly string[] = reconciled.lines;
  added.push(...reconciled.added,);
  emptied.push(...reconciled.deleted,);
  /**
   The line of the list each line the move writes in place of one stands on, which a refusal names: a reader finds the
   line the list holds now, not one the refused move would have written.
   */
  const stoodOn: ReadonlyMap<string, string> = new Map(renamed.flatMap(function eachLine(entry): readonly (readonly [
    string,
    string
  ])[] {
    return entry.to
      .map(function standsOn(line): readonly [
        string,
        string
      ] {
        return [
          withoutTheLevel(line,),
          withoutTheLevel(entry.from,),
        ];
      },);
  },),);
  refuseLinesNamingAFolderTheMoveTookAway({
    lines: usedLines,
    stoodOn,
    placements,
    removed,
    oldSourceText,
    oldPath: folderAfterTheMove({
      path: `src/${sourceFolder}`,
      levelTake,
      sourceRoot,
    },),
    levelTake,
    sourceRoot,
  },);
  /**
   The lines the list holds after the move, each once: a list that names one finding twice is not a list the reader of
   an allow list accepts, and two old lines may empty into one new line, or into a line the list already holds.
   */
  const held: ReadonlySet<string> = new Set(usedLines.map(withoutTheLevel,),);
  /**
   The list's lines after the move, in code unit order.
   */
  const sorted: readonly string[] = [...held,].toSorted();
  /**
   The lines the list held before the move, which no second copy may name.
   */
  const stood: ReadonlySet<string> = new Set(data.map(withoutTheLevel,),);
  /**
   Each line the move wrote in place of one old line, with the lines the list gains: a line the list held already is no
   line this move added, and the old line's finding is answered where that line stands.
   */
  const renamedOnce: readonly {
    readonly from: string;
    readonly to: readonly string[]
  }[] = renamed
    .map(function writtenLines(entry): {
      readonly from: string;
      readonly to: readonly string[]
    } {
      return {
        from: entry.from,
        to: firstOfEach({
          values: entry.to
            .map(withoutTheLevel,)
            .filter(function stands(line): boolean {
              return held.has(line,) && (!stood.has(line,));
            },),
        },),
      };
    },);
  /**
   Each line the list loses: one the move emptied, and one whose own replacements the list already holds.
   */
  const deleted: readonly string[] = [
    ...emptied,
    ...renamedOnce.filter(function lost(entry): boolean {
      return entry.to
        .length
        === 0;
    },)
      .map(function from(entry): string {
        return entry.from;
      },),
  ];
  /**
   The text the list is written with.
   */
  const nextText: string = `${[
    ...header,
    ...sorted,
  ].join('\n',)}\n`;
  return {
    path: relative(
      crateRoot,
      path,
    ),
    text: nextText,
    report: {
      path: relative(
        crateRoot,
        path,
      ),
      beforeLines: data.length,
      afterLines: sorted.length,
      beforeByFirstWord: countByFirstWord({ lines: data, },),
      afterByFirstWord: countByFirstWord({ lines: sorted, },),
      renamed: renamedOnce.filter(function changed(entry): boolean {
        return entry.to
          .length
          > 0;
      },),
      deleted,
      added: reportAddedLines({
        added: added.map(function writtenLine(entry): AddedAllowLine {
          return {
            ...entry,
            line: withoutTheLevel(entry.line,),
          };
        },),
        held,
        stood,
      },),
    },
  };
}
