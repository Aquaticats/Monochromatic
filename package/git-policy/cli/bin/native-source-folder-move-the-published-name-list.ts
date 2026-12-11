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

/**
 The answer of a planning data file whose rows no move of this run renames.
 */
export const NO_ROW_NAMED_A_RENAMED_MODULE: unique symbol = Symbol(
  'item row named no renamed module',
);

/**
 The published-name list's new text, with each key whose folder the move renamed rewritten in place.

 @param crateRoot - the crate's root

 @param oldFolder - the old folder's name

 @param placements - the files the move places

 @param sourceRoot - the source root the crate's sources stand below

 @param newPathOf - the old path of each moved file, so its rewritten text is written at its new path

 @param levelTake - whether the move takes the source root's level

 @param oldModulePath - the crate path a move of some files publishes its items under, and nothing when the whole folder
 moves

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
  readonly oldModulePath?: string;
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
  /**
   The list's path after the move, which the level take renames with every other entry of the source root.
   */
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
  /**
   The list's own text before the move.
   */
  const text: string = await readFile(
    before,
    'utf8',
  );
  /**
   The lines, each rewritten where its key names a moved module.
   */
  const lines: readonly string[] = text.split('\n',);
  /**
   Each line, with whether the move renamed the key it publishes.
   */
  const rewritten: readonly {
    readonly line: string;
    readonly renamed: boolean
  }[] = lines.map(function rewritten(line) {
    /**
     A move of some files rewrites a name the folder's whole crate path publishes, which is what this crate's list writes:
     the folder stands under a shelf, so its own name is no first segment of the path.
     */
    if (oldModulePath !== undefined) {
      /**
       The line as this move's placements rewrite it.
       */
      let after: string = line;
      for (const placement of placements) {
        if (placement.source === placement.target) continue;
        after = after.replaceAll(
          `${oldModulePath}::${placement.module}`,
          (modulePathOf({ placement, },)),
        );
      }
      return {
        line: after,
        renamed: after !== line,
      };
    }
    /**
     The line's first word, which is the module path that publishes the name.
     */
    const first: string = line.split(' ',)[0] ?? '';
    /**
     The module path's segments, the first of which is the folder the move renames.
     */
    const segments: readonly string[] = first.split('::',);
    if (segments[0] !== oldFolder) {
      return {
        line,
        renamed: false,
      };
    }
    for (let at = 1; at < segments.length; at += 1) {
      /**
       The file module this segment names, and nothing when the segment names a folder.
       */
      const placement = placements.find(function isModule(entry): boolean {
        return entry.module === segments[at];
      },);
      if (placement === undefined) continue;
      /**
       The name's module path after the move: the target folder's own segments, the file's new module name, and the
       segments below the file's module the name carries, such as a type a constant belongs to.
       */
      const moved: string = [
        placement.modulePath,
        placement.targetModule,
        ...segments.slice(at + 1,),
      ].filter(function isSegment(segment): boolean {
        return segment !== '';
      },)
        .join('::',);
      return {
        line: `${moved}${line.slice(first.length,)}`,
        renamed: true,
      };
    }
    return {
      line,
      renamed: false,
    };
  },);
  /**
   The lines as the move writes them.
   */
  const next: readonly string[] = rewritten.map(function lineOf(one): string {
    return one.line;
  });
  /**
   The count of keys the move renamed, which the run reports.
   */
  const renamed: number = rewritten.filter(function changed(one): boolean {
    return one.renamed;
  },)
    .length;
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

 @param dataPath - the planning data file's own path

 @param placements - the files the move places

 @returns the data's text with every row of a renamed module renamed, or {@link NO_ROW_NAMED_A_RENAMED_MODULE} when it holds
 none

 @example
 ```ts
 const rows = await rewrittenItemRows({ dataPath: options.dataPath, placements });
 ```
 */
export async function rewrittenItemRows({
  dataPath,
  placements,
}: {
  readonly dataPath: string;
  readonly placements: readonly FilePlacement[];
},): Promise<string | typeof NO_ROW_NAMED_A_RENAMED_MODULE> {
  /**
   The data file's text before the move.
   */
  const before: string = await readFile(
    dataPath,
    'utf8',
  );
  /**
   Each key of a module this move renames, written with the module's own name after the move: the `"` in front of it is
   what keeps a target folder's own name untouched.
   */
  const next: string = placements.filter(function renamed(placement): boolean {
    return placement.module !== placement.targetModule;
  },)
    .reduce(
    function withRow(
      text: string,
      placement: FilePlacement
    ): string {
      return text.replaceAll(
        `"${placement.module}::`,
        `"${placement.targetModule}::`,
      );
    },
    before,
    );
  return next === before ? NO_ROW_NAMED_A_RENAMED_MODULE : next;
}
