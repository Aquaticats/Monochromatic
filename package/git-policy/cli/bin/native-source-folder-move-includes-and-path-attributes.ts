/**
 The rewrites a file's own constructs need: a relative `include!` path, a `#[path]` attribute, a braced `use` group, a
 `super::` path, and the lines a rewrite changed.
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
import {
  escapeForRegExp,
  folderPathOfPlacement,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import {
  SourceFolderMoveRefusal,
  type PathRewrite,
} from './native-source-folder-move-types.ts';

/**
 The relative `include_str!`, `include_bytes!` and `include!` paths one file needs rewritten.

 Each of those macros reads its path from the folder the file stands in, and a move changes that folder: a file that
 includes a sibling by name, or another folder's file by a relative path, names the wrong file once either end moves. The
 path is read again from the folder the file lands in, and written relative to it.

 @param options - the file's path under the crate's root before the move, the path it is written at, its text, and the old
 path of each file this move places

 @returns each literal with the literal it becomes, keyed by the literal the file writes now

 @example
 ```ts
 const rewrites = includeRewritesOf({ source: 'src/subvolume/subvolume_sha_tests.rs', newSource: 'src/sha/subvolume_sha_tests.rs', text, movedPaths });
 ```
 */
export function includeRewritesOf({
  source,
  newSource,
  text,
  movedPaths,
}: {
  readonly source: string;
  readonly newSource: string;
  readonly text: string;
  readonly movedPaths: ReadonlyMap<string, string>;
},): ReadonlyMap<string, string> {
  /**
   Every include the file writes, and the path each names.
   */
  const rewrites = new Map<string, string>();
  for (const found of text.matchAll(/(?<name>include_str!|include_bytes!|include!)\s*\(\s*"(?<path>[^"]+)"\s*\)/gu,)) {
    /**
     The literal the file writes, which a path absolute on the filesystem is no subject of a move.
     */
    const named: string = found.groups
      ?.path
      ?? '';
    if ((named === '') || named.startsWith('/',)) continue;
    /**
     The file the literal names as the tree holds it now, which this move carries when it places that file.
     */
    const target: string = join(
      dirname(source,),
      named,
    );
    const after: string = movedPaths.get(target,) ?? target;
    /**
     The literal that names the same file from the folder this file lands in.
     */
    const rewritten: string = relative(
      dirname(newSource,),
      after,
    )
      .replaceAll(
      '\\',
      '/',
      );
    if (rewritten !== named) rewrites.set(
      named,
      rewritten,
    );
  }
  return rewrites;
}

