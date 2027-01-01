/**
 The branch an ended agent goes back to: the branch its worktree names in what `git worktree list` printed, the branch its brief
 folder's `<name>.branch` record names, or any branch whose name holds the agent's name from `git for-each-ref`.

 @module
 */

import { branchFromBriefRecord, } from './brief-branch-of-an-ended-agent.ts';
import type { RunCommand, } from './run-command.ts';
import { SendBackOfAnEndedAgentError, } from './send-back-of-an-ended-agent.ts';
import { worktreeOfAnEndedAgent, } from './worktree-of-an-ended-agent.ts';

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
 Reads the branch one agent's worktree is on, then the branch its brief record names, then any branch whose name holds the
 agent's name.

 @param checkoutFolder - the checkout the branches belong to

 @param name - the run's full name

 @param run - how one command is run

 @param stateFolder - the state folder whose started and queue lists name the run's brief folder

 @param briefFile - the new brief's file, when the caller named one

 @returns the branch

 @throws SendBackOfAnEndedAgentError when no branch names the agent

 @example
 ```ts
 const branch = await branchOfAnAgent({ checkoutFolder: '/repo', name: 'a', run: runCommandWithChildProcess, stateFolder: '/state', },);
 ```
 */
export async function branchOfAnAgent({
  checkoutFolder,
  name,
  run,
  stateFolder,
  briefFile,
}: {
  readonly checkoutFolder: string;
  readonly name: string;
  readonly run: RunCommand;
  readonly stateFolder?: string;
  readonly briefFile?: string;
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
  if (stateFolder !== undefined) {
    /**
     The branch the brief folder's record names, when one does.
     */
    const recorded = await branchFromBriefRecord({
      stateFolder,
      name,
      ...((briefFile === undefined) ? {} : { briefFile, }),
    },);
    if (recorded.branch !== undefined) {
      /**
       The branches the checkout printed.
       */
      /**
       The text of the refs list.
       */
      const refsText = refs.stdout;
      /**
       The branches the checkout printed.
       */
      const refsLines = refsText.split('\n',);
      /**
       Whether the recorded branch exists, or the refs could not be read.
       */
      const branchListed = (refs.status !== 0)
        || refsLines.some(function isIt(line,) {
          return line.trim() === recorded.branch;
        },);
      if (branchListed) {
        return recorded.branch;
      }
    }
  }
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
  /**
   The worktree path the lookup asked `git worktree list` for.
   */
  const worktree = worktreeOfAnEndedAgent({
    checkoutFolder,
    name,
  },);
  throw new SendBackOfAnEndedAgentError(
    `no branch was found for ${name} in ${checkoutFolder}: looked for the worktree ${worktree} in git worktree list, for ${name}.branch in the brief folder named by the state folder's started.txt or queue.txt, and for a branch whose name holds ${name} in git for-each-ref; pass --branch=<branch> to name the branch.`,
  );
}
