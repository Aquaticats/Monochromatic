/**
 The file pair that proves a use stood before the move, which every line a fan-out adds owes, and the lines one line becomes.
 */

import {
  dirname,
} from 'node:path';
import type {
  FilePlacement,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import {
  productionTextOf,
} from './native-source-folder-move-the-files-a-move-rewrites.ts';
import {
  modulePathOfFolder,
  textNamesFolder,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  folderAfterTheMove,
  targetsOf,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  escapeForRegExp,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import type {
  AddedAllowLine,
} from './native-source-folder-move-types.ts';

/**
 One `uses` line whose endpoint named the moved folder, split into one line per target folder the use reaches.

 @param options - the line, the folder at its other end, the placement, both readings and which end moved

 @returns the lines the use becomes, with each added line's proof

 @example
 ```ts
 const next = splitUseLine({ other, answer, oldSourceText, movedEnd: 'right', sourceRoot });
 ```
 */
export function splitUseLine({
  other,
  placements,
  oldSourceText,
  movedEnd,
  folderPaths,
  crateRoot,
  splitIndexes,
  sourceRoot,
  levelTake,
}: {
  readonly other: string;
  readonly placements: readonly FilePlacement[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly movedEnd: 'left' | 'right';
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly sourceRoot: string;
  readonly levelTake: boolean;
},): {
  readonly lines: readonly string[];
  readonly added: readonly AddedAllowLine[]
} {
  /**
   The folder at the line's other end, as this crate's sources are keyed.
   */
  const folder: string = other.replace(
    /^src\//u,
    '',
  );
  /**
   The other end's path after the move, which a target folder's own path is compared with: a line whose two ends land in
   one folder tolerates nothing, so the split writes none for it.
   */
  const otherAfter: string = folderAfterTheMove({
    path: other,
    levelTake,
    sourceRoot,
  },);
  /**
   Each target folder the use reaches, with the proof for the line it needs.
   */
  const written: string[] = [];
  const added: AddedAllowLine[] = [];
  for (const target of targetsOf({ placements, },)) {
    /**
     The target folder's own path after the move, which one line of the split names.
     */
    const named: string = `src/${folderPaths.get(target,) ?? target}`;
    if (named === otherAfter) continue;
    const proof: {
      readonly usedBy: readonly string[];
      readonly stoodBefore: readonly string[]
    } = useProof({
      placements,
      oldSourceText,
      folder,
      target,
      movedEnd,
      crateRoot,
      splitIndexes,
      sourceRoot,
    },);
    if (proof.usedBy
      .length
      === 0) continue;
    const next: string = movedEnd === 'right' ? `uses ${other} -> ${named}` : `uses ${named} -> ${other}`;
    if (written.length === 0) {
      written.push(next,);
      continue;
    }
    written.push(next,);
    added.push({
      line: next,
      usedBy: proof.usedBy,
      stoodBefore: proof.stoodBefore,
    },);
  }
  /**
   No target folder's files make the use, so the finding the line records is gone and the line goes with it: a moved
   folder's code that names another folder only in a file the layout rules never read proves nothing.
   */
  if (written.length === 0) return {
    lines: [],
    added: [],
  };
  return {
    lines: written,
    added,
  };
}

/**
 The files that made one folder-to-folder use before the move, and the moved files it named.

 @param options - the placement, the old sources, the folder at the use's other end, the target and which end moved

 @returns the files that use, and the moved file each use named

 @example
 ```ts
 const proof = useProof({ answer, oldSourceText, folder, target, movedEnd: 'right' });
 ```
 */
export function useProof({
  placements,
  oldSourceText,
  folder,
  target,
  movedEnd,
  crateRoot,
  splitIndexes,
  sourceRoot,
  belowOnly = false,
}: {
  readonly placements: readonly FilePlacement[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly folder: string;
  readonly target: string;
  readonly movedEnd: 'left' | 'right';
  readonly crateRoot: string;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly sourceRoot: string;
  readonly belowOnly?: boolean | undefined;
},): {
  readonly usedBy: readonly string[];
  readonly stoodBefore: readonly string[]
} {
  /**
   The files that made the use, and the moved files each named.
   */
  const usedBy: string[] = [];
  const stoodBefore: string[] = [];
  /**
   The moved files of this target folder, which are the ones either end of the use can name.
   */
  const movedModules: readonly FilePlacement[] = placements.filter(function landsHere(placement): boolean {
    return placement.targetFolder === target;
  },);
  if (movedEnd === 'right') {
    /**
     The names the moved files carry before the move, each written after `crate::`, with the file that stood there.
     */
    const movedNames: readonly {
      readonly name: string;
      readonly stoodAt: string
    }[] = [
      ...movedModules.map(function modulePath(placement): {
        readonly name: string;
        readonly stoodAt: string
      } {
        /**
         The folder chain the file stands behind, which a `mod.rs` is its folder's own module for and every other file
         adds its own segment to.
         */
        const chain: string = modulePathOfFolder({
          path: dirname(placement.source,),
          sourceRoot,
        },)
          .split('/',)
          .join('::',);
        return {
          name: placement.module === 'mod' ? chain : `${chain}::${placement.module}`,
          stoodAt: `src/${placement.source}`,
        };
      },),
      ...splitIndexes.filter(function inThatFolder(split): boolean {
        return split.targetFolder === target;
      },)
        .flatMap(function reexported(split): readonly {
          readonly name: string;
          readonly stoodAt: string
        }[] {
          return split.reexportedNames
            .map(function each(name): {
              readonly name: string;
              readonly stoodAt: string
            } {
              return {
                name: `${modulePathOfFolder({
              path: dirname(split.source,),
              sourceRoot,
            },)
                  .split('/',)
                  .join('::',)}::${name}`,
                stoodAt: `src/${split.source}`,
              };
            },);
        },),
    ];
    for (const [path, text] of oldSourceText) {
      if (!path.startsWith(`src/${folder}/`,)) continue;
      if (belowOnly && (dirname(path,) === `src/${folder}`)) continue;
      /**
       The file's text as the layout rules read it, which holds no test file and no item `#[cfg(test)]` gates.
       */
      const read: string = productionTextOf({
        text,
        path,
      },);
      if (read === '') continue;
      for (const named of movedNames) {
        if (!new RegExp(
          `(?<![A-Za-z0-9_])crate::${escapeForRegExp({ text: named.name, },)}(?![A-Za-z0-9_])`,
          'u',
        ).test(read,)) continue;
        if (!usedBy.includes(path,)) usedBy.push(path,);
        if (!stoodBefore.includes(named.stoodAt,)) stoodBefore.push(named.stoodAt,);
      }
    }
    return {
      usedBy: usedBy.toSorted(),
      stoodBefore: stoodBefore.toSorted(),
    };
  }
  for (const placement of movedModules) {
    /**
     The moved file's path as the tree held it, and its text as the layout rules read it.
     */
    const standing: string = `src/${placement.source}`;
    const text: string = productionTextOf({
      text: oldSourceText.get(standing,) ?? '',
      path: standing,
    },);
    if (text === '') continue;
    if (!textNamesFolder({
      text,
      folder,
      sourceRoot,
      crateRoot,
    },)) continue;
    usedBy.push(standing,);
    stoodBefore.push(standing,);
  }
  return {
    usedBy: usedBy.toSorted(),
    stoodBefore: stoodBefore.toSorted(),
  };
}

/**
 The files a `names-group` line is written for, and the moved files that named the group.

 A folder names a group when one of its files names the group's own module: a path whose segment under `crate::` and the
 group's path resolves to a module file that stands directly in the group folder, or to the group's index itself. A path
 whose next segment names a folder inside the group names that folder, not the group.

 @param options - the placement, both readings of the sources, the target folder, the group's path and the crate's root

 @returns the files that named the group, and the moved files they stand in

 @example
 ```ts
 const proof = namesGroupProof({ placements, oldSourceText, target: 'the_lock', groupPath: 'invocation', crateRoot });
 ```
 */
export function namesGroupProof({
  placements,
  oldSourceText,
  target,
  groupPath,
  crateRoot,
  sourceRoot,
}: {
  readonly placements: readonly FilePlacement[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly target: string;
  readonly groupPath: string;
  readonly crateRoot: string;
  readonly sourceRoot: string;
},): {
  readonly usedBy: readonly string[];
  readonly stoodBefore: readonly string[]
} {
  /**
   The files that named the group, and the moved files they stand in.
   */
  const usedBy: string[] = [];
  const stoodBefore: string[] = [];
  for (const placement of placements) {
    if (placement.targetFolder !== target) continue;
    /**
     The file's path as the tree held it, and the text it held there.
     */
    const standing: string = `src/${placement.source}`;
    const text: string = productionTextOf({
      text: oldSourceText.get(standing,) ?? '',
      path: standing,
    },);
    if (!textNamesFolder({
      text,
      folder: groupPath,
      sourceRoot,
      crateRoot,
    },)) continue;
    usedBy.push(standing,);
    stoodBefore.push(standing,);
  }
  return {
    usedBy: usedBy.toSorted(),
    stoodBefore: stoodBefore.toSorted(),
  };
}
