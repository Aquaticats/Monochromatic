/**
 The folder-and-module pair of every name a moved file's `#[path]` line declares.

 A file whose own name is the stem of the file such a line names is declared under the name the line gives, and the move's
 placement table is keyed by the file's stem: a path that names the declared name reaches no pair, so the pair is written
 from the line the declaring file writes.

 @module
 */

import {
  dirname,
  join,
} from 'node:path';
import type {
  FilePlacement,
  PlacementAnswer,
} from './native-source-folder-placement.ts';
import { textOrNothing, } from './native-source-folder-move-applying-a-move.ts';
import { folderPathOfPlacement, } from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import { modulePathOfFolder, } from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  NO_FILE_AT_THE_PATH,
  type PathRewrite,
} from './native-source-folder-move-types.ts';

/**
 Every pair a moved file's `#[path]` line declares under a name other than its own file's stem.

 @param crateRoot - the crate's root

 @param answer - what placing the folder's files answered

 @param placements - every placed file, with the rule that placed it

 @param sourceRoot - the crate's source root under `src/`

 @returns the folder-and-module pairs, one for each declared name

 @example
 ```ts
 const declaredPairs = await declaredPairsOfThePlacedFiles({ crateRoot, answer, placements, sourceRoot });
 ```
 */
export async function declaredPairsOfThePlacedFiles({
  crateRoot,
  answer,
  placements,
  sourceRoot,
}: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
  readonly placements: readonly FilePlacement[];
  readonly sourceRoot: string;
},): Promise<readonly PathRewrite[]> {
  /**
   The folder-and-module pairs of every name a moved file's `#[path]` line declares.

   A file whose own name is the stem of the file such a line names is declared under the name the line gives, and the
   move's placement table is keyed by the file's stem: a path that names the declared name reaches no pair, so the pair is
   written here from the line the declaring file writes.
   */
  const declaredPairs: PathRewrite[] = [];
  /**
   Every file of this move that can declare a name: the files it places, and the indexes a split answered, whose own
   files no placement carries.
   */
  const declaringFiles: readonly string[] = [...new Set([
    ...placements.map(function placed(one): string {
      return one.source;
    },),
    ...answer.splitIndexes
      .map(function split(one): string {
        return one.source;
      },),
  ],),];
  for (const declaringPath of declaringFiles) {
    if (!declaringPath.endsWith('.rs',)) continue;
    /**
     The declaring file's own text, which holds the attribute and the name beside it.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each declaring file is read before the next is looked at
    const declaring = await textOrNothing({ path: join(
      crateRoot,
      'src',
      declaringPath,
    ), });
    if (declaring === NO_FILE_AT_THE_PATH) continue;
    /**
     The segments a user's path names the declaring file's own folder by.
     */
    const declaringFolder: string = modulePathOfFolder({
      path: dirname(declaringPath,),
      sourceRoot,
    },)
      .split('/',)
      .join('::',);
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a `#[path]` attribute and the `mod` line it gates are one shape across a line break, which no string API reads; input: one Rust source file's text; backtracking: every class is a single quantifier and `\s*` sits over one character class, so no repetition can nest inside another
    for (const found of declaring.matchAll(
      /#\[path = "(?<file>[^"]+\.rs)"\]\s*(?:\r?\n\s*)*(?:pub(?:\([^)]*\))?\s+)?mod (?<name>[A-Za-z0-9_]+);/gu,
    )) {
      /**
       The file the attribute names and the name the declaration gives it.
       */
      const file = found.groups
        ?.file;
      /**
       The name the declaration gives the file.
       */
      const name = found.groups
        ?.name;
      if ((file === undefined) || (name === undefined)) continue;
      /**
       The placement of the file the attribute names, which stands in the declaring file's own folder.
       */
      const target = placements.find(function isThatFile(one): boolean {
        return `src/${dirname(declaringPath,)}/${file}` === `src/${one.source}`;
      },);
      if ((target === undefined) || (target.module === name)) continue;
      declaredPairs.push({
        from: `${declaringFolder}::${name}`,
        to: `${folderPathOfPlacement({ placement: target, },)}::${name}`,
      },);
    }
  }
  return declaredPairs;
}
