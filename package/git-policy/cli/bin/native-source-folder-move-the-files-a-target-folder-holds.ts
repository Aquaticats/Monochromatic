/**
 The files one target folder holds after the move, read as the names and sentences its block gives them and the list its index
 writes.
 */

import { isATestFile, } from './native-source-folder-move-the-files-a-move-rewrites.ts';
import { lineOf, } from './native-source-folder-move-reading-the-target-blocks.ts';


import {
  dirname,
  join,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  textOrNothing,
} from './native-source-folder-move-applying-a-move.ts';
import {
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  NO_FILE_AT_THE_PATH,
  type TargetFolderFile,
  type TargetBlock,
} from './native-source-folder-move-types.ts';

/**
 The count of lines a `#[cfg(test)]` gate may mount its file on, which its declaration follows within.
 */
const LINES_A_GATE_MOUNTS_ON = 3;

/**
 The files one target folder holds after the move, each with the module it declares then.

 A test file is no entry of an index's list, so the folder's own controls stand out of the order the list reads.

 @param placements - the files this move places

 @param newSourceText - every source file's text after the move

 @param target - the target folder's own name

 @returns each file's name, module and rewritten text, in the order the walk placed them

 @example
 ```ts
 filesOfTargetFolder({ placements, newSourceText, target: 'the_lock' });
 ```
 */
export function filesOfTargetFolder({
  placements,
  newSourceText,
  target,
  testOnly,
}: {
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly target: string;
  readonly testOnly: ReadonlySet<string>;
},): readonly TargetFolderFile[] {
  /**
   Each file of the folder this move writes, and no index and no file the layout rules read as no module of the folder: a
   file only tests compile, and a sidecar another file mounts under `#[cfg(test)]`.
   */
  const here: readonly FilePlacement[] = placements.filter(function landsHere(placement): boolean {
    if (placement.targetFolder !== target) return false;
    if (placement.target
      .endsWith('/mod.rs',)) return false;
    if (placement.targetModule
      .endsWith('_tests',)
      || placement.targetModule
        .endsWith('_test',)) return false;
    return !testOnly.has(`src/${dirname(placement.source,)}/${lastSegment({ path: placement.target, },)}`,);
  },);
  return here.map(function one(placement): TargetFolderFile {
    return {
      name: lastSegment({ path: placement.target, },),
      module: placement.targetModule,
      text: newSourceText.get(`src/${placement.source}`,) ?? '',
    };
  },);
}

/**
 The files an index standing at a target folder lists that still stand beside it.

 An index the move finds already standing belongs to the folder's earlier moves, and its list names files this move does
 not write: their own text is what tells the merged list the order the top-doc rule reads.

 @param crateRoot - the crate's root

 @param folderPath - the folder's path under the crate's root

 @param listed - the names the standing index lists

 @param writing - the names this move writes

 @returns each file that stands there, with the module it declares

 @example
 ```ts
 await filesStandingBeside({ crateRoot, folderPath: 'src/the_lock', listed, writing });
 ```
 */
export async function filesStandingBeside({
  crateRoot,
  folderPath,
  listed,
  writing,
}: {
  readonly crateRoot: string;
  readonly folderPath: string;
  readonly listed: readonly string[];
  readonly writing: ReadonlySet<string>;
},): Promise<readonly TargetFolderFile[]> {
  /**
   The names this move does not write, each read beside the standing index.
   */
  const names: readonly string[] = listed.filter(function notWritten(name): boolean {
    return !writing.has(name,);
  },);
  /**
   Each file's text, and nothing for a name the folder no longer holds.
   */
  const texts = await Promise.all(names.map(function readOne(name) {
    return textOrNothing({ path: join(
      crateRoot,
      folderPath,
      name,
    ), },);
  },),);
  /**
   Each file that stands there, with the module it declares.
   */
  const files: TargetFolderFile[] = [];
  for (const [at, name,] of names.entries()) {
    /**
     The file's own text, and nothing when the folder no longer holds it.
     */
    const text = texts[at];
    if ((text === NO_FILE_AT_THE_PATH) || (text === undefined)) continue;
    files.push({
      name,
      module: stripRustExtension({ name, },),
      text,
    },);
  }
  return files;
}

/**
 The names one target tree block lists, in the order it lists them, and none when the page gives the folder no block.

 @param block - the folder's block, and nothing when the page holds none

 @returns each file name the block lists

 @example
 ```ts
 namesOfBlock({ block }); // ['alpha.rs', 'beta.rs']
 ```
 */
export function namesOfBlock({ block, }: {
  readonly block?: TargetBlock;
},): readonly string[] {
  if (block === undefined) return [];
  return block.files
    .map(function nameOf(row): string {
      return row.name;
    },);
}

/**
 The sentence the target tree's block gives one file, and empty when no block gives it one.

 @param block - the folder's block, and nothing when the page holds none

 @param name - the file's name

 @returns the block's sentence for the file

 @example
 ```ts
 sentenceOfBlock({ block, name: 'alpha.rs' }); // 'The alpha module of the fixture.'
 ```
 */
export function sentenceOfBlock({
  block,
  name,
}: {
  readonly block?: TargetBlock;
  readonly name: string;
},): string {
  if (block === undefined) return '';
  return block.files
    .find(function named(row): boolean {
      return row.name === name;
    },)
    ?.sentence
    ?? '';
}

