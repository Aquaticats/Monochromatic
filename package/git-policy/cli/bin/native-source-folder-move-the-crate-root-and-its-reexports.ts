/**
 The crate root's own declarations after a move, the re-exports the files leaving carry, and the page that keeps the top docs of
 the indexes a move replaced.
 */

import {
  dirname,
  join,
} from 'node:path';
import {
  parseOldIndex,
} from './native-one-index-per-target-folder-reading-an-old-index.ts';
import {
  reexportedNamesOf,
} from './native-one-index-per-target-folder-reading-the-reexports.ts';
import type {
  FilePlacement,
  RetiredIndexTopDoc,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  textOrNothing,
} from './native-source-folder-move-applying-a-move.ts';
import type {
  TheFilesLeaving,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  escapeForRegExp,
  modulePathOf,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import {
  docLinesOf,
  levelSentence,
} from './native-source-folder-move-the-top-docs-of-a-shelf.ts';
import {
  NO_FILE_AT_THE_PATH,
  OLD_TOP_DOCS_PAGE,
  SourceFolderMoveRefusalError,
  type PathRewrite,
} from './native-source-folder-move-types.ts';

/**
 The crate root's own text with a level this move creates declared, when the level is one the root declares.

 A move of some files leaves the folder they stood in standing, so the root keeps every declaration it holds. A target
 folder the tree did not hold is a level nothing declares yet, and the crate root is where a folder of the source root and
 a module file beside it are declared: the shelf's own index declares a folder under a shelf, which this never touches.

 @param text - the text

 @param placements - every placed file, with the rule that placed it

 @param group - the shelf each target folder stands under

 @returns the text with each new level's declaration added, or the text it was given when nothing new lands there

 @example
 ```ts
 crateRootDeclaring({ text, placements, group });
 ```
 */
export function crateRootDeclaring({
  text,
  placements,
  group,
}: {
  readonly text: string;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
},): string {
  /**
   The crate root's own lines, which each level's standing declaration is looked for in.
   */
  const lines: readonly string[] = text.split('\n',);
  /**
   Each level this move declares, in the order the placements name them.
   */
  const declarations: string[] = [];
  /**
   The name of each level already declared here, so a level is declared once.
   */
  const declared = new Set<string>();
  for (const placement of placements) {
    /**
     The name the crate root declares for this placement: the shelf's own folder, the target folder, or the module file
     that lands beside the root itself.
     */
    const name: string = placement.shelf ?? (placement.targetFolder === '' ? placement.targetModule : placement.targetFolder);
    if ((name === '') || declared.has(name,)) continue;
    declared.add(name,);
    if (lines.some(function already(line): boolean {
      return line.trim() === `pub mod ${name};`;
    },)) continue;
    /**
     The sentence the group record gives this level, which its declaration opens with.
     */
    const sentence = levelSentence({
      placement,
      name,
      group,
    },);
    if (sentence !== undefined) {
      for (const part of docLinesOf({ sentence, },)) declarations.push(`/// ${part}`,);
    }
    declarations.push(`pub mod ${name};`,);
  }
  if (declarations.length === 0) return text;
  return [
    ...lines,
    ...declarations,
  ].join('\n',);
}

/**
 The rewrites a line naming an item the old index re-exported needs, when the item's module leaves the folder.

 A file of the folder names an item the folder's index re-exports as `crate::<folder>::<item>`, and the item's own module
 carries the `pub use` item into its target folder: the name the folder re-exported now stands in that folder.

 @param crateRoot - the crate's root

 @param oldFolder - the old folder's own name

 @param leaving - the files the folder keeps, which a move of some of its files leaves standing

 @param placements - every placed file, with the rule that placed it

 @returns each old name with the path that now carries it

 @example
 ```ts
 await reexportsOfTheFilesLeaving({ crateRoot, oldFolder: 'lock', leaving, placements });
 ```
 */
export async function reexportsOfTheFilesLeaving({
  crateRoot,
  oldFolder,
  leaving,
  placements,
}: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly leaving: TheFilesLeaving;
  readonly placements: readonly FilePlacement[];
},): Promise<readonly PathRewrite[]> {
  /**
   The old folder's index as it stands now, or nothing when the folder holds none.
   */
  const text = await textOrNothing({ path: join(
    crateRoot,
    'src',
    leaving.folder,
    'mod.rs',
  ), },);
  if (text === NO_FILE_AT_THE_PATH) return [];
  /**
   Each name the old index re-exports of a module that leaves, with the module that carries it.
   */
  const reexports: PathRewrite[] = [];
  for (const item of parseOldIndex({ text, },)
    .items) {
    if (item.kind !== 'use') continue;
    /**
     The item's whole text, which the module it re-exports of is read from.
     */
    const whole: string = item.lines
      .join('\n',);
    for (const module of leaving.modules) {
      if (!whole.includes(`${module}::`,)) continue;
      /**
       The placement of the module the item re-exports of, and nothing when every file of it stays.
       */
      const placement = placements.find(function isThis(one): boolean {
        return (one.module === module) && (one.source !== one.target);
      },);
      if (placement === undefined) continue;
      for (const named of reexportedNamesOf({
        lines: item.lines,
        module: item.module,
      },)) {
        reexports.push({
          from: `${oldFolder}::${named}`,
          to: `${modulePathOf({ placement, },)}::${named}`,
        },);
      }
    }
  }
  return reexports.toSorted(function longestFirst(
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
 The crate root's own text, with the moved folder's declaration given to the shelf it stands under.

 A folder that leaves the crate root for a shelf stops being a folder the root declares: the shelf is declared there
 instead, with its own sentence, and the folder's line moves into the shelf's own index. A folder that lands directly in
 the source root keeps its own declaration, under the name its target folder has.

 @param text - the text

 @param oldFolder - the old folder's own name

 @param placements - every placed file, with the rule that placed it

 @param group - the shelf each target folder stands under

 @returns the text with the declaration replaced, or the text it was given when it declares no such folder

 @example
 ```ts
 crateRootText({ text, oldFolder: 'policy', placements, group });
 ```
 */
export function crateRootText({
  text,
  oldFolder,
  placements,
  group,
}: {
  readonly text: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
},): string {
  /**
   The crate root's own lines, which the moved folder's declaration is read from.
   */
  const lines: readonly string[] = text.split('\n',);
  /**
   The line that declares the moved folder, whatever visibility it takes: the root declares most of its folders `pub`,
   and one folder of its own commands `pub(crate)`, whose declaration a search for `pub mod` alone never finds.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the moved folder's own name is a pattern, and the visibility in front of it is an optional group that no string API spells; input: one line of the crate root, which the crate holds; backtracking: the name is escaped and `[^)]*` is one greedy class with no quantifier over it, so no repetition can nest
  const declaration: RegExp = new RegExp(
    `^(?:pub(?:\\([^)]*\\))?\\s+)?mod ${escapeForRegExp({ text: oldFolder, },)};$`,
    'u',
  );
  /**
   The line the moved folder's declaration stands on, as the root numbers its lines from nothing.
   */
  const at: number = lines.findIndex(function isDeclaration(line): boolean {
    return declaration.test(line.trim(),);
  },);
  if (at === (-1)) return text;
  /**
   The first line of the doc comment, and of the attributes, that stand above the declaration and go with it: an
   attribute left above another item gates that item instead.
   */
  const start: number = docStartOf({
    lines,
    at,
  },);
  /**
   The attributes the old declaration carried, which the new one carries too: a folder the root gates with `#[cfg(test)]`
   is test-only code wherever its files land, and a declaration left ungated compiles its test-only modules into the
   release build, where the items they hold stand nowhere.
   */
  const carried: readonly string[] = lines.slice(
    start,
    at,
  )
    .filter(function isAnAttribute(line): boolean {
      return line.trimStart()
        .startsWith('#[',);
    },);
  /**
   Each level the root declares in the folder's place: a shelf, or the folder itself when it lands in the source root.
   */
  const declarations: string[] = [];
  /**
   The name of each level already declared here, so a level is declared once.
   */
  const declared = new Set<string>();
  for (const placement of placements) {
    /**
     The name the root declares this placement by: the shelf's own folder, and otherwise the target folder.
     */
    const name: string = placement.shelf ?? placement.targetFolder;
    if (declared.has(name,)) continue;
    declared.add(name,);
    if (lines.some(function already(line): boolean {
      return line.trim() === `pub mod ${name};`;
    },)) continue;
    /**
     The sentence the group record gives this level, which its declaration opens with.
     */
    const sentence = levelSentence({
      placement,
      name,
      group,
    },);
    if (sentence !== undefined) {
      for (const part of docLinesOf({ sentence, },)) declarations.push(`/// ${part}`,);
    }
    declarations.push(
      ...carried,
      `pub mod ${name};`,
    );
  }
  return [
    ...lines.slice(
      0,
      start,
    ),
    ...declarations,
    ...lines.slice(at + 1,),
  ].join('\n',);
}

/**
 A manifest's text, with the paths of the crate's source root's own level rewritten.

 The crate's root files and its two test targets stand directly under `src/` once the level goes, and this move takes the
 level of every path under it: a `path` line's `src/<source root>/` becomes `src/`, because every folder with it moves.

 @param text - the text

 @param sourceRoot - the crate's source root under `src/`

 @returns the text with each of its paths rewritten

 @example
 ```ts
 manifestText({ text: 'path = "src/lib.rs"', sourceRoot: 'native' }); // 'path = "src/lib.rs"'
 ```
 */
export function manifestText({
  text,
  sourceRoot,
}: {
  readonly text: string;
  readonly sourceRoot: string;
},): string {
  return text.split(`src/${sourceRoot}/`,)
    .join('src/',);
}

/**
 One Rust file's text with every `include_str!`, `include_bytes!`, `include!` and `#[path]` that reaches outside `src/`
 brought back one level.

 A file under the source root moves up one level with every other file there, so a relative path to a file that also moves
 stays right and a relative path that leaves `src/` reaches one folder too high. The count of `../` such a path carries is
 compared with the number of segments between `src/` and the file's own folder: a path with that many, or more, leaves the
 source root, and loses one.

 @param text - the text

 @param path - the file's own path under the crate's root

 @returns the text with each such path one `../` shorter

 @example
 ```ts
 dropOneParent({ text: 'include_str!("../../../README.md")', path: 'src/foundation/x_tests.rs' }); // 'include_str!("../../README.md")'
 ```
 */
export function dropOneParent({
  text,
  path,
}: {
  readonly text: string;
  readonly path: string;
},): string {
  /**
   The number of segments between `src/` and the file's own folder, which is also the count of `../` that stands at `src/`.
   */
  const depth: number = dirname(path,)
    .split('/',)
    .length;
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the four attribute spellings a Rust file reaches outside `src/` with are one alternative group, which no string API reads; input: one Rust source file's text; backtracking: every group is a bounded alternative and `(?:\.\.\/)+` repeats a fixed four-character sequence, so no repetition can nest inside another
  return text.replaceAll(
    /(?<head>include_(?:str|bytes)!\s*\(\s*"|include!\s*\(\s*"|#\[path = ")(?<ups>(?:\.\.\/)+)/gu,
    function oneLevelShorter(
      whole: string,
      head: string,
      ups: string
    ): string {
      /**
       The count of `../` the path carries.
       */
      const count: number = ups.split('../',)
        .length
        - 1;
      if (count < depth) return whole;
      return `${head}${ups.slice('../'.length,)}`;
    },
  );
}

/**
 The first line of the doc comment, and of the attributes, that stand above a declaration and go with it.

 An attribute left above another item gates that item instead, so the declaration moves with every line of its own doc
 comment and every attribute above it, and with nothing else.

 @param lines - the file's own lines

 @param at - the line the declaration stands on, as the file numbers its lines from nothing

 @returns the first line the declaration owns, which is its own line when no doc comment stands above it

 @example
 ```ts
 docStartOf({ lines: text.split('\n'), at: 4 });
 ```
 */
function docStartOf({
  lines,
  at,
}: {
  readonly lines: readonly string[];
  readonly at: number;
},): number {
  /**
   The first line the declaration owns, which each line of the doc comment and every attribute above it moves up.
   */
  let start: number = at;
  while (start > 0) {
    /**
     The line above, which the doc comment and the attributes above the declaration are read from.
     */
    const above: string = (lines[start - 1] ?? '').trimStart();
    if ((!above.startsWith('///',)) && (!above.startsWith('#[',))) break;
    start -= 1;
  }
  return start;
}
