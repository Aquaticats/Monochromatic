/**
 Deletes a landed branch at the origin, where every branch that stays costs each fetch of all branches time.

 On 2027-01-01 the origin held 657 branches, 610 of them wholly on `main`, and 130 to 220 came on top each day.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';

import { gitLine, } from './land-a-branch-questions-to-git.ts';
import { run, } from './land-a-branch-running-a-program.ts';

/**
 How long the origin may take to show the commit that landed. The Git wrapper pushes each commit by itself a little
 later; a branch deleted before that push would come back with it.
 */
const BRANCH_PUSH_WAIT_SECONDS = 120;

/**
 How long between one look at the branch at the origin and the next.
 */
const BRANCH_LOOK_MILLISECONDS = 1_000;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The commit a branch stands on at the origin.

 @param worktree - absolute path of the worktree holding the branch

 @param branch - the branch's name

 @param environment - the environment Git gets

 @returns the commit, or an empty string when the origin has no such branch

 @throws Error when the origin cannot be asked

 @example
 ```ts
 await commitAtTheOriginOf({ worktree: '/r', branch: 'feature', environment: process.env });
 ```
 */
async function commitAtTheOriginOf({
  worktree,
  branch,
  environment,
}: {
  readonly worktree: string;
  readonly branch: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<string> {
  /**
   The line `git ls-remote` prints for the branch: its commit, a tab and its full name.
   */
  const line = await gitLine({
    cwd: worktree,
    args: [
      'ls-remote',
      'origin',
      `refs/heads/${branch}`,
    ],
    environment,
  },);
  return line.split('\t',)[0] ?? '';
}

/**
 Deletes the branch of a worktree at the origin after it landed, and only while the origin still stands on the commit
 that landed. Somebody who pushed further keeps the branch, and a later push makes a deleted one anew. The worktree and
 its local branch stay as they are.

 The landing is done when this runs, so nothing here makes it fail: a branch that stays is reported and no more.

 @param worktree - absolute path of the worktree holding the landed branch

 @param environment - the environment Git gets

 @param report - receives one line when the branch stays at the origin

 @param deadlineSeconds - how long the origin may take to show the landed commit

 @example
 ```ts
 await deleteTheLandedBranchAtTheOrigin({ worktree: '/r', environment: process.env, report: console.log });
 ```
 */
export async function deleteTheLandedBranchAtTheOrigin({
  worktree,
  environment,
  report,
  deadlineSeconds = BRANCH_PUSH_WAIT_SECONDS,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly report: (line: string,) => void;
  readonly deadlineSeconds?: number
},): Promise<void> {
  try {
    /**
     The branch the worktree is on.
     */
    const branch = await gitLine({
      cwd: worktree,
      args: [
        'rev-parse',
        '--abbrev-ref',
        'HEAD',
      ],
      environment,
    },);
    /**
     The commit the worktree stands on.
     */
    const head = await gitLine({
      cwd: worktree,
      args: [
        'rev-parse',
        'HEAD',
      ],
      environment,
    },);
    /**
     Whether that commit is on `main`, which it is not when somebody committed after the landing.
     */
    const landed = await run({
      program: 'git',
      args: [
        'merge-base',
        '--is-ancestor',
        head,
        'origin/main',
      ],
      cwd: worktree,
      environment,
    },);
    if (landed.exitStatus !== 0) {
      report(`${branch} stays at the origin: it has commits that did not land`,);
      return;
    }
    /**
     The instant after which the branch is left alone.
     */
    const deadline = Date.now() + (deadlineSeconds * MILLISECONDS_PER_SECOND);
    /**
     The commit the origin has for the branch now.
     */
    let atOrigin = await commitAtTheOriginOf({
      worktree,
      branch,
      environment,
    },);
    while ((atOrigin !== '')
      && (atOrigin !== head)
      && (Date.now() < deadline)) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the wait between two looks is the point of the loop.
      await wait(BRANCH_LOOK_MILLISECONDS,);
      // oxlint-disable-next-line eslint/no-await-in-loop -- each look follows the wait before it.
      atOrigin = await commitAtTheOriginOf({
        worktree,
        branch,
        environment,
      },);
    }
    if (atOrigin === '') return;
    if (atOrigin !== head) {
      report(`${branch} stays at the origin: it stands on ${atOrigin}, not on the commit that landed`,);
      return;
    }
    /**
     What deleting answered. The origin refuses when the branch moved since the look.
     */
    const deleted = await run({
      program: 'git',
      args: [
        'push',
        `--force-with-lease=refs/heads/${branch}:${head}`,
        'origin',
        `:refs/heads/${branch}`,
      ],
      cwd: worktree,
      environment,
    },);
    if (deleted.exitStatus !== 0) report(`${branch} stays at the origin: ${`${deleted.stdout}${deleted.stderr}`.trim()}`,);
  }
  catch (error) {
    report(`the branch stays at the origin: ${String(error,)}`,);
  }
}
