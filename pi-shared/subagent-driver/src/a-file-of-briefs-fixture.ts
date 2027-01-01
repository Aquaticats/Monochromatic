/**
 A folder of a test's own holding a runs folder, a waiting folder of held batches and a `.git` folder so a command reads the folder
 as a checkout, thrown away when the test ends: what every test of a file of briefs writes its briefs into.

 Nothing here reads the real runs folder or the real queue, and no test starts a run.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 A folder this test throws away, with the three folders a file of briefs is written into.
 */
export type BriefsFolder = {
  /**
   The folder everything else is in.
   */
  readonly path: string;

  /**
   The folder the prompts and the batch lists are written in.
   */
  readonly runs: string;

  /**
   The queue of held batches.
   */
  readonly waiting: string;

  /**
   The commits the queue of started batches is kept in, which a hold never writes.
   */
  readonly started: string;

  /**
   Throws the folder away when the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder with a runs folder, a queue of held batches and a checkout marker.

 @returns the folder, and what throws it away

 @example
 ```ts
 await using folder = await makeBriefsFolder();
 ```
 */
export async function makeBriefsFolder(): Promise<BriefsFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-a-file-of-briefs-',
  ),);
  /**
   The runs folder, its prompts and its batch lists live in.
   */
  const runs = join(
    path,
    'runs',
  );
  /**
   The queue of held batches.
   */
  const waiting = join(
    path,
    'waiting',
  );
  /**
   The folder a started batch's held file moves to.
   */
  const started = join(
    path,
    'started',
  );
  /* oxlint-disable eslint/no-await-in-loop -- three folders made in turn, so a failure names the one that failed. */
  for (const folder of [
    runs,
    waiting,
    started,
  ]) {
    await mkdir(
      folder,
      { recursive: true, },
    );
  }
  /* oxlint-enable eslint/no-await-in-loop */
  await mkdir(
    join(
      path,
      '.git',
    ),
    { recursive: true, },
  );
  return {
    path,
    runs,
    waiting,
    started,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Writes a file of briefs into a folder of the test's own.

 @param path - the file's path

 @param briefs - the briefs to write, of any shape

 @example
 ```ts
 await writeBriefsFile({ path: join(folder.path, 'briefs.json'), briefs: [one], });
 ```
 */
export async function writeBriefsFile({
  path,
  briefs,
}: {
  readonly path: string;
  readonly briefs: readonly unknown[];
}): Promise<void> {
  await writeFile(
    path,
    `${JSON.stringify(
      briefs,
      undefined,
      2
    )}\n`,
    'utf8',
  );
}