/**
 The `#[path]` values one moved file needs rewritten, because the file each names ends in another folder after the move.

 An attribute names a sibling by its bare file name, which resolves inside the folder the attribute's file stands in. A
 move that sends the two files to different target folders leaves that name pointing at nothing, so it becomes the
 sibling's path relative to the folder the attribute's file lands in, which is the one spelling Rust resolves for an
 attribute of a file outside the module tree's own folders.

 @param options - the file's path under the crate's root before the move, and the placements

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
  readonly crateRoot?: string | undefined;
  readonly sourceRoot?: string;
},): Promise<readonly PathRewrite[]> {
  /**
   The file's own placement, which only a moved file has.
   */
  const own: FilePlacement | undefined = placements.find(function isThis(placement): boolean {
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

/**
 The rewrites one braced `use` item needs, whose leaves all name modules of the folder that leave it.

 A braced item names the folder once and its leaves below it, `use crate::<folder>::{ first::First, second::Second };`, and a path that
 reads the folder's own prefix is no `folder::module` pair the move's other rewrites reach. Every leaf of such an item
 lands in one folder in a folder's move, so the prefix follows the folder; a move of some files carries the item only when
 every leaf it names leaves for one target folder, and it refuses the item otherwise rather than write a path that names a
 folder no leaf stands in.

 @param options - the file's text, its path, the old folder's name, every file of the folder placed and whether the folder
 goes

 @returns each braced item's own prefix with the folder that now carries its leaves

 @throws SourceFolderMoveRefusal when a braced item's leaves land in more than one folder, or one leaf is no placed module

 @example
 ```ts
 bracedUseRewritesOf({ text, source: 'src/native/reader/reader.rs', oldFolder: 'lock', placements, theFolderGoes: false });
 ```
 */
export function bracedUseRewritesOf({
  text,
  source,
  oldFolder,
  placements,
  theFolderGoes,
}: {
  readonly text: string;
  readonly source: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly theFolderGoes: boolean;
},): readonly PathRewrite[] {
  if (theFolderGoes) return [];
  /**
   Every braced item whose path spells the old folder before its brace, with the leaves it names.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- the folder's own name is read from the row, so the pattern is built at run time; it matches one line of one file, `[^}]*` cannot cross a brace and the text is bounded by the file's size
  const braced: RegExp = new RegExp( // oxlint-disable-line no-restricted-syntax/no-regex -- the disable above names this constructor, which a multi-line call puts on the next line
    `(?<prefix>crate(?:::[A-Za-z_][A-Za-z0-9_]*)*::${escapeForRegExp({ text: oldFolder, },)}::\\{)(?<leaves>[^}]*)\\}`,
    'gu',
  );
  /**
   The rewrites, each keyed by the prefix the item writes.
   */
  const rewrites: PathRewrite[] = [];
  for (const found of text.matchAll(braced,)) {
    const prefix: string = found.groups
      ?.prefix
      ?? '';
    const leaves: readonly string[] = (found.groups
      ?.leaves
      ?? '')
      .split(',',)
      .map(function trimmed(leaf): string {
        return leaf.trim();
      },)
      .filter(function named(leaf): boolean {
        return leaf !== '';
      },);
    if (prefix === '') continue;
    /**
     The folders the item's leaves land in, each once.
     */
    const targets = new Set<string>();
    for (const leaf of leaves) {
      const module: string = leaf.split('::',)[0]
        ?.trim()
        ?? '';
      const placement: FilePlacement | undefined = placements.find(function isThis(one): boolean {
        return (one.module === module) && (!one.source
          .endsWith('/mod.rs',));
      },);
      /**
       A leaf that is no module of the folder names a name the folder's own index re-exports, which stays where it stands
       when the folder keeps standing: the item's own folder is the folder the leaf belongs to.
       */
      targets.add(placement === undefined ? oldFolder : placement.targetFolder,);
    }
    /**
     An item whose every leaf stays in the folder it already names needs no rewrite: reading a whole tree meets such items
     everywhere, and a move that carries nothing there owes them nothing.
     */
    if ((targets.size === 1) && targets.has(oldFolder,)) continue;
    if (targets.size !== 1) {
      throw new SourceFolderMoveRefusal(
        `'${source}' names the braced item '${prefix}${leaves.join(', ',)}}', whose leaves land in ${String(targets.size,)} folders (${[...targets,].join(', ')}): a braced item names one folder, so it is split by hand before this move`,
      );
    }
    const only: string = [...targets,][0] ?? '';
    const placement: FilePlacement | undefined = placements.find(function landsThere(one): boolean {
      return (one.targetFolder === only) && (!one.source
        .endsWith('/mod.rs',));
    },);
    if (placement === undefined) continue;
    const to: string = `crate::${folderPathOfPlacement({ placement, },)}::{`;
    if (to === prefix) continue;
    rewrites.push({
      from: prefix,
      to,
    },);
  }
  return rewrites.toSorted(function longestFirst(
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
 The `super::` paths one moved file needs rewritten, because the sibling each names ends in another target folder.

 A module of a folder names a sibling with `super::<module>`, which resolves inside the folder. A move that sends the two
 files to different target folders leaves that path naming nothing, so it becomes the sibling's own `crate::` path
 (`doc/planning/cli-git-source-layout-target-tree.md`, step 2: imports are rewritten wherever they appear).

 @param options - the file's path under the crate's root before the move, and the placement

 @returns each `super::` path with the `crate::` path it stands for, longest first

 @example
 ```ts
 const rewrites = superRewritesOf({ source: 'src/native/split_folder/alpha.rs', answer });
 ```
 */
export function superRewritesOf({
  source,
  placements,
}: {
  readonly source: string;
  readonly placements: readonly FilePlacement[];
},): readonly PathRewrite[] {
  /**
   The file's own placement, which only a moved file has.
   */
  const own: FilePlacement | undefined = placements.find(function isThis(placement): boolean {
    return (`src/${placement.source}` === source) || source.endsWith(`/${placement.source}`,);
  },);
  if ((own === undefined)
    || own.source
      .endsWith('/mod.rs',)) return [];
  /**
   The siblings that land in another target folder, whose path from this file becomes the sibling's own crate path.
   */
  const elsewhere: readonly PathRewrite[] = placements
    .filter(function anotherFolder(sibling): boolean {
      return (sibling.module !== own.module)
        && (!sibling.source
          .endsWith('/mod.rs',))
        && ((sibling.targetFolder !== own.targetFolder) || (sibling.shelf !== own.shelf));
    },)
    .map(function rewrite(sibling): PathRewrite {
      return {
        from: `super::${sibling.module}`,
        to: `crate::${folderPathOfPlacement({ placement: sibling, },)}::${sibling.targetModule}`,
      };
    },);
  /**
   The siblings that land beside this file under another module name, which `super::` still reaches: the name the
   declaration takes is the name a path uses, and a path left as it was names a module the file no longer declares.
   */
  const renamedBeside: readonly PathRewrite[] = placements
    .filter(function renamedHere(sibling): boolean {
      return (sibling.module !== own.module)
        && (sibling.module !== sibling.targetModule)
        && (!sibling.source
          .endsWith('/mod.rs',))
        && (sibling.targetFolder === own.targetFolder)
        && (sibling.shelf === own.shelf);
    },)
    .map(function rewrite(sibling): PathRewrite {
      return {
        from: `super::${sibling.module}`,
        to: `super::${sibling.targetModule}`,
      };
    },);
  return [
    ...elsewhere,
    ...renamedBeside,
  ]
    .toSorted(function longestFirst(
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
 The lines whose text changed between two readings of one file.

 @param options - the text before and the text after

 @returns the one-based numbers of the changed lines, in order

 @example
 ```ts
 changedLines({ before: 'a\nb\n', after: 'a\nc\n' }); // [2]
 ```
 */
export function changedLines({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): readonly number[] {
  const was: readonly string[] = before.split('\n',);
  const now: readonly string[] = after.split('\n',);
  /**
   The changed lines, which a line's own number names.
   */
  const lines: number[] = [];
  for (let position = 0; position < Math.max(
    was.length,
    now.length
  ); position += 1)
    if (was[position] !== now[position]) lines.push(position + 1,);
  return lines;
}
