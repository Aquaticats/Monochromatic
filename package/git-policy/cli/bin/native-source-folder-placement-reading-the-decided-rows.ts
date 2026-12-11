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

import { PlacementDataError, } from './native-source-folder-placement-placement-data-error.ts';
import type { PlacementRow, } from './native-source-folder-placement.ts';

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
  const name: string = `${folder.split('/')
    .join('__',)}.json`;
  /**
   The rows of this folder, or none when no round has written them yet.
   */
  let text: string;
  try {
    text = await readFile(
      join(
        path,
        name,
      ),
      'utf8',
    );
  }
  catch (error) {
    if ((error as { readonly code?: unknown; }).code === 'ENOENT') return new Map();
    throw error;
  }
  const parsed: unknown = JSON.parse(text,);
  if (((typeof parsed) !== 'object') || (parsed === null)
    || Array.isArray(parsed,)) {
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
    const row: unknown = value;
    if (((typeof row) !== 'object') || (row === null)
      || ((typeof (row as { readonly crate?: unknown; }).crate) !== 'string')
      || ((typeof (row as { readonly folder?: unknown; }).folder) !== 'string')
      || ((typeof (row as { readonly file?: unknown; }).file) !== 'string')
      || ((typeof (row as { readonly why?: unknown; }).why) !== 'string')) {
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
        crate: (row as { readonly crate: string; }).crate,
        folder: (row as { readonly folder: string; }).folder,
        file: (row as { readonly file: string; }).file,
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
  let names: readonly string[];
  try {
    names = await readdir(path,);
  }
  catch (error) {
    if ((error as { readonly code?: unknown; }).code === 'ENOENT') return new Map();
    throw error;
  }
  /**
   Every row, by the source file it decides.
   */
  const rows = new Map<string, PlacementRow>();
  for (const name of names.filter(function isRows(file): boolean {
    return file.endsWith('.json',);
  },)
    .toSorted()) {
    const folder: string = name.slice(
      0,
      -'.json'.length,
    )
      .split('__',)
      .join('/',);
    for (const [source, row] of await readDecidedRows({
      path,
      folder,
    },)) rows.set(
      source,
      row,
    );
  }
  return rows;
}
