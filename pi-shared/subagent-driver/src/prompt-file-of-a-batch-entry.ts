/**
 Reads the prompt file one batch entry names, which is its own file under the runs folder unless it is a path.

 @module
 */

import {
  isAbsolute,
  join,
} from 'node:path';
import type { BatchEntry, } from './batch-list.ts';

/**
 Reads the prompt file one entry names, which is its own file under the runs folder unless it is a path.

 @param entry - the entry

 @param runsFolder - folder the runs live in

 @returns the prompt file's path

 @example
 ```ts
 const prompt = promptFileOf({ entry: { name: 'a', branch: 'feat/a', }, runsFolder: '/runs', },);
 ```
 */
export function promptFileOf({
  entry,
  runsFolder,
}: {
  readonly entry: BatchEntry;
  readonly runsFolder: string;
}): string {
  /**
   The prompt the entry names, or the one its name gives.
   */
  const named = entry.prompt ?? `${entry.name}-prompt.md`;
  return isAbsolute(named,) ? named : join(
    runsFolder,
    named,
  );
}
