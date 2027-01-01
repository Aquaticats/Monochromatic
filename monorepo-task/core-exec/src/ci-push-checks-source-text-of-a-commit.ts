/**
 The texts of one commit's source files for the package tests check's import graph: read from the checkout's disk when
 it matches the commit, or from the commit's own blobs in batches under the runner's output cap.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { fileTextsOf, } from './ci-push-checks-git-file-texts.ts';
import { checkoutDiffersUnder, } from './ci-push-checks-git.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

//region Constants

/**
 The number of source paths one `git cat-file --batch` read carries. The repository's source files average about 8 KB,
 so a batch is about 16 MB and stays under the 64 MB the runner holds.
 */
const SOURCE_PATHS_PER_BATCH = 2_000;

//endregion Constants

/**
 The source texts one commit's files give the import graph.

 @param runner - runs Git on the commit

 @param commit - the commit under test

 @param paths - the source files the graph reads

 @returns each file's text, by its repository-relative path

 @example
 ```ts
 await sourceTextsOfCommit({ runner, commit: 'HEAD', paths: ['package/a/core/src/index.ts'] });
 ```
 */
export async function sourceTextsOfCommit({
  runner,
  commit,
  paths,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
  readonly paths: readonly string[];
}): Promise<ReadonlyMap<string, string>> {
  /**
   Whether the checkout differs from this commit under the package folder, which decides where texts are read.
   */
  const fromCommit = await checkoutDiffersUnder({
    runner,
    commit,
    folder: 'package/',
  },);
  /**
   Each source file's text, by its path.
   */
  const texts = new Map<string, string>();
  if (!fromCommit) {
    /**
     Each file read from the checkout's disk in parallel.
     */
    const reads = await Promise.all(paths.map(async function readOne(path: string,) {
      try {
        return [
          path,
          await readFile(
            join(
              process.cwd(),
              path,
            ),
            'utf8',
          ),
        ] as const;
      }
      catch (error) {
        // A file the checkout no longer holds is left out, which the graph marks unparseable.
        void String(error,);
        return undefined;
      }
    },),);
    for (const entry of reads) {
      if (entry !== undefined) texts.set(
        entry[0],
        entry[1],
      );
    }
    return texts;
  }
  /**
   Each batch's texts read from the commit's own blobs.
   */
  const batches = await Promise.all(Array.from(
    { length: Math.ceil(paths.length / SOURCE_PATHS_PER_BATCH,), },
    async function readBatch(
      _: unknown,
      index: number,
    ) {
      return await fileTextsOf({
        runner,
        commit,
        paths: paths.slice(
          index * SOURCE_PATHS_PER_BATCH,
          (index + 1) * SOURCE_PATHS_PER_BATCH,
        ),
      },);
    },
  ),);
  for (const batch of batches) {
    for (const [path, text,] of batch) texts.set(
      path,
      text,
    );
  }
  return texts;
}
