/**
 The published-name list, whose keys a move renames in place, and the planning data's own rows for single items.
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
} from './native-source-folder-placement.ts';
import {
  manifestText,
} from './native-source-folder-move-the-crate-root-and-its-reexports.ts';
import {
  withoutLevel,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  modulePathOf,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import type {
  MoveOptions,
} from './native-source-folder-move-types.ts';

/**
 The published-name list's new text, with each key whose folder the move renamed rewritten in place.

 @param options - the crate's root, the old folder's name and the placement

 @returns the file's path, its new text, its line count and the number of keys the move renamed

 @example
 ```ts
 const list = await planItemList({ crateRoot, oldFolder, answer });
 ```
 */
export async function planItemList({
  crateRoot,
  oldFolder,
  placements,
  sourceRoot,
  newPathOf,
  levelTake,
  oldModulePath,
}: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly sourceRoot: string;
  readonly newPathOf: ReadonlyMap<string, string>;
  readonly levelTake: boolean;
  readonly oldModulePath?: string | undefined;
},): Promise<{
  readonly path: string;
  readonly text: string;
  readonly lines: number;
  readonly renamed: number
}> {
  /**
   The list's path before the move, and after it: the level take renames the folder the list stands in with every other
   entry of the source root.
   */
  const before: string = join(
    crateRoot,
    'src',
    sourceRoot,
    'source_guard',
    'items_nameable_from_outside_release.txt',
  );
  const path: string = join(
    crateRoot,
    newPathOf.get(relative(
      crateRoot,
      before,
    ),) ?? (levelTake
      ? withoutLevel({
        path: relative(
          crateRoot,
          before,
        ),
        sourceRoot,
      },)
      : relative(
        crateRoot,
        before,
      )),
  );
  const text: string = await readFile(
    before,
    'utf8',
  );
  /**
   The lines, each rewritten where its key names a moved module.
   */
  const lines: readonly string[] = text.split('\n',);
  let renamed = 0;
  const next: readonly string[] = lines.map(function rewritten(line): string {
    /**
     A move of some files rewrites a name the folder's whole crate path publishes, which is what this crate's list writes:
     the folder stands under a shelf, so its own name is no first segment of the path.
     */
    if (oldModulePath !== undefined) {
      let after: string = line;
      for (const placement of placements) {
        if (placement.source === placement.target) continue;
        after = after.replaceAll(
          `${oldModulePath}::${placement.module}`,
          (modulePathOf({ placement, },)),
        );
      }
      if (after !== line) renamed += 1;
      return after;
    }
    /**
     The line's first word, which is the module path that publishes the name.
     */
    const first: string = line.split(' ',)[0] ?? '';
    /**
     The module path's segments, the first of which is the folder the move renames.
     */
    const segments: readonly string[] = first.split('::',);
    if (segments[0] !== oldFolder) return line;
    for (let at = 1; at < segments.length; at += 1) {
      /**
       The file module this segment names, and nothing when the segment names a folder.
       */
      const placement: FilePlacement | undefined = placements.find(function isModule(entry): boolean {
        return entry.module === segments[at];
      },);
      if (placement === undefined) continue;
      renamed += 1;
      /**
       The name's module path after the move: the target folder's own segments, the file's new module name, and the
       segments below the file's module the name carries, such as a type a constant belongs to.
       */
      const path: string = [
        placement.modulePath,
        placement.targetModule,
        ...segments.slice(at + 1,),
      ].filter(function isSegment(segment): boolean {
        return segment !== '';
      },)
        .join('::',);
      return `${path}${line.slice(first.length,)}`;
    }
    return line;
  },);
  /**
   The list's own text, whose comment lines name source paths the level take rewrites with every other line.
   */
  const written: string = levelTake
    ? manifestText({
      text: next.join('\n',),
      sourceRoot,
    },)
    : next.join('\n',);
  return {
    path: relative(
      crateRoot,
      path,
    ),
    text: written,
    lines: next.length - 1,
    renamed,
  };
}

/**
 The planning data's own text with each item row renamed for a module this move renames, and nothing when no key changes.

 The data keys one row of a single item `<module>::<item>`, and a move that carries a module's file to another name leaves
 that key naming a module the tree no longer holds: the next folder's reading refuses such a row by name. A row is a
 decision about where one item goes, so it is renamed rather than deleted.

 @param options - the move's options, which name the data file, and the files the move places

 @returns the data's text with every row of a renamed module renamed, and nothing when it holds none

 @example
 ```ts
 const rows = await rewrittenItemRows({ options, placements });
 ```
 */
export async function rewrittenItemRows({
  options,
  placements,
}: {
  readonly options: MoveOptions;
  readonly placements: readonly FilePlacement[];
},): Promise<string | undefined> {
  /**
   The data file's text before the move.
   */
  const before: string = await readFile(
    options.dataPath,
    'utf8',
  );
  let next: string = before;
  for (const placement of placements) {
    if (placement.module === placement.targetModule) continue;
    /**
     Each key of the module's own items, whose `"` in front of it is what keeps a target folder's own name untouched.
     */
    next = next.replaceAll(
      `"${placement.module}::`,
      `"${placement.targetModule}::`,
    );
  }
  return next === before ? undefined : next;
}
