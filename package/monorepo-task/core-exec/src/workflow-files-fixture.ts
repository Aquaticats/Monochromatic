/**
 Reads the workflow files of this repository for the tests that hold them to a rule.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { parse, } from 'yaml';

/**
 The root of this checkout.
 */
const repositoryRoot = fileURLToPath(new URL(
  '../../../../',
  import.meta.url,
),);

/**
 Reads every workflow file.

 @returns each file parsed, by its path from the repository root, in the order of the paths

 @example
 ```ts
 const workflows = await readWorkflowFiles();
 ```
 */
export async function readWorkflowFiles(): Promise<ReadonlyMap<string, unknown>> {
  /**
   Paths of the workflow files, as Git holds them.
   */
  const paths = await Array.fromAsync(glob(
    '.github/workflows/*.{yml,yaml}',
    { cwd: repositoryRoot, },
  ),);
  /**
   Each path with its parsed file.
   */
  const entries = await Promise.all(paths.toSorted()
    .map(async function read(path,): Promise<readonly [
      string,
      unknown,
    ]> {
      /**
       Text of one workflow file.
       */
      const text = await readFile(
        join(
          repositoryRoot,
          path,
        ),
        'utf8',
      );
      return [
        path,
        parse(text,),
      ];
    },),);
  return new Map(entries,);
}
