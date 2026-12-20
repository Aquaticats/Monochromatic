/**
 The worktree an ended agent's branch is sent back in: if the worktree is gone while the branch exists, it is made here through
 Git before the launch unit starts, and a failure is reported as one refusal sentence.

 @module
 */

import {
  join,
} from 'node:path';
import type { RunCommand, } from './run-command.ts';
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

 @param run - how one command is run

 @throws SendBackOfAnEndedAgentError when Git refuses to make the worktree

 @example
 ```ts
 await ensureWorktreeOfAnEndedAgent({ checkoutFolder: '/repo', name: 'a', branch: 'fix/a', run: runCommandWithChildProcess, });
 ```
 */
export async function ensureWorktreeOfAnEndedAgent({
  checkoutFolder,
  name,
  branch,
  run,
}: {
  readonly checkoutFolder: string;
  readonly name: string;
  readonly branch: string;
  readonly run: RunCommand;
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
  const listed = await run({
    command: 'git',
    words: [
      '-C',
      checkoutFolder,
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
  const refs = await run({
    command: 'git',
    words: [
      '-C',
      checkoutFolder,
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
   What `git worktree add` answered.
   */
  const added = await run({
    command: 'git',
    words: [
      '-C',
      checkoutFolder,
      'worktree',
      'add',
      worktree,
      branch,
    ],
  },);
  if (added.status !== 0) {
    /**
     The refusal as one line.
     */
    const refusal = `${added.stdout}${added.stderr}`.trim()
      .split('\n',)
      .join(' | ')
      .slice(-REFUSAL_CHARACTERS,);
    throw new SendBackOfAnEndedAgentError(
      `the branch ${branch} exists but its worktree ${worktree} could not be made: ${refusal}`,
    );
  }
}
