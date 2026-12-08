/**
 The path a lifted file stands at inside its library's package: `src`, the folder its row names, and the file's name with
 the Rust ending on it.

 A file the placing gives a library stands at that path once the lift has written it there, and the reading of rounds 10
 and 11 is what asks whether it does (`the-crate-split-rounds-left-whether-a-library-has-left.ts`). Round 7 reads the
 same kind of whole path for the program's files, which `targetPathOf` answers beside the group map
 (`the-crate-split-rounds-left-placements.ts`).

 There is no group level inside a library, because the group map the plan writes names the program's target folders only
 (`the-crate-split-rounds-left-groups-of-program-folders.ts`), so a library's file stands at the row's own folder and no
 group above it.

 A row that names no file keeps the file's own name, which is the last segment of the key the plan's data writes the row
 under: a planning row is keyed by a module's name, whose last segment is the module, and a decided row by the path its
 file came from, whose last segment is the file's own name.
 */
import { join, } from 'node:path';

import type { PlacementRow, } from './the-crate-split-rounds-left-data-shapes.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import { exists, } from './the-crate-split-rounds-left-sources.ts';

/**
 The ending a Rust source carries, which every file name a placement gives ends with.
 */
const RUST_ENDING = '.rs';

/**
 The folder a crate's sources stand in, which is the first segment of every path a placement names inside a package.
 */
const SOURCE_FOLDER = 'src';

/**
 The path one row of the placing gives a file inside a library's package.

 @param row - where the plan puts the file

 @param key - the key the plan's data writes the row under, which names the file when the row names none

 @returns the file's path under the library's package folder

 @example
 ```ts
 const path = libraryTargetPathOf({ row: { crate: 'safe-file-saving', folder: 'saving_a_file', file: 'one_file' }, key: 'one_file' });
 ```
 */
export function libraryTargetPathOf({
  row,
  key,
}: {
  readonly row: PlacementRow;
  readonly key: string;
},): string {
  /**
   The name the move gives the file, or the file's own last name when the row names none.
   */
  const file = row.file === '' ? rustFileNameOfKey({ key, },) : `${row.file}${RUST_ENDING}`;
  return [
    SOURCE_FOLDER,
    row.folder,
    file,
  ].filter(function isSegment(segment) {
    return segment !== '';
  },)
    .join('/',);
}

/**
 The file name a row that names no file keeps: the last segment of the key the plan's data writes the row under, with the
 Rust ending on it.

 A key that already ends with the Rust ending, as a decided row's path does, keeps that one ending rather than gaining a
 second one.

 @param key - the key the plan's data writes the row under

 @returns the file's own name, ending in the Rust ending

 @example
 ```ts
 const name = rustFileNameOfKey({ key: 'native/foundation/private_storage.rs' });
 ```
 */
function rustFileNameOfKey({ key, }: {
  readonly key: string;
},): string {
  /**
   The key's last segment, which is the file's own name.
   */
  const last = key.split('/',)
    .at(-1,)
    ?? '';
  return last.endsWith(RUST_ENDING,) ? last : `${last}${RUST_ENDING}`;
}

/**
 The paths inside one library's package that the rows of the placing name for it and no file stands at.

 A library's package holds the file every one of its rows moves, at the path `libraryTargetPathOf` answers, once the lift
 has written it there. A lift that wrote a file at another path inside the package reads lifted on the four facts the
 reading held before this one and leaves the tree short of the plan, so the reading collects each path no file stands at
 rather than the fact that some file of the package holds the name.

 @param root - repository root the paths are named from

 @param packageFolder - absolute path of the folder the library's crate stands in, `package/<job>/core-rust`

 @param rows - the rows of the placing that name the library, each with the key the data writes it under

 @returns the paths no file stands at, as a reader opens them from the repository's top level, in the order the rows are
 written

 @example
 ```ts
 const missing = await pathsNoFileStandsAtOf({ root: '/repo', packageFolder: '/repo/package/a/core-rust', rows: [] });
 ```
 */
export async function pathsNoFileStandsAtOf({
  root,
  packageFolder,
  rows,
}: {
  readonly root: string;
  readonly packageFolder: string;
  readonly rows: readonly {
    readonly key: string;
    readonly row: PlacementRow
  }[];
},): Promise<readonly string[]> {
  /**
   Each row's path inside the package, and nothing where a file stands there.
   */
  const missing = await Promise.all(rows.map(async function missingAt({
    key,
    row,
  }) {
    /**
     The path this row names, inside the library's package.
     */
    const path = join(
      packageFolder,
      libraryTargetPathOf({
        row,
        key,
      },),
    );
    return await exists({ path, },) ? undefined : nameInTree({
      root,
      path,
    },);
  },),);
  return missing.filter(function noFileStandsThere(path): path is string {
    return path !== undefined;
  },);
}