/**
 One text without the newlines it ends with.

 @param text - the text to cut

 @returns the text up to its last line that holds a character, and empty when it holds none

 @example
 ```ts
 withoutTrailingNewlines({ text: 'a\n\n' }); // 'a'
 ```
 */
function withoutTrailingNewlines({ text, }: {
  readonly text: string;
},): string {
  return text.slice(
    0,
    afterTheTextsLastLine({ text, },),
  );
}

/**
 The position after one text's last character that is no newline.

 @param text - the text whose trailing newlines go

 @returns the position after the last character that is no newline, and zero when every character is one

 @example
 ```ts
 afterTheTextsLastLine({ text: 'a\n\n' }); // 1
 ```
 */
function afterTheTextsLastLine({ text, }: {
  readonly text: string;
},): number {
  /**
   The position being read, which every trailing newline moves back.
   */
  let end: number = text.length;
  while ((end > 0) && ((text[end - 1] === '\n') || (text[end - 1] === '\r'))) end -= 1;
  return end;
}

/**
 One file's name without `.rs`, which is the module it declares.

 @param name - the file's name

 @returns the name without the extension, and the name as it stands when it ends otherwise

 @example
 ```ts
 stripRustExtension({ name: 'alpha.rs' }); // 'alpha'
 ```
 */
function stripRustExtension({ name, }: {
  readonly name: string;
},): string {
  return name.endsWith('.rs',) ? name.slice(
    0,
    -'.rs'.length
  ) : name;
}

/**
 One index standing at a target folder with the items a split carried into that folder after its own.

 The standing index keeps every line it holds, its top doc and its list included; the carried `mod` lines and `use` items
 follow its body, each group of lines apart from the next.

 @param standing - the standing index's text

 @param carried - the lines the split carried

 @returns the merged index's whole text

 @example
 ```ts
 mergedIndex({ standing, carried: ['pub mod alpha;'] });
 ```
 */
export function mergedIndex({
  standing,
  carried,
}: {
  readonly standing: string;
  readonly carried: readonly string[];
},): string {
  if (carried.length === 0) return standing;
  /**
   The standing index's text without the newlines it ends with, which the carried lines follow after one blank line.
   */
  const head: string = withoutTrailingNewlines({ text: standing, },);
  return `${head}\n\n${carried.join('\n',)}\n`;
}

/**
 Every file one `#[cfg(test)]` declaration mounts, keyed by the folder the mounting file stands in and the file's name.

 A sidecar a production file mounts under `#[cfg(test)]` is no module of the folder: the layout rules read production
 code only, so the module tree holds no such file and an index that lists it names a file the rule does not read.

 @param texts - every source file's text after the move, keyed by the path it stood at

 @returns each mounted file's `folder/name`, the folder being the mounting file's own folder before the move

 @example
 ```ts
 testOnlyNamesOf({ texts }); // Set { 'src/native/source_folder/odd_guest_tests.rs' }
 ```
 */
export function testOnlyNamesOf({ texts, }: {
  readonly texts: ReadonlyMap<string, string>;
},): ReadonlySet<string> {
  /**
   Each file a test-only declaration mounts.
   */
  const names = new Set<string>();
  for (const [path, text] of texts) {
    if ((!path.endsWith('.rs',)) || isATestFile({ path, },)) continue;
    /**
     The file's lines, which the gate and the declaration stand in.
     */
    const lines: readonly string[] = text.split('\n',);
    for (let at = 0; at < lines.length; at += 1) {
      if (lineOf({
        lines,
        position: at,
      },)
        .trim()
        !== '#[cfg(test)]') continue;
      /**
       The file the gate mounts, by its `#[path]` value or by the module name a `mod` line gives.
       */
      let mounted = '';
      for (let next = at + 1; (next < lines.length) && (next <= (at
        + LINES_A_GATE_MOUNTS_ON)); next += 1) {
        /**
         The line under the gate, without the spaces in front of it.
         */
        const line: string = lineOf({
          lines,
          position: next,
        },)
          .trim();
        /**
         The `#[path]` value the gate writes, which is the file's own name relative to the mounting file.
         */
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the attribute is a fixed directive holding one quoted value, which a scan would restate as three index checks; input: one line of a Rust source file; backtracking: one quote-bounded class between fixed tokens, so no repetition can nest
        const pathAttribute = /^#\[path = "(?<path>[^"]+)"\]$/u
          .exec(line,)
          ?.groups
          ?.path;
        if (pathAttribute !== undefined) {
          mounted = pathAttribute.split('/',)
            .at(-1,)
            ?? '';
          continue;
        }
        /**
         The module a `mod` line declares, which is its own file beside the mounting file.
         */
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a declaration is an optional visibility, a keyword, a name and a semicolon, whose optional group no index scan reads without restating it; input: one line of a Rust source file; backtracking: two fixed-width optional groups and one bounded name class, so no repetition can nest
        const module = /^(?:pub(?:\([^)]*\))?\s+)?mod (?<module>[a-z0-9_]+);$/u
          .exec(line,)
          ?.groups
          ?.module;
        if (module !== undefined) {
          if (mounted === '') mounted = `${module}.rs`;
          break;
        }
        if (!line.startsWith('#[',)) break;
      }
      if (mounted !== '') names.add(`${dirname(path,)}/${mounted}`,);
    }
  }
  return names;
}
