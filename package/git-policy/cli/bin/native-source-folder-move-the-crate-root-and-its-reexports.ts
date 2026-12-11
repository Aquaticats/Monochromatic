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
  SourceFolderMoveRefusal,
  type PathRewrite,
  OLD_TOP_DOCS_PAGE,
} from './native-source-folder-move-types.ts';

/**
 The crate root's own text with a level this move creates declared, when the level is one the root declares.

 A move of some files leaves the folder they stood in standing, so the root keeps every declaration it holds. A target
 folder the tree did not hold is a level nothing declares yet, and the crate root is where a folder of the source root and
 a module file beside it are declared: the shelf's own index declares a folder under a shelf, which this never touches.

 @param options - the crate root's rewritten text, the placements and the group file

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
  const lines: readonly string[] = text.split('\n',);
  /**
   Each level this move declares, in the order the placements name them.
   */
  const declarations: string[] = [];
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
    const sentence: string | undefined = levelSentence({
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

 @param options - the crate's root, the old folder's name, the files that leave and the placements of the folder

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
  const text: string | null = await textOrNothing({ path: join(
    crateRoot,
    'src',
    leaving.folder,
    'mod.rs',
  ), },);
  if (text === null) return [];
  /**
   Each name the old index re-exports of a module that leaves, with the module that carries it.
   */
  const reexports: PathRewrite[] = [];
  for (const item of parseOldIndex({ text, },)
    .items) {
    if (item.kind !== 'use') continue;
    const whole: string = item.lines
      .join('\n',);
    for (const module of leaving.modules) {
      if (!whole.includes(`${module}::`,)) continue;
      const placement: FilePlacement | undefined = placements.find(function isThis(one): boolean {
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

 @param options - the crate root's rewritten text, the old folder's name, the placements and the group file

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
  const lines: readonly string[] = text.split('\n',);
  /**
   The line that declares the moved folder, whatever visibility it takes: the root declares most of its folders `pub`,
   and one folder of its own commands `pub(crate)`, whose declaration a search for `pub mod` alone never finds.
   */
  const declaration: RegExp = new RegExp(
    `^(?:pub(?:\\([^)]*\\))?\\s+)?mod ${escapeForRegExp({ text: oldFolder, },)};$`,
    'u',
  );
  const at: number = lines.findIndex(function isDeclaration(line): boolean {
    return declaration.test(line.trim(),);
  },);
  if (at === (-1)) return text;
  /**
   The first line of the doc comment, and of the attributes, that stand above the declaration and go with it: an
   attribute left above another item gates that item instead.
   */
  let start: number = at;
  while (start > 0) {
    const above: string = (lines[start - 1] ?? '').trimStart();
    if ((!above.startsWith('///',)) && (!above.startsWith('#[',))) break;
    start -= 1;
  }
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
  const declared = new Set<string>();
  for (const placement of placements) {
    const name: string = placement.shelf ?? placement.targetFolder;
    if (declared.has(name,)) continue;
    declared.add(name,);
    if (lines.some(function already(line): boolean {
      return line.trim() === `pub mod ${name};`;
    },)) continue;
    const sentence: string | undefined = levelSentence({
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
 The page that keeps the top docs of the indexes a move replaced, with each record appended under the path of the index it
 keeps and the commit the move is made on.

 An old index's `What:`/`Why:` paragraph is carried into no new index, because it speaks of a folder that no longer stands,
 and no sentence of it may be lost: the move appends it to
 `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md` in the same commit as the move
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "Round 7: what the index of a target folder opens with, and
 what becomes of an old index's top doc").

 @param options - the crate's root, the folder this move was handed, each index the split answered, the whole top doc of
 each index the move retires without carrying a line of it, and the message the move's one commit is made with

 @returns the page's path and new text with the count of records appended, and nothing when no index was replaced

 @example
 ```ts
 const page = await planOldTopDocs({ crateRoot, oldFolder: 'lock', splitIndexes, retiredIndexTopDocs: [], message });
 ```
 */
export async function planOldTopDocs({
  crateRoot,
  oldFolder,
  splitIndexes,
  retiredIndexTopDocs,
  message,
}: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly retiredIndexTopDocs: readonly RetiredIndexTopDoc[];
  readonly message: string;
}): Promise<{
  readonly path: string;
  readonly text: string;
  readonly paragraphs: number
} | undefined> {
  /**
   Each record the page holds: the paragraph a replaced index gave back, under the folder this move was handed, and the
   whole top doc of each index the move retires, under the path that index stood at. A text two records hold stands once.
   */
  const records: readonly {
    readonly source: string;
    readonly text: string
  }[] = [...new Map<string, string>([
    ...splitIndexes.map(function paragraphOf(split): [
      string,
      string
    ] {
      return [
        split.oldParagraph,
        split.source,
      ];
    },),
    ...retiredIndexTopDocs.map(function retired(one): [
      string,
      string
    ] {
      return [
        one.topDoc,
        one.source,
      ];
    },),
  ],),].map(function record([text, source]): {
    readonly source: string;
    readonly text: string
  } {
    return {
      source,
      text,
    };
  },)
    .filter(function isParagraph(record): boolean {
      return record.text
        .trim()
        !== '';
    },);
  if (records.length === 0) return undefined;
  /**
   The page's own path under the crate's root.
   */
  const path = OLD_TOP_DOCS_PAGE;
  /**
   The page as it stands, which a move that replaces an index always holds already.
   */
  const before: string | null = await textOrNothing({ path: join(
    crateRoot,
    path,
  ), },);
  if (before === null) {
    throw new SourceFolderMoveRefusal(
      `this move replaces the index of '${oldFolder}', whose \`What:\`/\`Why:\` paragraph no new index carries, and the page that keeps it, '${path}', is not there: the move refuses rather than lose a sentence of the old index`,
    );
  }
  /**
   Each record, with the path of the index it keeps and the commit its move is made on.
   */
  const appended: readonly string[] = records.map(function entry(record): string {
    return [
      `### \`${record.source}\``,
      '',
      `The commit \`${message.split('\n',)[0] ?? ''}\` moved this folder.`,
      '',
      '````text',
      record.text,
      '````',
      '',
    ].join('\n',);
  },);
  return {
    path,
    text: `${before.replaceAll(
      /\n+$/gu,
      '',
    )}\n\n${appended.join('\n',)}`,
    paragraphs: records.length,
  };
}

/**
 A manifest's text, with the paths of the crate's source root's own level rewritten.

 The crate's root files and its two test targets stand directly under `src/` once the level goes, and this move takes the
 level of every path under it: a `path` line's `src/<source root>/` becomes `src/`, because every folder with it moves.

 @param options - the manifest's text and the source root the move takes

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

 @param options - the file's text and its path under the crate's root before the move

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
  return text.replaceAll(
    /(include_(?:str|bytes)!\s*\(\s*"|include!\s*\(\s*"|#\[path = ")((?:\.\.\/)+)/gu,
    function oneLevelShorter(
      whole,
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
