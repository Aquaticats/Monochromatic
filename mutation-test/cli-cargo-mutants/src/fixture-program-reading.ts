/**
 Reads what a fixture program left behind: the files under its evidence
 directory and the calls its stand-ins recorded.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import {
  argumentSeparator,
  callTerminator,
} from './fake-programs.ts';

/**
 Read every file under a directory.

 @param root - directory to read
 
 @param relative - path below the root that is being read
 
 @returns pairs of relative path and text, in path order
 
 @example
 ```ts
 await readTree({ root: '/evidence', relative: '' });
 ```
 */
export async function readTree({
  root,
  relative,
}: {
  readonly root: string;
  readonly relative: string;
}): Promise<readonly (readonly [
  string,
  string
])[]> {
  /**
   Entries of the directory.
   */
  const entries = await readdir(
    join(
      root,
      relative,
    ),
    { withFileTypes: true },
  );
  /**
   Pairs of each entry, one for a file and the subtree for a directory.
   */
  const pairs = await Promise.all(entries.map(async function readEntry(entry) {
    /**
     Path of the entry below the root.
     */
    const path = join(
      relative,
      entry.name,
    );
    return entry.isDirectory()
      ? readTree({
        root,
        relative: path,
      })
      : [[
        path,
        await readFile(
          join(
            root,
            path,
          ),
          'utf8',
        ),
      ] as const];
  }));
  return pairs.flat()
    .toSorted(function byPath(
      [first],
      [second]
    ) {
      return first.localeCompare(second);
    });
}

/**
 Split the recorded calls into argument lists.

 @param log - text the stand-ins appended to, or empty when nothing was called
 
 @returns one list per call
 
 @example
 ```ts
 splitCalls('a\u0001b\u0002');
 ```
 */
export function splitCalls(log: string): readonly (readonly string[])[] {
  return log.split(callTerminator)
    .filter(function isCall(record) {
      return record !== '';
    })
    .map(function splitArguments(record) {
      return record.split(argumentSeparator);
    });
}
