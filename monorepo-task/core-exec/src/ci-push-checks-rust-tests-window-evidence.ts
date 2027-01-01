/**
 Where a window test that failed leaves what a person needs to see why, and how the Rust tests check keeps a red crate's
 part and removes a green one's.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  mkdir,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region The folders

/**
 Where a window test that failed leaves what a person needs to see why, from the checkout root. The job uploads this
 folder of a red run.
 */
export const WINDOW_EVIDENCE_FOLDER = 'target/window-test-evidence';

/**
 Where the tests themselves write their program's log and a picture of its window, one folder for each test that failed.
 The starting library (`package/nested-wayland-session/starting-a-program-in-a-test-rust`) and the boundary tests name
 the same place. A green crate's leftovers, such as those of a test that expects a failure, are removed.
 */
export const WINDOW_EVIDENCE_OF_TESTS_FOLDER: string = `${WINDOW_EVIDENCE_FOLDER}/from-the-tests`;

//endregion The folders

//region Keeping and removing

/**
 Keeps what one red window test printed and left.
 */
export type CrateWindowKeeper = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly output: string;
},) => Promise<void>;

/**
 Removes what the tests of a green window test left.
 */
export type CrateWindowCleaner = (request: { readonly cwd: string; },) => Promise<void>;

/**
 Removes what tests left in their evidence folder.

 @param cwd - the checkout root

 @example
 ```ts
 await clearTestEvidence({ cwd: process.cwd() });
 ```
 */
export async function clearTestEvidence({ cwd, }: { readonly cwd: string; },): Promise<void> {
  await rm(
    join(
      cwd,
      WINDOW_EVIDENCE_OF_TESTS_FOLDER,
    ),
    {
      force: true,
      recursive: true,
    },
  );
}

/**
 Keeps the output of a red window test, and what its tests left, in a folder of the crate's own, so the artifact of a red
 run names them.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param output - everything the task printed

 @example
 ```ts
 await keepWindowEvidence({ folder: 'package/system-monitor/app', cwd: process.cwd(), output: 'log' });
 ```
 */
export async function keepWindowEvidence({
  folder,
  cwd,
  output,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly output: string;
},): Promise<void> {
  /**
   The folder of this crate's evidence, one flat name for each crate.
   */
  const evidence = join(
    cwd,
    WINDOW_EVIDENCE_FOLDER,
    folder.replaceAll(
      '/',
      '_',
    ),
  );
  await mkdir(
    evidence,
    { recursive: true, },
  );
  await writeFile(
    join(
      evidence,
      'task-output.log',
    ),
    output,
  );
  try {
    await rename(
      join(
        cwd,
        WINDOW_EVIDENCE_OF_TESTS_FOLDER,
      ),
      join(
        evidence,
        'from-the-tests',
      ),
    );
  }
  catch (error) {
    // A test that failed before its session had a folder, or a build that failed, leaves nothing to move.
    if (!(Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))) throw error;
  }
}

//endregion Keeping and removing
