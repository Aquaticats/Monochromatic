/**
 Waits for origin/main to hold the head of the landed branch and answers the merge commit that brought it.

 @module
 */

import { setTimeout as wait, } from "node:timers/promises";

import { run, } from "./land-a-branch-running-a-program.ts";

/**
 How long between one look for the merge on `origin/main` and the next.
 */
const ORIGIN_POLL_MILLISECONDS = 1_000;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Waits, bounded, until `origin/main` holds the head of the landed branch, and answers the merge commit that brought
 it.

 @param mainCheckout - absolute path of the main checkout

 @param branchHead - the head of the branch the merge brought

 @param environment - the environment Git gets

 @param deadlineSeconds - how long the wait may last

 @returns the merge commit on `origin/main` that holds the branch head, or the branch head on a fast-forward

 @throws Error when the deadline passes before `origin/main` holds the branch head

 @example
 ```ts
 await waitUntilOriginHolds({ mainCheckout: '/r', branchHead, environment: process.env, deadlineSeconds: 300 });
 ```
 */
export async function waitUntilOriginHolds({
  mainCheckout,
  branchHead,
  environment,
  deadlineSeconds,
}: {
  readonly mainCheckout: string;
  readonly branchHead: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly deadlineSeconds: number
},): Promise<string> {
  /**
   The instant after which the origin is given up on.
   */
  const deadline = Date.now() + (deadlineSeconds * MILLISECONDS_PER_SECOND);
  while (Date.now() <= deadline) {
    /**
     What fetching the origin answered.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each fetch follows the previous look and its wait.
    const fetched = await run({
      program: 'git',
      args: [
        'fetch',
        '--quiet',
        'origin',
        'main',
      ],
      cwd: mainCheckout,
      environment,
    },);
    if (fetched.exitStatus === 0) {
      /**
       Whether `origin/main` already contains the branch head.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- each ancestry question follows the fetch before it.
      const contains = await run({
        program: 'git',
        args: [
          'merge-base',
          '--is-ancestor',
          branchHead,
          'origin/main',
        ],
        cwd: mainCheckout,
        environment,
      },);
      if (contains.exitStatus === 0) {
        /**
         Commits on the ancestry path from the branch head to `origin/main`, oldest first.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- asking which commit brought the branch follows the ancestry check.
        const brought = await run({
          program: 'git',
          args: [
            'rev-list',
            '--ancestry-path',
            '--reverse',
            `${branchHead}..origin/main`,
          ],
          cwd: mainCheckout,
          environment,
        },);
        /**
         The merge commit that brought the branch head, absent on a fast-forward.
         */
        const first = brought.stdout
          .trim()
          .split('\n',)[0]
          ?? '';
        return first === '' ? branchHead : first;
      }
    }
    /**
     What is left of the deadline.
     */
    const remaining = deadline - Date.now();
    if (remaining <= 0) break;
    // oxlint-disable-next-line eslint/no-await-in-loop -- the wait between two fetches is the point of the loop.
    await wait(Math.min(
      ORIGIN_POLL_MILLISECONDS,
      remaining,
    ),);
  }
  throw new Error(`origin/main did not hold ${branchHead} within ${String(deadlineSeconds,)} seconds`,);
}
