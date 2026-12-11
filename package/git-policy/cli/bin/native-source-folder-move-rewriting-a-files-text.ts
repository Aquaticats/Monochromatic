/**
 One file's text with every path that names the moved folder rewritten, which is the move's single rewriting pass.
 */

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
} from './native-source-folder-placement.ts';
import {
  sourceTreeFiles,
} from './source-tree-files.ts';
import {
  useNamesKept,
  replaceWholePath,
} from './native-source-folder-move-a-file-that-writes-a-folder-twice.ts';
import {
  escapeForRegExp,
  modulePathOf,
  folderPathOfPlacement,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import type {
  PathRewrite,
} from './native-source-folder-move-types.ts';

/**
 The rewritten text of one file, with every module path and source path the moved folder's names stand for.

 @param options - the file's text, the old folder's name, the placements, the path rewrites, the re-export rewrites,
 whether the bare name is rewritten, and whether the file is a page that names every target folder

 @returns the text with every path rewritten

 @example
 ```ts
 const next = rewriteText({ text, folder: 'lock', placements, paths, bareFolder: true });
 ```
 */
export function rewriteText({
  text,
  folder,
  sourceFolder = folder,
  placements,
  paths,
  reexports = [],
  superRewrites = [],
  pathAttributes = [],
  includes = new Map(),
  bracedUses = [],
  declaredPairs = [],
  bareFolder,
  theFolderGoes = true,
  namesEveryTargetFolder = false,
}: {
  readonly text: string;
  readonly folder: string;
  readonly sourceFolder?: string | undefined;
  readonly placements: readonly FilePlacement[];
  readonly paths: readonly PathRewrite[];
  readonly reexports?: readonly PathRewrite[] | undefined;
  readonly superRewrites?: readonly PathRewrite[] | undefined;
  readonly pathAttributes?: readonly PathRewrite[] | undefined;
  readonly includes?: ReadonlyMap<string, string> | undefined;
  readonly bracedUses?: readonly PathRewrite[] | undefined;
  /**
   The folder-and-module pairs of the names a `#[path]` line declares, which no placement is keyed by.
   */
  readonly declaredPairs?: readonly PathRewrite[] | undefined;
  readonly bareFolder: boolean;
  readonly theFolderGoes?: boolean | undefined;
  readonly namesEveryTargetFolder?: boolean | undefined;
},): string {
  /**
   The text as each `super::` path, each `#[path]` value, each re-exported name and each source path rewrites it, longest
   old path first.
   */
  let next: string = useNamesKept({
    text,
    folder,
    placements,
  },);
  /**
   Every include rewrites its literal wherever the macro writes it, on one line or on the three lines a formatter lays a
   long call out over: the literal stands in a group of whitespace after the macro's name, and the whitespace the file
   wrote stays as it is, so a call formatted across lines stays formatted that way.
   */
  for (const [named, rewritten] of includes) {
    for (const macro of [
      'include_str!',
      'include_bytes!',
      'include!',
    ]) {
      next = next.replaceAll(
        new RegExp(
          `(${macro}\\(\\s*)"${escapeForRegExp({ text: named, },)}"`,
          'gu',
        ),
        `$1"${rewritten}"`,
      );
    }
  }
  /**
   One path as the file writes it, replaced only where it stands whole, and a folder's list of every target folder written
   only in a page that names every one of them: a folder named as the beginning of a longer path is a different folder, and
   a quoted filesystem path a folder's name stands in is left as it is.
   */
  function onePath({
    text,
    path
  }: {
    readonly text: string;
    readonly path: PathRewrite;
  },): string {
    if ((path.aListOfEveryTargetFolder === true) && (!namesEveryTargetFolder)) return text;
    if (path.aWholePath !== true) return replaceWholePath({
      text,
      from: path.from,
      to: path.to,
    },);
    return text.replaceAll(
      new RegExp(
        `(?<![A-Za-z0-9_-])${escapeForRegExp({ text: path.from, },)}(?![A-Za-z0-9_*-])`,
        'gu',
      ),
      function standsFor(): string {
        return path.to;
      },
    );
  }
  for (const path of [
    ...pathAttributes,
    ...superRewrites,
    ...paths,
  ]) next = onePath({
    text: next,
    path,
  },);
  /**
   The folder-and-module pairs a path writes, which a move of some files rewrites before the paths that introduce new
   `crate::` paths: a `super::` rewrite writes a sibling's own crate path, and a pair read again would rewrite the segment
   it just wrote into the doubled path `crate::<shelf>::<shelf>::<folder>::<module>`.
   */
  function pairsOf(text: string,): string {
    let pairs = text;
    /**
     A move of some files rewrites the pairs of the files it carries: a file that stays stands where its own crate path
     already names it, and rewriting that path against itself writes the shelf's segment twice.
     */
    for (const placement of theFolderGoes ? placements : placements.filter(function leaves(one): boolean {
      return one.source !== one.target;
    },)) {
      /**
       The folders between the moved folder and the file, which a file of a nested folder carries in its crate path: a
       module of `health/doctor_zfs_route` is named `health::doctor_zfs_route::<module>`, not `health::<module>`.
       */
      const nested: string = relative(
        sourceFolder,
        dirname(placement.source,),
      );
      const named: string = [
        ...nested === '' ? [] : nested.split('/',),
        placement.module,
      ].join('::',);
      pairs = pairs.replaceAll(
        new RegExp(
          `(?<![A-Za-z0-9_])${escapeForRegExp({ text: `${folder}::${named}`, },)}(?![A-Za-z0-9_])`,
          'gu',
        ),
        modulePathOf({ placement, },),
      );
    }
    /**
     The names a `#[path]` line declares, which no placement is keyed by: a file whose own name is the stem of the file the
     line names is declared under the name the line gives, and a path that names the declared name reaches the file's own
     target folder.
     */
    for (const declared of declaredPairs) {
      pairs = replaceWholePath({
        text: pairs,
        from: declared.from,
        to: declared.to,
      },);
    }
    return pairs;
  }
  /**
   Each carried line's own paths are replaced only where they stand whole, and a quoted filesystem path a folder's name
   stands in is left as it is: `replaceWholePath` holds both rules for every rewrite here.

   A page that names every target folder takes the rewrite of a folder whose files land in several of them, and a file
   that names one folder leaves that list as it stands.
   */
  for (const path of [
    ...bracedUses,
    ...pathAttributes,
    ...superRewrites,
    ...paths,
  ]) next = onePath({
    text: next,
    path,
  },);
  /**
   The re-exported names and the moved indexes' own paths are rewritten after the module paths above: a folder's own path
   stands at the beginning of every `folder::module` pair, and a rewrite of it that ran first would leave the module's name
   where the pair's module was meant, so the module rewrite would meet no pair at all.
   */
  /**
   The folder-and-module pairs come before the re-exported names: a folder's own path stands at the beginning of every
   `folder::module` pair, so a rewrite of it that ran first would leave the module's name where the pair's module was
   meant, and the pair rewrite would meet no pair at all.
   */
  next = pairsOf(next,);
  for (const path of reexports) {
    next = replaceWholePath({
      text: next,
      from: path.from,
      to: path.to,
    },);
  }
  const first: FilePlacement | undefined = placements[0];
  if (theFolderGoes && (first !== undefined)
    && placements.every(function oneFolder(placement): boolean {
      return (placement.targetFolder === first.targetFolder) && (placement.shelf === first.shelf);
    },)) {
    /**
     The segments the folder is named by after the move.
     */
    const targetPath: string = folderPathOfPlacement({ placement: first, },);
    /**
     The folder itself, named as a path: `use crate::<folder>::{ A, B };` puts the path on one line and its items on the
     lines below, and `use crate::<folder>::<item>;` names an item the folder re-exports, so neither is a
     `folder::module` pair this move's other rewrite reaches. A path left as it was names a folder the crate no longer
     holds.

     The segments this target folder is named by are written in front of the folder once: the module rewrites above may
     already have put them there, and a folder named under its own new segments takes no second one.
     */
    next = next.replaceAll(
      `crate::${folder}::`,
      `crate::${targetPath}::`,
    );
    next = next.replaceAll(
      new RegExp(
        `(?<![A-Za-z0-9_:])${escapeForRegExp({ text: folder, },)}::`,
        'gu',
      ),
      `${targetPath}::`,
    );
    if (bareFolder) next = next.replaceAll(
      `\`${folder}\``,
      `\`${first.targetFolder}\``,
    );
  }
  return next;
}

/**
 Every Rust source of one crate, keyed by its path under the crate's root, read once for a run.

 A dry run answers every folder's widenings and a real run answers one folder's, and both need every source file's text
 because a user of an item can stand in any folder. The reading is kept per crate's root, so a sweep of every folder reads
 the tree once.

 @param options - the crate's root

 @returns each source file's text, keyed by its path under the crate's root

 @example
 ```ts
 const sources = await sourceTextsOf({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
const SOURCE_TEXTS = new Map<string, ReadonlyMap<string, string>>();

export async function sourceTextsOf({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<ReadonlyMap<string, string>> {
  /**
   The tree already read for this crate's root, which a sweep of every folder reads once.
   */
  const held: ReadonlyMap<string, string> | undefined = SOURCE_TEXTS.get(crateRoot,);
  if (held !== undefined) return held;
  /**
   Every source file's text, keyed by its path under the crate's root.
   */
  const texts = new Map<string, string>();
  for (const path of await sourceTreeFiles({ root: join(
    crateRoot,
    'src',
  ), },)) {
    if (!path.endsWith('.rs',)) continue;
    texts.set(
      `src/${relative(
        join(
          crateRoot,
          'src',
        ),
        path,
      )}`,
      await readFile(
        path,
        'utf8',
      ),
    );
  }
  SOURCE_TEXTS.set(
    crateRoot,
    texts,
  );
  return texts;
}
