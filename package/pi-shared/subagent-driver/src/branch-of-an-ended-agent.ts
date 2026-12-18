/**
 The branch an ended agent goes back to: the branch its worktree names in what `git worktree list` printed, or any branch whose
 name holds the agent's name from `git for-each-ref`.

 @module
 */

import type { RunCommand, } from './run-command.ts';
import { SendBackOfAnEndedAgentError, } from './send-back-of-an-ended-agent.ts';

/**
 Reads the branch one agent's worktree names in what `git worktree list` printed.

 @param shown - the command's standard output

 @param name - the run's full name

 @returns the branch, or nothing when no worktree of that name is listed

 @example
 ```ts
 const branch = branchInWorktreeList({ shown: '/repo/.claude/worktrees/pi-a abc123 [feat/a]\n', name: 'a' },);
 ```
 */
export function branchInWorktreeList({
  shown,
  name,
}: {
  readonly shown: string;
  readonly name: string;
},): { readonly branch?: string } {
  /**
   The path ending a worktree of this agent carries.
   */
  const marker = `/pi-${name}`;
  for (const line of shown.split(
    '\n',
  )) {
    /**
     Where the worktree's path is written.
     */
    const at = line.indexOf(marker,);
    if (at === (-1)) {
      continue;
    }
    /**
     The character after the worktree's path, which must be whitespace for this line to be that worktree's.
     */
    const after = line[at + marker.length] ?? '';
    if ((after !== ' ') && (after !== '\t')) {
      continue;
    }
    /**
     Where the branch's opening bracket is.
     */
    const open = line.indexOf(
      '[',
      at + marker.length,
    );
    /**
     Where the branch's closing bracket is.
     */
    const close = line.indexOf(
      ']',
      open + 1,
    );
    if ((open > at) && (close > (open + 1))) {
      return { branch: line.slice(
        open + 1,
        close,
      ), };
    }
  }
  return {};
}

/**
 Reads the branch a question about one agent's branch names in what `git for-each-ref` printed.

 @param shown - the command's standard output

 @param name - the run's full name

 @returns the branch whose name holds the run's name, or nothing when none does

 @example
 ```ts
 const branch = branchInRefs({ shown: 'main\nfeat/a\n', name: 'a' },);
 ```
 */
export function branchInRefs({
  shown,
  name,
}: {
  readonly shown: string;
  readonly name: string;
},): { readonly branch?: string } {
  for (const line of shown.split(
    '\n',
  )) {
    /**
     The branch, trimmed of the white space a line's end may carry.
     */
    const branch = line.trim();
    if ((branch !== '') && branch.includes(name,)) {
      return { branch, };
    }
  }
  return {};
}

/**
 Reads the branch one agent's worktree is on, falling back to any branch whose name holds the agent's name.

 @param checkoutFolder - the checkout the branches belong to

 @param name - the run's full name

 @param run - how one command is run

 @returns the branch

 @throws SendBackOfAnEndedAgentError when no branch names the agent

 @example
 ```ts
 const branch = await branchOfAnAgent({ checkoutFolder: '/repo', name: 'a', run: runCommandWithChildProcess },);
 ```
 */
export async function branchOfAnAgent({
  checkoutFolder,
  name,
  run,
}: {
  readonly checkoutFolder: string;
  readonly name: string;
  readonly run: RunCommand;
},): Promise<string> {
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
  if (listed.status === 0) {
    /**
     The branch the worktree line names.
     */
    const found = branchInWorktreeList({
      shown: listed.stdout,
      name,
    },);
    if (found.branch !== undefined) {
      return found.branch;
    }
  }
  /**
   What `git for-each-ref` printed.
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
  if (refs.status === 0) {
    /**
     The branch the refs list names.
     */
    const found = branchInRefs({
      shown: refs.stdout,
      name,
    },);
    if (found.branch !== undefined) {
      return found.branch;
    }
  }
  throw new SendBackOfAnEndedAgentError(
    `no worktree or branch of ${checkoutFolder} names ${name}, so there is no branch to send the agent back to.`,
  );
}
