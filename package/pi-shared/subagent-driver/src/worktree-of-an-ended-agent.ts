/**
 The worktree an ended agent's branch is sent back in: if the worktree is gone while the branch exists, it is made here through
 Git before the launch unit starts, and a failure is reported as one refusal sentence.

 The add is waited for as long as the wrapper says it is working and is never killed: when the silence window passes the command
 stops waiting, says the add was left running, and leaves it to finish on its own. When the add has ended the worktree is judged
 by whether it stands registered on the branch, not by the add's exit status alone.

 @module
 */

import {
  join,
} from 'node:path';
import { quietWindowsOf, } from './quiet-windows-of-the-git-wrapper.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';
import { SendBackOfAnEndedAgentError, } from './send-back-of-an-ended-agent.ts';

/**
 The folder under the checkout that holds every worktree of the repository.
 */
const WORKTREES_FOLDER = '.claude/worktrees';

/**
 The prefix every run's worktree folder carries.
 */
const RUN_WORKTREE_PREFIX = 'pi-';

/**
 How many trailing characters of a Git refusal the one line keeps.
 */
const REFUSAL_CHARACTERS = 260;

/**
 The worktree folder an ended agent's branch works in.

 @param checkoutFolder - the checkout the worktree belongs to

 @param name - the run's full name

 @returns the worktree's path

 @example
 ```ts
 const worktree = worktreeOfAnEndedAgent({ checkoutFolder: '/repo', name: 'a', });
 ```
 */
export function worktreeOfAnEndedAgent({
  checkoutFolder,
  name,
}: {
  readonly checkoutFolder: string;
  readonly name: string;
}): string {
  return join(
    checkoutFolder,
    ...WORKTREES_FOLDER.split('/',),
    `${RUN_WORKTREE_PREFIX}${name}`,
  );
}

/**
 Says whether a worktree list names one worktree path.

 @param shown - what `git worktree list` printed

 @param worktree - the worktree's path

 @returns whether a line names that path

 @example
 ```ts
 const listed = worktreeIsListed({ shown: '/repo/.claude/worktrees/pi-a abc123 [fix/a]\\n', worktree: '/repo/.claude/worktrees/pi-a', });
 ```
 */
function worktreeIsListed({
  shown,
  worktree,
}: {
  readonly shown: string;
  readonly worktree: string;
}): boolean {
  return shown.split('\n',)
    .some(function namesIt(line,) {
      /**
       The line with its surrounding white space removed.
       */
      const trimmed = line.trim();
      return (trimmed === worktree)
        || trimmed.startsWith(`${worktree} `)
        || trimmed.startsWith(`${worktree}\t`);
    },);
}

/**
 Says whether a worktree list names one worktree path standing on one branch.

 @param shown - what `git worktree list` printed

 @param worktree - the worktree's path

 @param branch - the branch the worktree should stand on

 @returns whether a line names that path on that branch

 @example
 ```ts
 const listed = worktreeIsListedOnBranch({ shown: '/repo/.claude/worktrees/pi-a abc123 [fix/a]\\n', worktree: '/repo/.claude/worktrees/pi-a', branch: 'fix/a', });
 ```
 */
function worktreeIsListedOnBranch({
  shown,
  worktree,
  branch,
}: {
  readonly shown: string;
  readonly worktree: string;
  readonly branch: string;
}): boolean {
  return shown.split('\n',)
    .some(function namesIt(line,) {
      /**
       The line with its surrounding white space removed.
       */
      const trimmed = line.trim();
      return trimmed.startsWith(`${worktree} `)
        && trimmed.endsWith(`[${branch}]`);
    },);
}

/**
 Reads whether a branch exists in the checkout's refs.

 @param refs - what `git for-each-ref` printed for refs/heads

 @param branch - the branch to look for

 @returns whether an exact branch line names it

 @example
 ```ts
 const exists = branchIsInRefs({ refs: 'main\\nfix/a\\n', branch: 'fix/a', });
 ```
 */
function branchIsInRefs({
  refs,
  branch,
}: {
  readonly refs: string;
  readonly branch: string;
}): boolean {
  return refs.split('\n',)
    .some(function namesIt(line,) {
      return line.trim() === branch;
    },);
}

/**
 Makes the worktree of an ended agent's branch when the branch exists and the worktree is gone.

 @param checkoutFolder - the checkout the branch and worktree belong to

 @param name - the run's full name

 @param branch - the branch the ended agent works on

 @param git - how one git question is asked, with the wrapper's quiet windows for the add

 @throws SendBackOfAnEndedAgentError when the add was left running, or the worktree is not registered on the branch after it

 @example
 ```ts
 await ensureWorktreeOfAnEndedAgent({ checkoutFolder: '/repo', name: 'a', branch: 'fix/a', git, });
 ```
 */
export async function ensureWorktreeOfAnEndedAgent({
  checkoutFolder,
  name,
  branch,
  git,
}: {
  readonly checkoutFolder: string;
  readonly name: string;
  readonly branch: string;
  readonly git: GitRunner;
}): Promise<void> {
  /**
   The worktree folder this run uses.
   */
  const worktree = worktreeOfAnEndedAgent({
    checkoutFolder,
    name,
  },);
  /**
   What `git worktree list` printed.
   */
  const listed = await git({
    folder: checkoutFolder,
    words: [
      'worktree',
      'list',
    ],
  },);
  if ((listed.status === 0) && worktreeIsListed({
    shown: listed.stdout,
    worktree,
  },)) {
    return;
  }
  /**
   What the checkout's branches printed.
   */
  const refs = await git({
    folder: checkoutFolder,
    words: [
      'for-each-ref',
      '--format=%(refname:short)',
      'refs/heads',
    ],
  },);
  if (refs.status !== 0) {
    return;
  }
  if (!branchIsInRefs({
    refs: refs.stdout,
    branch,
  },)) {
    return;
  }
  /**
   What `git worktree add` answered, judged by the wrapper's progress and never by a clock.
   */
  const added = await git({
    folder: checkoutFolder,
    words: [
      'worktree',
      'add',
      worktree,
      branch,
    ],
    silenceWindows: quietWindowsOf({ environment: process.env, },),
  },);
  if (added.leftRunning === true) {
    throw new SendBackOfAnEndedAgentError(
      `the worktree add for ${worktree} was left running: ${added.problem
        ?? added.stderr
          .trim()}`,
    );
  }
  /**
   What `git worktree list` printed after the add ended.
   */
  const after = await git({
    folder: checkoutFolder,
    words: [
      'worktree',
      'list',
    ],
  },);
  if ((after.status === 0) && worktreeIsListedOnBranch({
    shown: after.stdout,
    worktree,
    branch,
  },)) {
    return;
  }
  /**
   The refusal as one line.
   */
  const refusal = ((added.status === 0)
    ? `git worktree add ended 0 but git worktree list does not show ${worktree} on ${branch}`
    : `${added.stdout}${added.stderr}${(added.problem === undefined) ? '' : `\n${added.problem}`}`).trim()
    .split('\n',)
    .join(' | ')
    .slice(-REFUSAL_CHARACTERS,);
  throw new SendBackOfAnEndedAgentError(
    `the branch ${branch} exists but its worktree ${worktree} could not be made: ${refusal}`,
  );
}
