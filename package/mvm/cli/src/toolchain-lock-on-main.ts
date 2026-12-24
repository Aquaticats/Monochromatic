/**
 Reading the lock file the repository's `main` branch holds, for an image bake.

 A bake's image outlives the checkout that started it: every checkout's creates
 boot the newest stored image. A checkout behind `main` would bake yesterday's
 releases into it, so a bake reads what `main` names when it runs.

 @module
 */

import { gitQueryOf, } from './backend/run-commit/commit-git-query.ts';
import { TOOLCHAIN_LOCK_FILE_NAME, } from './backend/run-commit/toolchain-lock-read.ts';

/**
 Reads the text of the lock file as the local `main` branch holds it.

 The path is taken relative to the folder asked about, so a folder that only
 lies inside another repository does not answer with that repository's own lock.

 @param root - folder holding the checkout's lock file

 @returns the lock's text on `main`, or `undefined` when the folder is in no
 repository, the repository has no `main` branch or `main` holds no lock there

 @throws Error when no `git` can be started

 @example
 ```ts
 const lockText = await toolchainLockOnMain({ root: '/work/monochromatic' });
 ```
 */
export async function toolchainLockOnMain({ root, }: { readonly root: string; },): Promise<string | undefined> {
  /**
   What Git answered when asked for the file on the branch.
   */
  const answer = await gitQueryOf({
    args: [
      'show',
      `refs/heads/main:./${TOOLCHAIN_LOCK_FILE_NAME}`,
    ],
    root,
  },);
  return (answer.status === 0) ? answer.stdout : undefined;
}
