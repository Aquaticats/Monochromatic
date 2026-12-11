/**
 The path attributes one file writes, and the folder each attribute names after the move.

 A `#[path]` value that spells a path from the moved folder names the sibling it declares, which lands in another folder, so
 the value is rewritten with the sibling's own path from the attribute's folder.
 */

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
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import type {
  PathRewrite,
} from './native-source-folder-move-types.ts';


/**
 The `#[path]` values one moved file needs rewritten, because the file each names ends in another folder after the move.

 An attribute names a sibling by its bare file name, which resolves inside the folder the attribute's file stands in. A
 move that sends the two files to different target folders leaves that name pointing at nothing, so it becomes the
 sibling's path relative to the folder the attribute's file lands in, which is the one spelling Rust resolves for an
 attribute of a file outside the module tree's own folders.

 @param source - the file's path under the crate's root before the move

 @param placements - every file the move places

 @param text - the file's own text, which only a text the move holds is read for the values it spells

 @param crateRoot - the crate's root, which only a caller that reads the tree names

 @param sourceRoot - the source root the crate's files stand below

 @returns each `#[path]` value with the value it becomes, longest first

 @example
 ```ts
 const rewrites = pathAttributeRewritesOf({ source: 'src/repair/package_repair_cargo.rs', placements });
 ```
 */
export async function pathAttributeRewritesOf({
  source,
  placements,
  text = '',
  crateRoot,
  sourceRoot = ''
}: {
  readonly source: string;
  readonly placements: readonly FilePlacement[];
  readonly text?: string;
  readonly crateRoot?: string;
  readonly sourceRoot?: string;
},): Promise<readonly PathRewrite[]> {
  /**
   The file's own placement, which only a moved file has.
   */
  const own = placements.find(function isThis(placement): boolean {
    return (`src/${placement.source}` === source) || source.endsWith(`/${placement.source}`,);
  },);
  if ((own === undefined)
    || own.source
      .endsWith('/mod.rs',)) return [];
  /**
   The folder the attribute's file lands in.
   */
  const ownFolder: string = dirname(own.target,);
  /**
   The folder the attribute's file stands in before the move, which a value that spells a path names the sibling from.
   */
  const stoodIn: string = dirname(own.source,);
  /**
   The rewrites a sibling's bare name and its path from the old folder take, which a value the file spells as a path is
   read beside.
   */
  const rewrites: readonly PathRewrite[] = placements
    .filter(function anotherFile(sibling): boolean {
      return !sibling.source
        .endsWith('/mod.rs',);
    },)
    .flatMap(function rewrite(sibling): readonly PathRewrite[] {
      /**
       The value the line becomes: the sibling's path from the folder the attribute's file lands in.
       */
      const value: string = relative(
        ownFolder,
        sibling.target,
      );
      /**
       The sibling's bare name, which an attribute beside the sibling writes.
       */
      const bare: string = lastSegment({ path: sibling.source, },);
      /**
       The sibling's path from the folder the attribute's file stands in before the move, which an attribute that spells
       a path writes, and which the bare form already stands for when the two are one.
       */
      const spelled: string = relative(
        stoodIn,
        sibling.source,
      );
      return [
        {
          from: `#[path = "${bare}"]`,
          to: `#[path = "${value}"]`,
        },
        ...spelled === bare ? [] : [{
          from: `#[path = "${spelled}"]`,
          to: `#[path = "${value}"]`,
        },],
      ];
    },)
    .filter(function namesAnotherFolder(rewrite): boolean {
      return rewrite.from !== rewrite.to;
    },)
    .toSorted(function longestFirst(
      left,
      right
    ): number {
      return right.from
        .length
        - left.from
          .length;
    },);
  /**
   Each value the attribute's file spells as a path, which names a file an earlier move placed: the file's own name is
   what the value ends with, and the crate holds one file of that name after the earlier moves have run, so the value
   becomes that file's path from the folder the attribute's file lands in.
   */
  const spelled: PathRewrite[] = [];
  if (crateRoot !== undefined) {
    /**
     Every file under the crate's source root, read once for the values this file spells.
     */
    const sourceFiles: readonly string[] = await sourceTreeFiles({ root: join(
      crateRoot,
      'src',
    ), },);
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the attribute's grammar is a bracketed directive holding one quoted value, and an index scan would restate the same three tokens; input: one file's text; backtracking: each step consumes a quote or runs to the next quote, so no repetition can nest
    for (const found of text.matchAll(/#\[path = "(?<path>[^"]*\/[^"]*)"\]/gu,)) {
      /**
       The value the line writes, which names a file by a path rather than by a name beside it.
       */
      const named: string = found.groups
        ?.path
        ?? '';
      if (named === '') continue;
      /**
       The file's own name, which the value ends with.
       */
      const file: string = lastSegment({ path: named, },);
      /**
       Every file of the crate's source tree that answers that name, which one file answers once the earlier moves have
       run and which two answer while a sidecar's subject still stands.
       */
      const candidates: readonly string[] = sourceFiles.filter(function namedThat(path): boolean {
        return lastSegment({ path, },) === file;
      },);
      /**
       The one file of the crate's source tree that answers the value's own name, which two answer while a sidecar's
       subject still stands.
       */
      const [only,] = candidates;
      if ((candidates.length !== 1) || (only === undefined)) continue;
      /**
       The file's path as the placement data and every placement carry it: under the source root, which is the folder the
       paths of a move are written from.
       */
      const target: string = relative(
        join(
          crateRoot,
          'src',
          sourceRoot,
        ),
        only,
      );
      /**
       The file's path as a placement writes it: a target carries the source root's own level, and a module path does not.
       */
      const placed: string = sourceRoot === '' ? target : `${sourceRoot}/${target}`;
      spelled.push({
        from: `#[path = "${named}"]`,
        to: `#[path = "${relative(
          ownFolder,
          placed,
        )}"]`,
      },);
    }
  }
  return [
    ...spelled,
    ...rewrites,
  ].toSorted(function longestFirst(
    left,
    right
  ): number {
    return right.from
      .length
      - left.from
        .length;
  },);
}
