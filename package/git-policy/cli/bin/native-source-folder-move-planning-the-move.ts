/**
 Every text a move writes, worked out before anything on disk changes: the path pairs, each file's new text, the allow list,
 the published-name list and each target folder's index.
 */

import {
  existsSync,
} from 'node:fs';
import {
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
} from 'node:path';
import {
  reexportedItemsOf,
} from './native-one-index-per-target-folder-carrying-the-lines.ts';
import type {
  FilePlacement,
  PlacementAnswer,
  PlacementData,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import type {
  SourceLayout,
} from './native-source-layout.ts';
import {
  underSourceRoot,
} from './source-root-paths.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  spellingsThatDisagree,
} from './native-source-folder-move-a-file-that-writes-a-folder-twice.ts';
import {
  widenedTextOf,
} from './native-source-folder-move-a-user-in-another-folder.ts';
import {
  textOrNothing,
} from './native-source-folder-move-applying-a-move.ts';
import {
  includeRewritesOf,
  pathAttributeRewritesOf,
  bracedUseRewritesOf,
  superRewritesOf,
  changedLines,
} from './native-source-folder-move-includes-and-path-attributes.ts';
import {
  planAllowList,
} from './native-source-folder-move-planning-the-allow-list.ts';
import {
  planIndexes,
} from './native-source-folder-move-planning-the-indexes.ts';
import {
  linksAlreadyAimed,
  refuseTakenLinkNames,
} from './native-source-folder-move-refusing-a-taken-target.ts';
import {
  rewriteText,
} from './native-source-folder-move-rewriting-a-files-text.ts';
import {
  crateRootDeclaring,
  reexportsOfTheFilesLeaving,
  crateRootText,
  planOldTopDocs,
  dropOneParent,
} from './native-source-folder-move-the-crate-root-and-its-reexports.ts';
import {
  type TheFilesLeaving,
  theFilesAFolderKeeps,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  levelMoves,
  filesToRewrite,
} from './native-source-folder-move-the-files-a-move-rewrites.ts';
import {
  modulePathOfFolder,
  sourceFoldersInside,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  linkMoves,
} from './native-source-folder-move-the-link-moves-of-a-move.ts';
import {
  withoutLevel,
  targetFolderPaths,
  modulePrefixOf,
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  rewritePaths,
  folderPathOfPlacement,
  carriedFoldersOf,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import {
  planItemList,
  rewrittenItemRows,
} from './native-source-folder-move-the-published-name-list.ts';
import {
  shelfTexts,
} from './native-source-folder-move-the-top-docs-of-a-shelf.ts';
import {
  wideningSummaryOf,
} from './native-source-folder-move-the-widenings-of-a-move.ts';
import {
  type MovedPath,
  type RewrittenFile,
  type WidenedField,
  type Widened,
  type IndexReport,
  SourceFolderMoveRefusal,
  type MoveOptions,
  type TargetBlock,
  type PathRewrite,
  type CarriedFolder,
  type MadeLink,
  type WritePlan,
} from './native-source-folder-move-types.ts';

/**
 Works out every write of one move without touching the disk.

 @param options - the move's options, the placement the data gave and the target blocks

 @returns every path the move renames, every text it writes and what the two lists report

 @throws SourceFolderMoveRefusal when an allow-list line would be added without a proof

 @example
 ```ts
 const plan = await planMove({ options, answer, blocks });
 ```
 */
export async function planMove({
  options,
  answer,
  blocks,
  layout,
  group,
  data,
  levelTake,
  leaving,
}: {
  readonly options: MoveOptions;
  readonly answer: PlacementAnswer;
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  readonly layout: SourceLayout;
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
  readonly levelTake: boolean;
  readonly leaving?: TheFilesLeaving | undefined;
},): Promise<WritePlan> {
  const {
    crateRoot,
    sourceFolder,
  } = options;
  const sourceRoot: string = layout.sourceFolder;
  /**
   The old folder's name, which is the last segment of its path under `src/`.
   */
  const oldFolder: string = lastSegment({ path: sourceFolder, },);
  /**
   The files this move leaves in the folder, which is what a move keyed by the file answers and what a whole-folder move
   reads for itself: a folder already standing at one of its own target folders keeps the files whose rows name it there.
   */
  const leavingFiles: TheFilesLeaving | undefined = leaving ?? theFilesAFolderKeeps({
    answer,
    sourceFolder,
  },);
  /**
   Whether this move carries the whole folder away: the folder a whole-folder move places goes, and the folder a move of
   some of its files leaves keeps standing, its index and its links with it.
   */
  const theFolderGoes: boolean = (leavingFiles === undefined) || leavingFiles.theFolderGoes;
  /**
   Whether this move also takes the source root's own level.

   A file placed under a shelf is no longer a folder of the source root, and the target tree has no folder between
   `src/` and the program's folders, so this move takes the level once: every other entry of the source root's folder
   moves up with it, or the modules the crate root declares would name folders that are not there.
   */
  /**
   The placements as this move writes them, with the source root's level taken off every path when this move takes it.

   A move of some files also holds the files that stay where they stand, each placed at its own path, because a `super::`
   path and a `#[path]` attribute name a sibling whichever of the two the rewrite is written for.
   */
  const everyPlacement: readonly FilePlacement[] = leavingFiles === undefined ? answer.placements : leavingFiles.everyPlacement;
  const placements: readonly FilePlacement[] = levelTake
    ? everyPlacement.map(function withoutTheLevel(placement): FilePlacement {
      return {
        ...placement,
        target: withoutLevel({
          path: placement.target,
          sourceRoot,
        },),
      };
    },)
    : everyPlacement;
  /**
   The paths this move renames: each placed file a move carries, and, when the level goes, every other entry of the
   source root's folder.
   */
  const placementMoved: readonly MovedPath[] = placements
    .filter(function thisMoveCarries(placement): boolean {
      if (leavingFiles === undefined) return true;
      return leavingFiles.sources
        .includes(placement.source,);
    },)
    .map(function movedPath(placement): MovedPath {
      return {
        from: `src/${placement.source}`,
        to: `src/${placement.target}`,
      };
    },);
  /**
   The path rewrites a line naming a moved file or the moved folder needs, longest old path first.
   */
  const paths: PathRewrite[] = [...rewritePaths({
    placements,
    oldFolder,
    sourceFolder,
    sourceRoot,
    levelTake,
    theFolderGoes,
  },),];
  /**
   The rewrites a line naming an item through the old index's re-exports needs, which names the folder that now carries the
   re-export in the old folder's place.

   The path a user writes names the folder whose own index re-exports the item, which is the index's folder and not the
   folder this move was handed: a nested folder's index re-exports an item at `<outer>::<nested>::<item>`, and a rewrite
   keyed by the outer folder's name alone reaches no such path.
   */
  const reexports: PathRewrite[] = (leavingFiles === undefined) || leavingFiles.theFolderGoes
    ? []
    : [...await reexportsOfTheFilesLeaving({
      crateRoot,
      oldFolder,
      leaving: leavingFiles,
      placements,
    },),];
  if ((leavingFiles === undefined) || leavingFiles.theFolderGoes) {
    for (const placement of placements) {
      if (!placement.target
        .endsWith('/mod.rs',)) continue;
      /**
       The old index's own text, which a file already at its target needs no rewrite of.
       */
      const stood: string | null = await textOrNothing({ path: join(
        crateRoot,
        'src',
        placement.source,
      ), },);
      if (stood === null) continue;
      /**
       The segments a user's path names the index's own folder by, before and after the move: the folder's path under the
       source root, which a `crate::` path never carries the source root's own level in.
       */
      const indexFolder: string = modulePathOfFolder({
        path: dirname(placement.source,),
        sourceRoot,
      },)
        .split('/',)
        .join('::',);
      const targetFolder: string = modulePathOfFolder({
        path: dirname(placement.target,),
        sourceRoot,
      },)
        .split('/',)
        .join('::',);
      for (const item of reexportedItemsOf({ text: stood, },)) {
        for (const reexported of item.names) {
          reexports.push({
            from: `${indexFolder}::${reexported}`,
            to: `${targetFolder}::${reexported}`,
          },);
        }
      }
      /**
       The folder's own path, which a `use` item that names several of the folder's names at once writes:
       `use crate::<folder>::{ A, B };` names no one re-exported name, so the per-name rewrites above never meet it. The
       folder is written whole, so its segments become those of the folder its index lands in.
       */
      reexports.push(
        {
          from: `crate::${indexFolder}::`,
          to: `crate::${targetFolder}::`,
        },
        {
          from: `${indexFolder}::`,
          to: `${targetFolder}::`,
        },
      );

    }
    for (const split of answer.splitIndexes) {
      /**
       The segments a user's path names the index's own folder by, which its file path under the source root gives.
       */
      const indexFolder: string = modulePathOfFolder({
        path: dirname(split.source,),
        sourceRoot,
      },)
        .split('/',)
        .join('::',);
      for (const reexported of split.reexportedNames) {
        reexports.push({
          from: `${indexFolder}::${reexported}`,
          to: `${split.modulePath}::${reexported}`,
        },);
      }
    }

    /**
     The same rewrites, longest old path first, so a nested folder's own path is written before the folder above it.
     */
    reexports.sort(function longestFirst(
      left,
      right
    ): number {
      return right.from
        .length
        - left.from
          .length;
    },);
  }
  /**
   Each index the folder's own index was split into, with the target path this move writes it at.

   A folder this move leaves standing writes no index a split answered: its own index stands where it is, losing the lines
   of the files that leave, and each target folder a leaving file lands in gets its index from the leaving reading.
   */
  const splitIndexes: readonly SplitIndexPlacement[] = !theFolderGoes
    ? []
    : levelTake
      ? answer.splitIndexes
        .map(function withoutTheLevel(split): SplitIndexPlacement {
          return {
            ...split,
            target: withoutLevel({
              path: split.target,
              sourceRoot,
            },),
          };
        },)
      : answer.splitIndexes;
  /**
   Every path this move removes, which is the old index each split replaced.

   A folder this move leaves standing removes none: its own index is rewritten where it stands, never unlinked, so no path
   a split answered is both written and removed.
   */
  const removed: readonly string[] = !theFolderGoes
    ? []
    : answer.removedIndexes
      .map(function underTheCrate(path): string {
        return `src/${path}`;
      },);
  /**
   Every folder this move carries away, which every file it writes is asked about before the write.
   */
  const carried: readonly CarriedFolder[] = carriedFoldersOf({ paths, },);
  /**
   The source folders standing inside the moved one, which a `crate::` path names instead of the folder this move carries:
   a child folder is a folder of its own in the plan's move order, and this move rewrites no part of its path.
   */
  const childFolders: ReadonlySet<string> = await sourceFoldersInside({
    crateRoot,
    folder: sourceFolder,
  },);
  /**
   The folder-and-module pairs of every name a moved file's `#[path]` line declares.

   A file whose own name is the stem of the file such a line names is declared under the name the line gives, and the
   move's placement table is keyed by the file's stem: a path that names the declared name reaches no pair, so the pair is
   written here from the line the declaring file writes.
   */
  const declaredPairs: PathRewrite[] = [];
  /**
   Every file of this move that can declare a name: the files it places, and the indexes a split answered, whose own
   files no placement carries.
   */
  const declaringFiles: readonly string[] = [...new Set([
    ...placements.map(function placed(one): string {
      return one.source;
    },),
    ...answer.splitIndexes
      .map(function split(one): string {
        return one.source;
      },),
  ],),];
  for (const declaringPath of declaringFiles) {
    if (!declaringPath.endsWith('.rs',)) continue;
    /**
     The declaring file's own text, which holds the attribute and the name beside it.
     */
    const declaring: string | null = await textOrNothing({ path: join(
      crateRoot,
      'src',
      declaringPath,
    ), });
    if (declaring === null) continue;
    /**
     The segments a user's path names the declaring file's own folder by.
     */
    const declaringFolder: string = modulePathOfFolder({
      path: dirname(declaringPath,),
      sourceRoot,
    },)
      .split('/',)
      .join('::',);
    for (const found of declaring.matchAll(
      /#\[path = "(?<file>[^"]+\.rs)"\]\s*(?:\r?\n\s*)*(?:pub(?:\([^)]*\))?\s+)?mod (?<name>[A-Za-z0-9_]+);/gu,
    )) {
      /**
       The file the attribute names and the name the declaration gives it.
       */
      const file: string | undefined = found.groups
        ?.file;
      const name: string | undefined = found.groups
        ?.name;
      if ((file === undefined) || (name === undefined)) continue;
      /**
       The placement of the file the attribute names, which stands in the declaring file's own folder.
       */
      const target: FilePlacement | undefined = placements.find(function isThatFile(one): boolean {
        return `src/${dirname(declaringPath,)}/${file}` === `src/${one.source}`;
      },);
      if ((target === undefined) || (target.module === name)) continue;
      declaredPairs.push({
        from: `${declaringFolder}::${name}`,
        to: `${folderPathOfPlacement({ placement: target, },)}::${name}`,
      },);
    }
  }
  /**
   The path each target folder has after the move, which a line naming a folder is rewritten to.
   */
  const folderPaths: ReadonlyMap<string, string> = targetFolderPaths({ placements, },);
  /**
   The segments each target folder is named by after the move, which a `crate::` path holds and no source root enters.
   */
  const modulePaths: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [
    string,
    string
  ] {
    return [
      placement.targetFolder,
      placement.modulePath,
    ];
  },),);
  /**
   Every folder inside the moved folder, named whole: a `use` item that names a nested folder's several re-exports in one
   brace group writes the folder's path and no module of it, so the per-module rewrite above reaches no such line, and the
   folder's own path is rewritten to the path of the folder its files land in.
   */
  for (const placement of placements) {
    /**
     The nested folder's own path under the moved folder, and empty for a file standing beside the moved folder's index.
     */
    const nested: string = relative(
      sourceFolder,
      dirname(placement.source,),
    );
    if ((nested === '') || nested.startsWith('..',)) continue;
    /**
     The segments a user's path names the nested folder by, before and after the move.
     */
    const stood: string = modulePathOfFolder({
      path: dirname(placement.source,),
      sourceRoot,
    },)
      .split('/',)
      .join('::',);
    const goes: string = modulePathOfFolder({
      path: dirname(placement.target,),
      sourceRoot,
    },)
      .split('/',)
      .join('::',);
    /**
     The whole path of the nested folder, once for the folder rather than once for each of its files, and written only
     where no second target folder stands for it: a folder whose files land in several of them is named by a page's
     sentence, and a program's own path for it stands as it is.
     */
    if (paths.some(function namesTheFolder(one): boolean {
      return one.from === `src/${dirname(placement.source,)}/`;
    },)) continue;
    const targetsOfTheNestedFolder: readonly string[] = [...new Set(placements.filter(function standsInside(one): boolean {
      return dirname(one.source,) === dirname(placement.source,);
    },)
      .map(function folderOf(one): string {
        return dirname(one.target,);
      },),),];
    paths.push(
      {
        from: `${stood}::`,
        to: `${goes}::`,
      },
      {
        from: `src/${dirname(placement.source,)}/`,
        to: `src/${dirname(placement.target,)}/`,
        ...(targetsOfTheNestedFolder.length > 1 ? { aListOfEveryTargetFolder: true, } : {}),
      },
    );
  }
  /**
   The rewrites above, appended after the folder's own, longest old path first again.
   */
  paths.sort(function longestFirst(
    left,
    right
  ): number {
    return right.from
      .length
      - left.from
        .length;
  },);
  /**
   The target folder of each placed file, keyed by its path under the crate's root, which the widening reads a user's
   folder from.
   */
  const folderOf: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [
    string,
    string
  ] {
    return [
      `src/${placement.source}`,
      placement.targetFolder,
    ];
  },),);
  /**
   The old path of each moved file, so its rewritten text is written at its new path.
   */
  const newPathOf: ReadonlyMap<string, string> = new Map(placementMoved.map(function byOldPath(path): [
    string,
    string
  ] {
    return [
      path.from,
      path.to,
    ];
  },),);
  /**
   The crate's sources and ledgers, its two release documents, and the TypeScript, `mise.toml` and `e2e/` paths beside
   them that name sources.
   */
  const read: readonly string[] = await filesToRewrite({ options, },);
  /**
   The new text of every file, keyed by the path under the crate's root after the move.
   */
  const texts = new Map<string, string>();
  /**
   Every file outside the moved folder whose text changed, with the lines that changed.
   */
  const rewritten: RewrittenFile[] = [];
  /**
   Every item this move widens, with the proof that a user reaches it from another target folder, and every field it
   widens with the type whose visibility it takes.
   */
  const widened: Widened[] = [];
  const widenedFields: WidenedField[] = [];
  /**
   The old and new text of every source file, keyed by the path under the crate's root before the move.
   */
  const oldSourceText = new Map<string, string>();
  const newSourceText = new Map<string, string>();
  /**
   The crate root's own file, before the move.
   */
  const crateRootFile: string = `src/${underSourceRoot({
    sourceFolder: sourceRoot,
    path: 'lib.rs',
  },)}`;
  for (const path of read) {
    if (!existsSync(path,)) continue;
    const text: string = await readFile(
      path,
      'utf8',
    );
    const pathUnderCrate: string = relative(
      crateRoot,
      path,
    );
    if (pathUnderCrate.startsWith('src/',)) oldSourceText.set(
      pathUnderCrate,
      text,
    );
    /**
     The placement of this file, when this move places it, which a moved file is widened by.
     */
    const placedHere: FilePlacement | undefined = placements.find(function isThis(placement): boolean {
      return `src/${placement.source}` === pathUnderCrate;
    },);
    /**
     The path the text is written at: a placed file's own target, and every other entry of the source root moved up one
     level when this move takes the level.
     */
    const writtenAt: string = newPathOf.get(pathUnderCrate,)
      ?? (levelTake
        ? withoutLevel({
          path: pathUnderCrate,
          sourceRoot,
        },)
        : pathUnderCrate);
    /**
     Each relative `include_str!`, `include_bytes!` or `include!` path this file writes that names a file the move carries
     elsewhere: the path is read from the file's own folder, which the move changes.
     */
    const includeRewrites: ReadonlyMap<string, string> = pathUnderCrate.endsWith('.rs',)
      ? includeRewritesOf({
        source: pathUnderCrate,
        newSource: writtenAt,
        text,
        movedPaths: newPathOf,
      },)
      : new Map();
    /**
     Whether this move can change the file's text at all: a level take changes every path, a file naming the moved folder
     has its paths rewritten, a file holding a `#[path]` attribute or a `super::` path can change without naming the
     folder, because its sibling lands in another target folder, a file this move places can be widened, and a file whose
     `include!` path names a moved file changes with both ends.
     */
    const mayChange: boolean = levelTake
      || text.includes(oldFolder,)
      || text.includes('#[path =',)
      || text.includes('super::',)
      || (placedHere !== undefined)
      || (includeRewrites.size > 0);
    if (!mayChange) {
      if (pathUnderCrate.startsWith('src/',)) newSourceText.set(
        pathUnderCrate,
        text,
      );
      continue;
    }
    /**
     The text with every path rewritten, and the crate root's declaration given to the shelf when this file is that root.
     */
    let next: string = rewriteText({
      text,
      folder: oldFolder,
      sourceFolder: options.sourceFolder,
      placements,
      paths,
      reexports,
      superRewrites: superRewritesOf({
        source: pathUnderCrate,
        placements,
      },),
      bracedUses: bracedUseRewritesOf({
        text,
        source: pathUnderCrate,
        oldFolder,
        placements,
        theFolderGoes,
      },),
      declaredPairs,
      bareFolder: !path.endsWith('.ts',),
      namesEveryTargetFolder: path.endsWith('.md',),
      pathAttributes: await pathAttributeRewritesOf({
        source: pathUnderCrate,
        placements,
        text,
        crateRoot,
        sourceRoot,
      },),
      includes: includeRewrites,
      theFolderGoes,
    },);
    /**
     The narrowing this move widens: an item a user reaches from another target folder after the move, which the move
     writes `pub(crate)` and prints.
     */
    if ((placedHere !== undefined) && path.endsWith('.rs',)) {
      const widening: {
        readonly text: string;
        readonly widened: readonly Widened[];
        readonly fields: readonly WidenedField[]
      } = widenedTextOf({
        text: next,
        source: pathUnderCrate,
        placement: placedHere,
        folderOf,
        oldSourceText,
        ...(leavingFiles === undefined ? {} : { movedSources: new Set(leavingFiles.sources,), }),
      },);
      next = widening.text;
      widened.push(...widening.widened,);
      widenedFields.push(...widening.fields,);
    }
    if (levelTake) {
      next = dropOneParent({
        text: next,
        path: pathUnderCrate,
      },);
    }
    if (pathUnderCrate === crateRootFile) {
      next = theFolderGoes
        ? crateRootText({
          text: next,
          oldFolder,
          placements,
          group,
        },)
        : crateRootDeclaring({
          text: next,
          placements: placements.filter(function leaves(placement): boolean {
            if (leavingFiles === undefined) return false;
            return leavingFiles.sources
              .includes(placement.source,)
              && (!existsSync(join(
                crateRoot,
                'src',
                dirname(placement.target,),
              ),));
          },),
          group,
        },);
    }
    if (next === text) {
      if (pathUnderCrate.startsWith('src/',)) newSourceText.set(
        pathUnderCrate,
        text,
      );
      continue;
    }
    /**
     Whether this move removes the file it rewrote: a split folder's old index is carried into the indexes it becomes, so
     neither its rewritten text nor the formatter's list may name a path the same move unlinks.
     */
    const removedHere: boolean = removed.includes(pathUnderCrate,);
    if (removedHere) {
      if (pathUnderCrate.startsWith('src/',)) newSourceText.set(
        pathUnderCrate,
        next,
      );
      continue;
    }
    /**
     The file's own two halves, which must name one place for every folder this move carries: a file that writes one
     folder's name as a path the move rewrites and as a spelling it does not is refused before anything is written.
     */
    const disagreements: readonly string[] = spellingsThatDisagree({
      path: writtenAt,
      before: text,
      after: next,
      carried,
      rewrites: paths,
      sourceRoot,
      childFolders,
    },);
    if (disagreements.length > 0) throw new SourceFolderMoveRefusal(disagreements.join(' ',),);
    texts.set(
      writtenAt,
      next,
    );
    if (pathUnderCrate.startsWith('src/',)) newSourceText.set(
      pathUnderCrate,
      next,
    );
    if (!placementMoved.some(function isMoved(path): boolean {
      return path.from === pathUnderCrate;
    },)) {
      rewritten.push({
        path: writtenAt,
        lines: changedLines({
          before: text,
          after: next,
        },),
      },);
    }
  }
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
        ...placementMoved,
        ...links,
      ].map(function oldPath(path): string {
        return path.from;
      },)
        .concat(removed,),),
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
    throw new SourceFolderMoveRefusal(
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
  const itemRows: string | undefined = await rewrittenItemRows({
    options,
    placements,
  },);
  if (itemRows !== undefined) texts.set(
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
  const oldTopDocs: WritePlan['oldTopDocs'] = await planOldTopDocs({
    crateRoot,
    oldFolder: sourceFolder,
    splitIndexes: replacedIndexes,
    retiredIndexTopDocs: leavingFiles === undefined ? answer.retiredIndexTopDocs : [],
    message: options.message ?? '',
  },);
  if (oldTopDocs !== undefined) texts.set(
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
    oldTopDocs,
    carried,
    rewrites: paths,
    childFolders,
  };
}
