/**
 Every file's text after a move: the paths of each file rewritten, the narrowing widened where a user reaches it from another
 target folder, the crate root's own declarations, and the crate root's level taken off every path when the level goes.

 @module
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
import type {
  FilePlacement,
  PlacementAnswer,
} from './native-source-folder-placement.ts';
import { underSourceRoot, } from './source-root-paths.ts';
import { withoutLevel, } from './native-source-folder-move-the-path-of-each-move.ts';
import { widenedTextOf, } from './native-source-folder-move-a-user-in-another-folder.ts';
import { dropOneParent, } from './native-source-folder-move-the-crate-root-and-its-reexports.ts';
import { theCrateRootsTextOf, } from './native-source-folder-move-the-crate-roots-text-of-a-move.ts';
import { filesToRewrite, } from './native-source-folder-move-the-files-a-move-rewrites.ts';
import {
  bracedUseRewritesOf,
  changedLines,
  includeRewritesOf,
  superRewritesOf,
} from './native-source-folder-move-includes-and-path-attributes.ts';
import { pathAttributeRewritesOf, } from './native-source-folder-move-the-path-attributes-of-a-file.ts';
import { spellingsThatDisagree, } from './native-source-folder-move-a-file-that-writes-a-folder-twice.ts';
import { rewriteText, } from './native-source-folder-move-rewriting-a-files-text.ts';
import type {
  TheMovePaths,
} from './native-source-folder-move-the-paths-a-move-writes.ts';
import {
  SourceFolderMoveRefusal,
  type MoveOptions,
  type RewrittenFile,
  type Widened,
  type WidenedField,
} from './native-source-folder-move-types.ts';

/**
 Every text a move writes, and what each rewrite reports.
 */
export type TheMoveTexts = {
  /**
   Every file's new text, keyed by the path under the crate's root after the move.
   */
  readonly texts: Map<string, string>;
  /**
   Every file outside the moved folder whose text changed, with the lines that changed.
   */
  readonly rewritten: readonly RewrittenFile[];
  /**
   Every item the move widened, each with the proof that a user reaches it from another target folder.
   */
  readonly widened: readonly Widened[];
  /**
   Every field the move widened, each with the type whose visibility it takes.
   */
  readonly widenedFields: readonly WidenedField[];
  /**
   Every source file's text after the move, keyed by the path under the crate's root before the move.
   */
  readonly newSourceText: ReadonlyMap<string, string>;
  /**
   Every source file's text before the move, keyed by the path under the crate's root.
   */
  readonly oldSourceText: ReadonlyMap<string, string>;
};

/**
 Rewrites every file a move reads, and answers the text each path is written with.

 @param options - the move's own words

 @param movePaths - every path the move rewrites, both ends

 @returns every file's new text, the files it rewrote, the items and fields it widened, and every source file's old text

 @throws SourceFolderMoveRefusal when a file writes one carried folder two ways

 @example
 ```ts
 const texts = await theNewTextOfEveryFile({ options, answer, movePaths });
 ```
 */
export async function theNewTextOfEveryFile({
  options,
  movePaths,
}: {
  readonly options: MoveOptions;
  readonly movePaths: TheMovePaths;
},): Promise<TheMoveTexts> {
  const { crateRoot, } = options;
  const {
    sourceRoot,
    group,
    oldFolder,
    levelTake,
    leavingFiles,
    theFolderGoes,
    placements,
    placementMoved,
    paths,
    reexports,
    removed,
    carried,
    childFolders,
    declaredPairs,
    folderOf,
    newPathOf,
  } = movePaths;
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
    const placedHere = placements.find(function isThis(placement): boolean {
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
      next = theCrateRootsTextOf({
        text: next,
        crateRoot,
        oldFolder,
        placements,
        group,
        theFolderGoes,
        leavingFiles,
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
  return {
    texts,
    rewritten,
    widened,
    widenedFields,
    newSourceText,
    oldSourceText,
  };
}
