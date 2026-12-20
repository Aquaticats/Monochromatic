/**
 The fresh detached worktree a landing's after-merge checks run in: a worktree at the merged commit, made under the checkout's
 `.claude/worktrees/` place and removed once the checks end, so another writer's uncommitted files in the main checkout decide
 none of their verdicts. Before removal the disposer ends the file-enforcer server a check may have left holding the worktree.

 @module
 */

import {
  randomUUID,
} from 'node:crypto';
import {
  mkdir,
  rm,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type Report,
  timedLineOf,
} from './landing-report.ts';
import { quietWindowsOf, } from './quiet-windows-of-the-git-wrapper.ts';
import {
  CHECKS_WORKTREE_PREFIX,
  recordChecksWorktreeLeft,
} from './a-record-of-a-checks-worktree-left.ts';
import { waitForFileEnforcerServersToEnd, } from './the-file-enforcer-servers-of-a-worktree.ts';
import {
  type GitRunner,
  WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
} from './worktree-of-a-run.ts';

/**
 The folder under the checkout that holds every worktree of the repository.
 */
const WORKTREES_FOLDER = '.claude/worktrees';

/**
 The worktree a landing's checks were to run in could not be made.

 The branch is already merged when this is thrown, so the refusal names the worktree operation rather than the merge.
 */
export class ChecksWorktreeError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ChecksWorktreeError';
}

/**
 The fresh worktree one landing's checks run in, disposed after the checks.
 */
export type ChecksWorktree = {
  /**
   The folder holding the detached worktree of the merged commit.
   */
  readonly folder: string;

  /**
   What the wrapper printed for the worktree add, which names any relink record it queued.
   */
  readonly addedOutput: string;

  /**
   Removes the worktree and its registration, whether the checks passed, failed or threw.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a fresh detached worktree of the merged commit, whose disposal removes it.

 @param git - how git is asked, the main checkout and the commit to check out
 
 @param checkoutFolder - one of the fields the request names.
 
 @param commit - one of the fields the request names.
 
 @param report - where a cleanup that could not finish is named

 @returns the worktree, what the add printed, and its disposer

 @throws ChecksWorktreeError when git could not make the detached worktree

 @example
 ```ts
 await using worktree = await makeChecksWorktreeOfTheMergedCommit({ git, checkoutFolder: '/repo', commit: 'abc123', report, });
 ```
 */
export async function makeChecksWorktreeOfTheMergedCommit({
  git,
  checkoutFolder,
  commit,
  report,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly commit: string;
  readonly report: Report;
},): Promise<ChecksWorktree> {
  /**
   The unique worktree folder this call owns.
   */
  const worktree = join(
    checkoutFolder,
    ...WORKTREES_FOLDER.split('/',),
    `${CHECKS_WORKTREE_PREFIX}${String(process.pid,)}-${randomUUID()}`,
  );
  await mkdir(
    dirname(worktree,),
    { recursive: true, },
  );
  /**
   What `git worktree add --detach` answered.
   */
  const added = await git({
    folder: checkoutFolder,
    words: [
      'worktree',
      'add',
      '--detach',
      worktree,
      commit,
    ],
    silenceWindows: quietWindowsOf({ environment: process.env, },),
  },);
  if (added.status !== 0) {
    throw new ChecksWorktreeError(
      `git worktree add could not make the worktree ${worktree} at ${commit} to run the checks in: ${added.stderr
        .trim()}`,
    );
  }
  return {
    folder: worktree,
    addedOutput: `${added.stdout}${added.stderr}`,
    async [Symbol.asyncDispose](): Promise<void> {
      try {
        await waitForFileEnforcerServersToEnd({ worktree, },);
      }
      catch (error) {
        report(`${timedLineOf({ line: `checks worktree server could not be ended: ${caughtValueText(error,)}`, },)}\n`,);
      }
      /**
       What `git worktree remove --force` answered.
       */
      const removed = await git({
        folder: checkoutFolder,
        words: [
          'worktree',
          'remove',
          '--force',
          worktree,
        ],
        timeoutMilliseconds: WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
      },);
      if (removed.status === 0) {
        return;
      }
      try {
        // The checks may leave ignored or untracked build output in this worktree of our own; removing its folder and pruning
        // the registration keeps a later worktree add or list from seeing the folder this run made.
        await rm(
          worktree,
          {
            recursive: true,
            force: true,
          },
        );
        await git({
          folder: checkoutFolder,
          words: [
            'worktree',
            'prune',
          ],
        },);
      }
      catch (error) {
        report(`${timedLineOf({ line: `checks worktree could not be removed: ${caughtValueText(error,)}`, },)}\n`,);
        try {
          await recordChecksWorktreeLeft({
            checkoutFolder,
            worktree,
          },);
        }
        catch (recordError) {
          report(`${timedLineOf({ line: `checks worktree record could not be written: ${caughtValueText(recordError,)}`, },)}\n`,);
        }
      }
    },
  };
}
