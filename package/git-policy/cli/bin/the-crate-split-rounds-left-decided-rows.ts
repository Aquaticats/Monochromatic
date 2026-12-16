/**
 The rows the coordinating session decided under `layout-placement/decided/`, one file for each source folder.

 `layout-placement/README.md` gives the order a file's placement is found in, and these rows are its last source: a file
 neither the planning rows nor the two rules place has a row here. The reading that asks them is
 `the-crate-split-rounds-left-placements.ts`.
 */
import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type PlacementRow,
  isAnObject,
  rowOf,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  PLACEMENT_DATA,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import {
  isDirectory,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

/**
 The folder the decided rows of the coordinating session sit in, relative to the package.
 */
const DECIDED_FOLDER = 'package/git-policy/cli/layout-placement/decided';

/**
 The rows the coordinating session decided under `layout-placement/decided/`, one file for each source folder.

 @param context - repository root the rows are read from

 @returns every decided row, keyed by the file's path under `src`

 @throws Error when the decided folder or one of its files cannot be read

 @example
 ```ts
 const decided = await decidedRowsOf({ root: '/repo' });
 ```
 */
export async function decidedRowsOf(context: ReadingContext,): Promise<ReadonlyMap<string, PlacementRow>> {
  /**
   The folder the decided rows sit in.
   */
  const folder = join(
    context.root,
    DECIDED_FOLDER,
  );
  /**
   Whether that folder stands at all, which a tree holding no decided row yet does not have.
   */
  const stands = await isDirectory({ path: folder, },);
  if (!stands)
    return new Map<string, PlacementRow>();
  /**
   The files of that folder.
   */
  const listed = await readdir(folder,);
  /**
   The rows each file holds, read together.
   */
  const perFile = await Promise.all(listed
    .filter(function isJson(name) {
      return name.endsWith('.json',);
    },)
    .map(async function rowsInFile(name) {
      return {
        name,
        written: JSON.parse(await readText({ path: join(
          folder,
          name,
        ), },),) as unknown,
      };
    },),);
  /**
   Every decided row, by the file's path under `src`.
   */
  const decided = new Map<string, PlacementRow>();
  for (const one of perFile) {
    if (!isAnObject(one.written,))
      throw new Error(`${DECIDED_FOLDER}/${one.name} holds no object`,);
    for (const [under, value] of Object.entries(one.written,)) {
      /**
       This row as a reading uses it.
       */
      const { row: placed, } = rowOf(value,);
      if (placed !== undefined)
        decided.set(
          under,
          placed,
        );
    }
  }
  return decided;
}
