/**
 The path pairs a move rewrites, worked out from the placements, the old folder and the source root, and the folders the move
 carries away.
 */

import {
  dirname,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import type {
  PathRewrite,
  CarriedFolder,
} from './native-source-folder-move-types.ts';

/**
 The source paths a moved file's old path stands under, longest old path first.

 A line may name a file with the package's `src/` in front of it, with the source root's `native/` in front of it, or
 with neither, as a ledger under `source_guard/` writes it, so each placement's old path is written with both prefixes.
 Each source folder's own path is rewritten to the target folders its files land in, one path when they share one and one
 path each when they do not, and only where the path ends, so no longer path beneath a folder the move does not carry is
 rewritten. The source root's own level is rewritten whole when this move takes it.

 @param placements - every placed file, with the rule that placed it

 @param oldFolder - the old folder's own name

 @param sourceFolder - the source folder's path under `src/`

 @param sourceRoot - the crate's source root under `src/`

 @param levelTake - whether this move also takes the source root's own level

 @param theFolderGoes - whether the folder leaves the crate root for a shelf

 @returns each old path with the new one, longest path first

 @example
 ```ts
 const paths = rewritePaths({ placements, oldFolder: 'lock', sourceFolder: 'lock', sourceRoot: 'native', levelTake: false });
 ```
 */
export function rewritePaths({
  placements,
  oldFolder,
  sourceFolder,
  sourceRoot,
  levelTake,
  theFolderGoes,
}: {
  readonly placements: readonly FilePlacement[];
  readonly oldFolder: string;
  readonly sourceFolder: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
  readonly theFolderGoes: boolean;
},): readonly PathRewrite[] {
  /**
   Each moved file's old path as a line writes it, with the two prefixes the crate and its ledgers use.
   */
  const paths: PathRewrite[] = [];
  for (const placement of placements) {
    /**
     The moved file's own name before the move.
     */
    const oldFile: string = lastSegment({ path: placement.source, },);
    /**
     The moved file's own name after the move.
     */
    const newFile: string = lastSegment({ path: placement.target, },);
    /**
     The folder the file stood in before the move.
     */
    const oldDirectory: string = dirname(placement.source,);
    /**
     The folder the file stands in after the move.
     */
    const newDirectory: string = dirname(placement.target,);
    for (const prefix of [
      'src/',
      '',
    ]) {
      paths.push({
        from: `${prefix}${oldDirectory}/${oldFile}`,
        to: `${prefix}${newDirectory}/${newFile}`,
      },);
    }
    if (oldFile !== newFile) {
      paths.push({
        from: `#[path = "${oldFile}"]`,
        to: `#[path = "${newFile}"]`,
      },);
    }
  }
  /**
   The target folders each source folder's own files land in, keyed by the folder's path under `src/`.

   A folder is where its files stand, so a line that names the folder names the folders its files stand in: one path when
   they share one target folder, and one path for each of them when they do not, because no single path then says where
   every file of it went. A group folder's move carries every file under it, so each folder beneath it is read here too.
   */
  const homes = new Map<string, string[]>();
  for (const placement of placements) {
    /**
     The folder the file stands in before the move and the one it lands in.
     */
    /**
     The folder the moved files stood in.
     */
    const from: string = dirname(placement.source,);
    /**
     The folder the moved files stand in after the move.
     */
    const to: string = dirname(placement.target,);
    /**
     The target folders this folder's files land in, which a second file of the folder adds nothing to.
     */
    const targets = homes.get(from,);
    if (targets === undefined) homes.set(
      from,
      [to,],
    );
    else if (!targets.includes(to,)) targets.push(to,);
  }
  if (theFolderGoes) {
    for (const [folder, targets,] of homes) {
      if (targets.includes('.',)) continue;
      /**
       The folders this folder's files stand in, each as a line writes it.
       */
      const written: readonly string[] = targets.toSorted()
        .map(function underSource(target): string {
          return `src/${target}/`;
        },);
      paths.push({
        from: `src/${folder}/`,
        to: written.join(', ',),
        aWholePath: true,
        aListOfEveryTargetFolder: true,
      },);
    }
    /**
     The moved folder's own files' one target folder, which a note that names the folder rather than the path a file of
     it stands at is rewritten to.
     */
    const own = homes.get(sourceFolder,);
    /**
     The one path every file of the folder lands at, and nothing when they land at several.
     */
    const only = (own?.length === 1) && (!own.includes('.',)) ? own[0] : undefined;
    if (only !== undefined) {
      /**
       The folder as a note names it without the crate's `src/` and without the source root's own level.
       */
      const bare: string = (sourceRoot !== '') && only.startsWith(`${sourceRoot}/`,)
        ? only.slice(sourceRoot.length + 1,)
        : only;
      paths.push({
        from: `${oldFolder}/`,
        to: `${bare}/`,
        aWholePath: true,
      },);
    }
  }
  if (levelTake) {
    /**
     The source root's path as a line writes it, with the crate's `src/` in front and without it.
     */
    paths.push({
      from: `src/${sourceRoot}`,
      to: 'src',
    },);
  }
  return paths.toSorted(function longestFirst(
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
 A text with every character a regular expression reads as syntax escaped.

 @param text - the text to escape

 @returns the text with `\`, `.`, `*`, `+`, `?`, `(`, `)`, `[`, `]`, `{`, `}`, `|`, `^` and `$` escaped

 @example
 ```ts
 escapeForRegExp({ text: 'a.b' }); // 'a\\.b'
 ```
 */
export function escapeForRegExp({ text, }: {
  readonly text: string;
},): string {
  /**
   The characters a pattern reads as syntax, each of which the scan escapes.
   */
  const syntax: ReadonlySet<string> = new Set([
    '$',
    '(',
    ')',
    '*',
    '+',
    '.',
    '?',
    '[',
    '\\',
    ']',
    '^',
    '{',
    '|',
    '}',
  ],);
  /**
   The text's own characters, each written with its syntax escaped.
   */
  const escaped: string[] = [];
  for (const character of text) escaped.push(syntax.has(character,) ? `\\${character}` : character,);
  return escaped.join('',);
}

/**
 The module path one placed file is named by after the move.

 A file of a group's folder takes the shelf's segment, and a file of an entry or of the crate's root takes none.

 @param placement - the file's placement, with the target it takes

 @returns the segments that name it after the move, joined by `::`

 @example
 ```ts
 modulePathOf({ placement }); // 'a_group::the_lock::index_lock'
 ```
 */
export function modulePathOf({ placement, }: {
  readonly placement: FilePlacement;
},): string {
  return `${placement.modulePath}::${placement.targetModule}`;
}

/**
 The segments that name the folder one placed file stands in after the move.

 @param placement - the file's placement, with the target it takes

 @returns the folder's segments, joined by `::`

 @example
 ```ts
 folderPathOfPlacement({ placement }); // 'a_group::the_lock'
 ```
 */
export function folderPathOfPlacement({ placement, }: {
  readonly placement: FilePlacement;
},): string {
  return placement.modulePath;
}

/**
 Every folder one move carries away, read from the whole-path rewrites it makes.

 A folder's own path stands in the rewrite list twice, once from the crate's root and once as a note names it, and a folder
 whose files land in several target folders is written as a list of them: both are folded into the one folder here. The
 old paths that stand under the folder are kept beside it, because a file that writes one of them names the folder. Its
 path under `src/` is the rewrite from the crate's root that names it, which is the whole path a note's rewrite writes
 only as the folder's own name.

 @param paths - the paths the step reads or writes

 @returns each carried folder once, in the order the rewrites name them

 @example
 ```ts
 const carried = carriedFoldersOf({ paths });
 ```
 */
export function carriedFoldersOf({ paths, }: {
  readonly paths: readonly PathRewrite[];
},): readonly CarriedFolder[] {
  /**
   Each carried folder's own name, in the order the rewrites name it.
   */
  const names: string[] = [];
  /**
   Each folder's own path under the crate's `src/`, keyed by the folder's own name: only the rewrite from the crate's root
   spells it, and the rewrite a note's sentence needs writes the folder's own name alone. The name answers the one folder a
   bare rewrite could name alone, which stands at the top of `src/` and is spelled by the name it has.
   */
  const underSrc = new Map<string, string>();
  /**
   The paths each folder's files stand under after the move, keyed by the folder's own name.
   */
  const after = new Map<string, Set<string>>();
  for (const path of paths) {
    if (path.aWholePath !== true) continue;
    /**
     The folder path without the slash a whole path ends in, whose last segment is the folder's own name.
     */
    const folder: string = path.from
      .endsWith('/',) ? path.from
        .slice(
        0,
        -1,
        ) : path.from;
    /**
     The folder's own name, as its last path segment spells it.
     */
    const name: string = lastSegment({ path: folder, },);
    if (name === '') continue;
    if (!names.includes(name,)) names.push(name,);
    if (path.from
      .startsWith('src/',)) underSrc.set(
        name,
        folder.slice('src/'.length,),
      );
    /**
     The target folders this folder's files land in, which a second line of the list adds to.
     */
    const targets: Set<string> = after.get(name,) ?? new Set();
    for (const target of path.to
      .split(', ',)) {
      /**
       The path beneath the target folder, without the slash a folder's own path ends with.
       */
      const under: string = target.endsWith('/',) ? target.slice(
        0,
        -1,
      ) : target;
      targets.add(under.startsWith('src/',) ? `${under}/` : `src/${under}/`,);
    }
    after.set(
      name,
      targets,
    );
  }
  /**
   Every old path the move rewrites, without the slash a folder's own path ends in.
   */
  const oldPaths: readonly string[] = paths.map(function oldPath(path): string {
    return path.from
      .endsWith('/',) ? path.from
        .slice(
        0,
        -1,
        ) : path.from;
  },);
  return names.map(function carriedFolder(name): CarriedFolder {
    return {
      from: name,
      pathUnderSrc: underSrc.get(name,) ?? name,
      to: [...after.get(name,) ?? [],],
      under: oldPaths.filter(function underTheFolder(path): boolean {
        return (path === name) || path.startsWith(`${name}/`,)
          || path.includes(`/${name}/`,);
      },),
    };
  },);
}
