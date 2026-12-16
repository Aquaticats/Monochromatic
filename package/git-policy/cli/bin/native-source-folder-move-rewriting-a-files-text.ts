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

 @param text - the file's own text

 @param folder - the old folder's name

 @param sourceFolder - the source root's own folder the crate's sources stand under

 @param placements - the files the move places

 @param paths - the path rewrites the move writes

 @param reexports - the rewrites a re-exported name takes

 @param superRewrites - the rewrites a `super::` path takes

 @param pathAttributes - the rewrites a `#[path]` value takes

 @param includes - the include paths the file writes, with the path each becomes

 @param bracedUses - the rewrites a braced `use` item's prefix takes

 @param declaredPairs - the folder-and-module pairs of the names a `#[path]` line declares

 @param bareFolder - whether the folder's own bare name is rewritten

 @param theFolderGoes - whether the move carries the folder away

 @param namesEveryTargetFolder - whether the file is a page that names every target folder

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
  readonly sourceFolder?: string;
  readonly placements: readonly FilePlacement[];
  readonly paths: readonly PathRewrite[];
  readonly reexports?: readonly PathRewrite[];
  readonly superRewrites?: readonly PathRewrite[];
  readonly pathAttributes?: readonly PathRewrite[];
  readonly includes?: ReadonlyMap<string, string>;
  readonly bracedUses?: readonly PathRewrite[];
  /**
   The folder-and-module pairs of the names a `#[path]` line declares, which no placement is keyed by.
   */
  readonly declaredPairs?: readonly PathRewrite[];
  readonly bareFolder: boolean;
  readonly theFolderGoes?: boolean;
  readonly namesEveryTargetFolder?: boolean;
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
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the macro's name and the path are read from the move, so the pattern is built at run time, and a quoted literal follows the macro's bracket; input: one file's text; backtracking: one literal, one whitespace run and one quote-bounded path, so no repetition can nest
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

   @param text - the file's text at this step of the rewrite

   @param path - the one rewrite this step writes

   @returns the text with the path rewritten where it stands whole
   */
  function onePath({
    text: rewrittenText,
    path
  }: {
    readonly text: string;
    readonly path: PathRewrite;
  },): string {
    if ((path.aListOfEveryTargetFolder === true) && (!namesEveryTargetFolder)) return rewrittenText;
    if (path.aWholePath !== true) return replaceWholePath({
      text: rewrittenText,
      from: path.from,
      to: path.to,
    },);
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the path is read from the move's own pairs, so the pattern is built at run time, and only two lookarounds spell where it stands whole; input: one file's text; backtracking: one escaped literal between two fixed-width lookarounds, so no repetition can nest
    return rewrittenText.replaceAll(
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

   @param stepped - the file's text at this step of the rewrite

   @returns the text with every folder-and-module pair rewritten
   */
  function pairsOf(stepped: string,): string {
    /**
     The text with every folder-and-module pair rewritten.
     */
    let pairs = stepped;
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
      /**
       The folder-and-module pair the file's crate path writes.
       */
      const named: string = [
        ...nested === '' ? [] : nested.split('/',),
        placement.module,
      ].join('::',);
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder and the module are read from the move, so the pattern is built at run time, and only two lookarounds spell where the pair stands whole; input: one file's text; backtracking: one escaped literal between two fixed-width lookarounds, so no repetition can nest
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
  /**
   The file's first placement, whose target folder names the folder after the move.
   */
  /**
   The file's first placement, whose target folder names the folder after the move.
   */
  const [first,] = placements;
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
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder's own name is read from the move, so the pattern is built at run time, and only a lookbehind keeps a longer module path's own segments; input: one file's text; backtracking: one escaped literal and one fixed-width lookbehind, so no repetition can nest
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

 @param crateRoot - the crate's root

 @returns each source file's text, keyed by its path under the crate's root

 @example
 ```ts
 const sources = await sourceTextsOf({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
const SOURCE_TEXTS = new Map<string, ReadonlyMap<string, string>>();

/**
 Every source file's text one crate's root holds, read once for the run.

 @param crateRoot - the crate's root

 @returns each source file's text, keyed by its path under the crate's root

 @example
 ```ts
 const sources = await sourceTextsOf({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export async function sourceTextsOf({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<ReadonlyMap<string, string>> {
  /**
   The tree already read for this crate's root, which a sweep of every folder reads once.
   */
  const held = SOURCE_TEXTS.get(crateRoot,);
  if (held !== undefined) return held;
  /**
   Every source file's text, keyed by its path under the crate's root.
   */
  const texts = new Map<string, string>();
  /**
   Every source file's own path under the crate's root.
   */
  const paths: readonly string[] = (await sourceTreeFiles({ root: join(
    crateRoot,
    'src',
  ), },)).filter(function isASource(path): boolean {
    return path.endsWith('.rs',);
  },);
  /**
   Every source file's text, in the order the walk found the files.
   */
  const read: readonly string[] = await Promise.all(paths.map(function textOf(path) {
    return readFile(
      path,
      'utf8',
    );
  },),);
  for (const [at, path,] of paths.entries()) {
    texts.set(
      `src/${relative(
        join(
          crateRoot,
          'src',
        ),
        path,
      )}`,
      read[at] ?? '',
    );
  }
  SOURCE_TEXTS.set(
    crateRoot,
    texts,
  );
  return texts;
}
