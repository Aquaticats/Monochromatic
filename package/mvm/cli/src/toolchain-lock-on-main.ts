/**
 Reading the lock file the repository's `main` branch holds, for an image bake.

 A bake's image outlives the checkout that started it: every checkout's creates
 boot the newest stored image. A checkout behind `main` would bake yesterday's
 releases into it, so a bake reads what `main` names when it runs.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { gitQueryOf, } from './backend/run-commit/commit-git-query.ts';
import { TOOLCHAIN_LOCK_FILE_NAME, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/toolchain-lock-read.ts';

/**
 Reads the text of the lock file as the local `main` branch holds it.

 The path is taken relative to the folder asked about, so a folder that only
 lies inside another repository does not answer with that repository's own lock.

 @param rl - logger told why Git could not be asked

 @param root - folder holding the checkout's lock file

 @returns `lockText` holding the lock on `main`; no `lockText` when the folder is
 in no repository, the repository has no `main` branch, `main` holds no lock
 there or no `git` can be started

 @example
 ```ts
 const { lockText } = await toolchainLockOnMain({ rl, root: '/work/monochromatic' });
 ```
 */
export async function toolchainLockOnMain({
  rl,
  root,
}: {
  readonly rl: { readonly info: (message: string,) => void; };
  readonly root: string;
},): Promise<{ readonly lockText?: string; }> {
  try {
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
    return (answer.status === 0) ? { lockText: answer.stdout, } : {};
  }
  catch (error: unknown) {
    rl.info(`asking Git for the lock on the branch main failed: ${caughtValueText(error,)}`,);
    return {};
  }
}
