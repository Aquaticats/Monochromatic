/**
 The rows under `layout-placement/decided/`, which are the file of rows that the rounds changing no Rust write.

 A row is `{ crate, folder, file, why }`, and its key is the path the file came from. One file of rows holds the decisions
 of one source folder, named after the folder with its slashes doubled, so a folder no round has decided yet answers with no
 row at all rather than with a refusal.

 @module
 */

import {
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { isMissingPathError, } from './native-gate-paths.ts';
import { PlacementDataError, } from './native-source-folder-placement-placement-data-error.ts';
import { isAJsonObject, } from './native-source-folder-placement-reading-a-json-object.ts';
import type { PlacementRow, } from './native-source-folder-placement.ts';

//region The two reads that answer a sentinel rather than an exception

/**
 The sentinel of a file of decided rows that no round has written yet.
 */
const NO_DECIDED_ROWS_FILE: unique symbol = Symbol('a decided folder holds no file of that name');

/**
 The sentinel of a decided folder the tree does not hold at all.
 */
const NO_DECIDED_FOLDER: unique symbol = Symbol('a tree holds no folder of decided lines');

/**
 The text of one file of the decided folder, or the sentinel of a file no round has written.

 @param path - the file of rows to read

 @returns the file's whole text, or {@link NO_DECIDED_ROWS_FILE} when the folder holds no such file

 @throws Error when the file cannot be read and a file of that name is there

 @example
 ```ts
 await decidedRowsTextOf({ path: 'layout-placement/decided/lock.json' });
 ```
 */
async function decidedRowsTextOf({ path, }: {
  readonly path: string;
},): Promise<string | typeof NO_DECIDED_ROWS_FILE> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (isMissingPathError({ error, },)) return NO_DECIDED_ROWS_FILE;
    throw error;
  }
}

/**
 The names one decided folder holds, or the sentinel of a folder the tree does not hold.

 @param path - the folder of rows

 @returns every name the folder holds, or {@link NO_DECIDED_FOLDER} when the tree holds no such folder

 @throws Error when the folder cannot be read and a folder of that name is there

 @example
 ```ts
 await decidedRowFileNamesOf({ path: 'layout-placement/decided' });
 ```
 */
async function decidedRowFileNamesOf({ path, }: {
  readonly path: string;
},): Promise<readonly string[] | typeof NO_DECIDED_FOLDER> {
  try {
    return await readdir(path,);
  }
  catch (error) {
    if (isMissingPathError({ error, },)) return NO_DECIDED_FOLDER;
    throw error;
  }
}

//endregion The two reads that answer a sentinel rather than an exception

/**
 Whether a value the file writes is one decided row, which holds the four strings a row owes.

 @param value - the value read at one source file's key

 @returns whether the value is a decided row

 @example
 ```ts
 isADecidedRow({ crate: 'cli', folder: 'the_lock', file: 'index_lock', why: 'round 7' }); // true
 ```
 */
function isADecidedRow(value: unknown,): value is {
  readonly crate: string;
  readonly folder: string;
  readonly file: string;
  readonly why: string;
} {
  if (!isAJsonObject(value,)) return false;
  return ((typeof value.crate) === 'string')
    && ((typeof value.folder) === 'string')
    && ((typeof value.file) === 'string')
    && ((typeof value.why) === 'string');
}

/**
 Reads the decided rows of one source folder, which is the file of rows the rounds that change no Rust write.

 @param path - the folder of rows, which is `layout-placement/decided`

 @param folder - the source folder's path under `src/`, as in `lock`

 @returns the row of each source file the data decides, keyed by the file's path under `src/`

 @throws PlacementDataError when a row does not hold the four strings a decided row owes

 @example
 ```ts
 const rows = await readDecidedRows({ path: 'layout-placement/decided', folder: 'lock' });
 ```
 */
export async function readDecidedRows({
  path,
  folder,
}: {
  readonly path: string;
  readonly folder: string;
},): Promise<ReadonlyMap<string, PlacementRow>> {
  /**
   The name of this folder's file of rows, which spells the folder's slashes doubled.
   */
  const name: string = `${folder.split('/')
    .join('__',)}.json`;
  /**
   The rows of this folder, or none when no round has written them yet.
   */
  const text = await decidedRowsTextOf({
    path: join(
      path,
      name,
    ),
  },);
  if (text === NO_DECIDED_ROWS_FILE) return new Map();
  /**
   The file read as JSON, which no row is read from until the shape check below says so.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isAJsonObject(parsed,)) {
    throw new PlacementDataError(`The decided rows '${join(
      path,
      name,
    )}' are not one JSON object.`,);
  }
  /**
   The decided row of each source file.
   */
  const rows = new Map<string, PlacementRow>();
  for (const [source, value] of Object.entries(parsed,)) {
    if (!isADecidedRow(value,)) {
      throw new PlacementDataError(
        `The decided row for '${source}' in '${join(
          path,
          name,
        )}' is not { crate, folder, file, why }.`,
      );
    }
    rows.set(
      source,
      {
        crate: value.crate,
        folder: value.folder,
        file: value.file,
      },
    );
  }
  return rows;
}

/**
 Every decided row of the tree, read from every file of the decided folder.

 A move of a folder that already stands where its rows sent it reads a row whose key is the path the file came from, which
 is a file of the folder the row was written for, not of the folder the file stands in now. So the mover reads them all,
 and `decidedRowOf` matches a file against a row's key and against the target the row gives.

 @param path - the folder of rows, which is `layout-placement/decided`

 @returns the row of each source file every one of those files decides, keyed by the file's path under `src/`

 @throws PlacementDataError when a row does not hold the four strings a decided row owes

 @example
 ```ts
 const rows = await readEveryDecidedRow({ path: 'layout-placement/decided' });
 ```
 */
export async function readEveryDecidedRow({ path, }: {
  readonly path: string;
},): Promise<ReadonlyMap<string, PlacementRow>> {
  /**
   The names the decided folder holds, or nothing when no round has written a row at all.
   */
  const names = await decidedRowFileNamesOf({ path, },);
  if (names === NO_DECIDED_FOLDER) return new Map();
  /**
   The rows of each file of the folder, read together so one instruction waits on the kernel once.
   */
  const decided: readonly ReadonlyMap<string, PlacementRow>[] = await Promise.all(
    names.filter(function isRows(file): boolean {
      return file.endsWith('.json',);
    },)
      .toSorted()
      .map(async function rowsOf(name): Promise<ReadonlyMap<string, PlacementRow>> {
        /**
         The source folder this file of rows decides, read from its name.
         */
        const folder: string = name.slice(
          0,
          -'.json'.length,
        )
          .split('__',)
          .join('/',);
        return await readDecidedRows({
          path,
          folder,
        },);
      },),
  );
  /**
   Every row, by the source file it decides.
   */
  const rows = new Map<string, PlacementRow>();
  for (const one of decided) for (const [source, row] of one) rows.set(
    source,
    row,
  );
  return rows;
}
