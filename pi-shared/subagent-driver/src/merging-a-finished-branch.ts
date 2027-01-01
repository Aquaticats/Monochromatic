/**
 Merging one finished branch into `main` in the main checkout: whether main is free, the merge itself, its subject and body,
 and putting main back where it was when the merge fails.

 @module
 */

import { access, } from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import type { CommandOutput, } from './run-command.ts';
import {
  type GitRunner,
  WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
} from './worktree-of-a-run.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 What `git merge-tree` said about the branch against main.
 */
export type ConflictCheck = {
  /**
   The status `git merge-tree` exited with: zero when the merge is clean.
   */
  readonly status: number;

  /**
   The conflicted paths it named, when it found any.
   */
  readonly conflictLines: readonly string[];
};

/**
 Asks Git whether the branch merges cleanly into main, without changing anything.

 @param git - how git is asked, the main checkout and the branch to merge
 
 @param checkoutFolder - one of the fields the request names.
 
 @param branch - one of the fields the request names.

 @returns the check's status and the conflict lines it printed

 @example
 ```ts
 const check = await conflictCheckOf({ git, checkoutFolder: '/repo', branch: 'feat/x', });
 ```
 */
export async function conflictCheckOf({
  git,
  checkoutFolder,
  branch,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly branch: string;
},): Promise<ConflictCheck> {
  /**
   What `git merge-tree` printed.
   */
  const answered = await git({
    folder: checkoutFolder,
    words: [
      'merge-tree',
      '--write-tree',
      '--name-only',
      'main',
      branch,
    ],
  },);
  /**
   The conflicted paths below the tree line.
   */
  const conflictLines = answered.stdout
    .split('\n',)
    .slice(1,)
    .filter(function nonempty(line,) {
      return line.trim() !== '';
    },);
  return {
    status: answered.status,
    conflictLines,
  };
}

/**
 Says whether one commit is an ancestor of a branch, which is how this command reads "already on main".

 @param git - how git is asked, the main checkout and the commit or branch to look for
 
 @param checkoutFolder - one of the fields the request names.
 
 @param ancestor - one of the fields the request names.

 @returns whether `main` already holds it

 @example
 ```ts
 const landed = await isAlreadyOnMain({ git, checkoutFolder: '/repo', ancestor: 'feat/x', });
 ```
 */
export async function isAlreadyOnMain({
  git,
  checkoutFolder,
  ancestor,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly ancestor: string;
},): Promise<boolean> {
  /**
   What `git merge-base --is-ancestor` answered.
   */
  const answered = await git({
    folder: checkoutFolder,
    words: [
      'merge-base',
      '--is-ancestor',
      ancestor,
      'main',
    ],
  },);
  return answered.status === 0;
}

/**
 Says whether the main checkout is on `main` with no merge left open.

 @param git - how git is asked and the main checkout
 
 @param checkoutFolder - one of the fields the request names.

 @returns whether main is free for a merge

 @example
 ```ts
 const free = await mainIsFree({ git, checkoutFolder: '/repo', });
 ```
 */
export async function mainIsFree({
  git,
  checkoutFolder,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
},): Promise<boolean> {
  /**
   The branch the checkout has checked out.
   */
  const current = await git({
    folder: checkoutFolder,
    words: [
      'branch',
      '--show-current',
    ],
  },);
  if (current.stdout
    .trim()
    !== 'main') {
    return false;
  }
  try {
    await access(join(
      checkoutFolder,
      '.git',
      'MERGE_HEAD',
    ),);
    return false;
  }
  catch (error) {
    return errorCodeOf(error,) === MISSING_PATH_CODE;
  }
}

/**
 Reads the commit `main` points at.

 @param git - how git is asked and the main checkout
 
 @param checkoutFolder - one of the fields the request names.

 @returns the commit's hash, or empty text when git did not answer

 @example
 ```ts
 const before = await mainCommitOf({ git, checkoutFolder: '/repo', });
 ```
 */
export async function mainCommitOf({
  git,
  checkoutFolder,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
},): Promise<string> {
  /**
   What `git rev-parse main` printed.
   */
  const answered = await git({
    folder: checkoutFolder,
    words: [
      'rev-parse',
      'main',
    ],
  },);
  return answered.stdout
    .trim();
}

/**
 Merges the branch into main with the given subject and body as the merge commit's messages.

 @param git - how git is asked, the main checkout, the branch and the two messages
 
 @param checkoutFolder - one of the fields the request names.
 
 @param branch - one of the fields the request names.
 
 @param subject - one of the fields the request names.
 
 @param body - one of the fields the request names.

 @returns what git answered

 @example
 ```ts
 const merged = await mergeBranchIntoMain({ git, checkoutFolder: '/repo', branch: 'feat/x', subject: 's', body: 'b', });
 ```
 */
export async function mergeBranchIntoMain({
  git,
  checkoutFolder,
  branch,
  subject,
  body,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly branch: string;
  readonly subject: string;
  readonly body: string;
},): Promise<CommandOutput> {
  return await git({
    folder: checkoutFolder,
    words: [
      'merge',
      '--no-ff',
      '--message',
      subject,
      '--message',
      body,
      branch,
    ],
    timeoutMilliseconds: WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
  },);
}

/**
 Puts main back where it was after a merge that failed, taking back a merge the wrapper parked and aborting one Git left open.

 @param git - how git is asked, the main checkout and the branch the merge named
 
 @param checkoutFolder - one of the fields the request names.
 
 @param branch - one of the fields the request names.

 @example
 ```ts
 await undoFailedMerge({ git, checkoutFolder: '/repo', branch: 'feat/x', });
 ```
 */
export async function undoFailedMerge({
  git,
  checkoutFolder,
  branch,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly branch: string;
},): Promise<void> {
  await git({
    folder: checkoutFolder,
    words: [
      'monochromatic-git-policy-cli',
      'parked-merges',
      '--take-back',
      branch,
    ],
  },);
  try {
    await access(join(
      checkoutFolder,
      '.git',
      'MERGE_HEAD',
    ),);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return;
    }
    throw error;
  }
  await git({
    folder: checkoutFolder,
    words: [
      'merge',
      '--abort',
    ],
    timeoutMilliseconds: WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
  },);
}

/**
 Says whether the tree the index holds equals the commit's tree, and counts the status lines.

 @param git - how git is asked and the main checkout
 
 @param checkoutFolder - one of the fields the request names.

 @returns whether they match, and how many status lines the checkout has

 @example
 ```ts
 const checked = await treeEqualsHeadOf({ git, checkoutFolder: '/repo', });
 ```
 */
export async function treeEqualsHeadOf({
  git,
  checkoutFolder,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
},): Promise<{
  readonly treeEqualsIndex: boolean;
  readonly statusLines: number;
}> {
  /**
   What `git write-tree` printed.
   */
  const written = await git({
    folder: checkoutFolder,
    words: [
      'write-tree',
    ],
  },);
  /**
   What `git rev-parse HEAD^{tree}` printed.
   */
  const headTree = await git({
    folder: checkoutFolder,
    words: [
      'rev-parse',
      'HEAD^{tree}',
    ],
  },);
  /**
   What `git status --short` printed.
   */
  const status = await git({
    folder: checkoutFolder,
    words: [
      '--no-optional-locks',
      'status',
      '--short',
    ],
  },);
  /**
   The status lines that name a change.
   */
  const statusLines = status.stdout
    .split('\n',)
    .filter(function nonempty(line,) {
      return line !== '';
    },);
  return {
    treeEqualsIndex: written.stdout
      .trim()
      === headTree.stdout
        .trim(),
    statusLines: statusLines.length,
  };
}
