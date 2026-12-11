/**
 Every text a move writes, worked out before anything on disk changes: the path pairs, each file's new text, the `uses/`
 links, the folder rule's allow list, the published-name list, each target folder's index, and the page that keeps the top
 docs of the indexes the move replaces.

 @module
 */

import {
  join,
  relative,
} from 'node:path';
import type {
  PlacementData,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import {
  type TheMoveTexts,
  theNewTextOfEveryFile,
} from './native-source-folder-move-the-new-text-of-every-file.ts';
import {
  type PlanMoveOptions,
  type TheMovePaths,
  thePathsOfAMove,
} from './native-source-folder-move-the-paths-a-move-writes.ts';
import {
  linksAlreadyAimed,
  refuseTakenLinkNames,
} from './native-source-folder-move-refusing-a-taken-target.ts';
import { planAllowList, } from './native-source-folder-move-planning-the-allow-list.ts';
import {
  NO_ROW_NAMED_A_RENAMED_MODULE,
  planItemList,
  rewrittenItemRows,
} from './native-source-folder-move-the-published-name-list.ts';
import { planIndexes, } from './native-source-folder-move-planning-the-indexes.ts';
import {
  NO_OLD_TOP_DOCS_PAGE,
  planOldTopDocs,
} from './native-source-folder-move-the-top-docs-of-the-indexes-a-move-replaced.ts';
import { levelMoves, } from './native-source-folder-move-the-files-a-move-rewrites.ts';
import { modulePrefixOf, } from './native-source-folder-move-the-path-of-each-move.ts';
import { linkMoves, } from './native-source-folder-move-the-link-moves-of-a-move.ts';
import { shelfTexts, } from './native-source-folder-move-the-top-docs-of-a-shelf.ts';
import { wideningSummaryOf, } from './native-source-folder-move-the-widenings-of-a-move.ts';
import {
  SourceFolderMoveRefusalError,
  type IndexReport,
  type MadeLink,
  type MovedPath,
  type WritePlan,
} from './native-source-folder-move-types.ts';

/**
 Every text a move writes, worked out before anything on disk changes.

 @param plan - what the move was handed

 @returns every path the move renames, writes and removes, each file's new text, and what the move reports

 @throws SourceFolderMoveRefusalError when an allow-list line would name a use no file pair of the tree proves

 @example
 ```ts
 const plan = await planMove({ options, answer, blocks, layout, group, data, levelTake });
 ```
 */
export async function planMove(plan: PlanMoveOptions,): Promise<WritePlan> {
  /**
   The move's own options, which name the crate and the folders beside it.
   */
  const {options} = plan;
  /**
   The crate's root and the folder the move was handed.
   */
  const {
    crateRoot,
    sourceFolder,
  } = options;
  /**
   What the caller read before the move writes anything: the placement answer, the pages the target folder holds, the
   planning data, the group record and whether the source root's level goes.
   */
  const {
    answer,
    blocks,
    data,
    group,
    levelTake,
  } = plan;
  /**
   Every path the move renames and writes, read from the placement answer.
   */
  const movePaths: TheMovePaths = await thePathsOfAMove(plan,);
  /**
   The readings every later step of the move takes from its paths.
   */
  const {
    sourceRoot,
    oldFolder,
    leavingFiles,
    placements,
    placementMoved,
    splitIndexes,
    removed,
    carried,
    childFolders,
    folderPaths,
    modulePaths,
    newPathOf,
  } = movePaths;
  /**
   The path pairs this move rewrites, which every file's rewrite and every refusal reads.
   */
  const rewrites = movePaths.paths;
  /**
   Every file's text after the move, with the files it rewrote and the items and fields it widened.
   */
  const moveTexts: TheMoveTexts = await theNewTextOfEveryFile({
    options: plan.options,
    movePaths,
  },);
  /**
   The new text of every file, every file the move rewrote, the items and fields it widened, and both readings of every
   source file.
   */
  const {
    texts,
    rewritten,
    widened,
    widenedFields,
    newSourceText,
    oldSourceText,
  } = moveTexts;
  /**
   The `uses/` links the move renames, writes beside the ones a standing folder keeps, and removes.
   */
  const linkAnswer: {
    readonly links: readonly MovedPath[];
    readonly made: readonly MadeLink[];
    readonly removed: readonly string[];
  } = await linkMoves({
    crateRoot,
    sourceFolder,
    oldFolder,
    placements,
    newSourceText,
    sourceRoot,
    folderPaths,
    modulePaths,
    levelTake,
    ...(leavingFiles === undefined ? {} : { leaving: leavingFiles, }),
  },);
  /**
   Every link this move writes beside the ones a standing folder keeps, and the ones it removes.
   */
  const links: readonly MovedPath[] = linkAnswer.links;
  /**
   Every link this move would write whose name already holds a link pointing where the move would point it: an earlier
   move of another folder that lands in the same target folder wrote it, so the move keeps it and writes nothing.
   */
  const alreadyAimed: ReadonlySet<string> = await linksAlreadyAimed({
    crateRoot,
    links,
    sourceFolder,
    sourceRoot,
    levelTake,
    folderPaths,
  },);
  /**
   Every path a placement or a link of this move already carries, which the level's own list leaves out so nothing is
   renamed twice.
   */
  const carriedByTheMove: readonly string[] = [
    ...placementMoved,
    ...links,
  ].map(function oldPath(path): string {
    return path.from;
  },);
  /**
   Every path this move renames: the placed files, the links, and, when the level goes, every other entry of the source
   root's folder. The level's own list leaves out every path a placement or a link already carries, so nothing is renamed
   twice.
   */
  const moved: readonly MovedPath[] = [
    ...placementMoved,
    ...levelTake ? await levelMoves({
      crateRoot,
      sourceRoot,
      taken: new Set([
        ...carriedByTheMove,
        ...removed,
      ],),
    },) : [],
    ...links,
  ].filter(function notAlreadyAimed(path): boolean {
    return !alreadyAimed.has(path.from,);
  },);
  await refuseTakenLinkNames({
    crateRoot,
    moved,
  },);
  /**
   The allow list's new text, worked out from the lines the move renames, deletes and adds.
   */
  const allowList: WritePlan['allowList'] = await planAllowList({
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
  },);
  if (allowList.report
    .added
    .some(function unproven(line): boolean {
      return (line.usedBy
        .length
        === 0) || (line.stoodBefore
          .length
          === 0);
    },)) {
    for (const entry of allowList.report
      .added) if ((entry.usedBy
        .length
        === 0) || (entry.stoodBefore
          .length
          === 0)) console.error(
            'DBG unproven',
            JSON.stringify(entry,),
          );
    throw new SourceFolderMoveRefusalError(
      `'${allowList.path}' would gain a line for a use no file pair of the tree proves: ${allowList.report
        .added
        .map(function named(line): string {
        return line.line;
      },)
        .join('; ',)}`,
    );
  }
  /**
   The published-name list, whose keys the move renames in place.
   */
  const itemList: WritePlan['itemList'] = await planItemList({
    crateRoot,
    oldFolder,
    placements,
    sourceRoot,
    newPathOf,
    levelTake,
    ...(leavingFiles === undefined ? {} : {
      oldModulePath: modulePrefixOf({
        path: sourceRoot === ''
          ? sourceFolder
          : sourceFolder === sourceRoot
            ? ''
            : sourceFolder.slice(sourceRoot.length + 1,),
      }),
    }),
  },);
  /**
   The planning data's own rows for single items, whose key names the module of a file this move renames: a row keyed
   `<module>::<item>` would otherwise name a module the tree no longer holds, which the next folder's reading refuses.
   */
  const itemRows = await rewrittenItemRows({
    dataPath: options.dataPath,
    placements,
  },);
  if (itemRows !== NO_ROW_NAMED_A_RENAMED_MODULE) texts.set(
    relative(
      crateRoot,
      options.dataPath,
    ),
    itemRows,
  );
  /**
   The shelf's own index file, whose child line the move writes when it places a folder under that shelf.
   */
  for (const [path, text] of await shelfTexts({
    crateRoot,
    placements,
    group,
    texts,
  },)) texts.set(
    path,
    text,
  );
  /**
   Each target folder's index, with the list the move wrote and the text it wrote there.
   */
  const indexes: {
    readonly reports: readonly IndexReport[];
    readonly texts: ReadonlyMap<string, string>;
    readonly merged: readonly SplitIndexPlacement[];
  } = await planIndexes({
    crateRoot,
    placements,
    blocks,
    newSourceText,
    splitIndexes,
    group,
    data,
    rewrittenTexts: texts,
    ...(leavingFiles === undefined ? {} : { leaving: leavingFiles, }),
  },);
  for (const [path, text] of indexes.texts) texts.set(
    path,
    text,
  );
  /**
   Every index this move replaced: the ones a split answered, and the one-folder indexes it merged into an index that stood.
   */
  const replacedIndexes: readonly SplitIndexPlacement[] = [
    ...splitIndexes,
    ...indexes.merged,
  ];
  /**
   The page the old indexes' top docs are kept on, which a move that replaces no index leaves alone.

   A folder that keeps standing keeps its own index, so the record of an index this move retired is the answer's only
   while no file of the folder stays: a page that named an index the tree still holds would say an index was retired that
   stands.
   */
  const oldTopDocs = await planOldTopDocs({
    crateRoot,
    oldFolder: sourceFolder,
    splitIndexes: replacedIndexes,
    retiredIndexTopDocs: leavingFiles === undefined ? answer.retiredIndexTopDocs : [],
    message: options.message ?? '',
  },);
  if (oldTopDocs !== NO_OLD_TOP_DOCS_PAGE) texts.set(
    oldTopDocs.path,
    oldTopDocs.text,
  );
  /**
   The paths this move removes, and no path it writes: a split whose target index stands at the path of the index it
   replaces writes that index and keeps it, because a path unlinked after its write leaves a folder with no index at all
   and a formatter handed a path that is no longer there.
   */
  const removedPaths: readonly string[] = removed.filter(function stillRemoved(path): boolean {
    return !texts.has(path,);
  },);
  return {
    sourceRoot,
    levelTake,
    folderPaths,
    moved,
    rewritten,
    texts,
    allowList,
    itemList,
    index: indexes.reports,
    splitIndexes: replacedIndexes,
    removed: removedPaths,
    linksMade: linkAnswer.made,
    removedLinks: linkAnswer.removed,
    widened,
    widenedFields,
    widening: wideningSummaryOf({
      widened,
      widenedFields,
    },),
    ...(oldTopDocs === NO_OLD_TOP_DOCS_PAGE ? {} : { oldTopDocs, }),
    carried,
    rewrites,
    childFolders,
  };
}
