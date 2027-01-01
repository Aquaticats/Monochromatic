/**
 The questions the landing asks Git: its branch, its unmerged paths, the merge of origin/main and the main checkout.

 @module
 */

import { run, } from "./land-a-branch-running-a-program.ts";

/**
 Runs one Git command that must succeed and answers its trimmed standard output.

 @param cwd - folder Git runs in

 @param args - arguments after `git`

 @param environment - the environment Git gets

 @returns what Git wrote to standard output, trimmed

 @throws Error when Git ends nonzero

 @example
 ```ts
 await gitLine({ cwd: '/r', args: ['rev-parse', 'HEAD'], environment: process.env });
 ```
 */
export async function gitLine({
  cwd,
  args,
  environment,
}: {
  readonly cwd: string;
  readonly args: readonly string[];
  readonly environment: NodeJS.ProcessEnv
},): Promise<string> {
  /**
   What Git answered.
   */
  const answer = await run({
    program: 'git',
    args,
    cwd,
    environment,
  },);
  if (answer.exitStatus !== 0) throw new Error(`git ${args.join(' ',)} failed: ${`${answer.stdout}${answer.stderr}`.trim()}`,);
  return answer.stdout
    .trim();
}

/**
 Lists the paths Git left unmerged in a folder.

 @param cwd - folder the merge ran in

 @param environment - the environment Git gets

 @returns the unmerged repository-relative paths

 @example
 ```ts
 await conflictedPaths({ cwd: '/r', environment: process.env });
 ```
 */
export async function conflictedPaths({
  cwd,
  environment,
}: {
  readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<readonly string[]> {
  /**
   What Git answered.
   */
  const answer = await run({
    program: 'git',
    args: [
      'diff',
      '--name-only',
      '--diff-filter=U',
    ],
    cwd,
    environment,
  },);
  if (answer.exitStatus !== 0) return [];
  return answer.stdout
    .split('\n',)
    .filter(function hasText(path: string,): boolean { return path !== ''; },);
}

/**
 Merges `origin/main` into the worktree's branch, refusing and naming the files when Git leaves a conflict.

 @param worktree - absolute path of the worktree

 @param branch - the checked-out branch's name

 @param environment - the environment Git gets

 @throws Error naming the conflicted files or the failure when the merge does not succeed

 @example
 ```ts
 await mergeOriginMain({ worktree: '/r', branch: 'feature', environment: process.env });
 ```
 */
export async function mergeOriginMain({
  worktree,
  branch,
  environment,
}: {
  readonly worktree: string;
  readonly branch: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<void> {
  /**
   What Git answered.
   */
  const answer = await run({
    program: 'git',
    args: [
      'merge',
      '--no-edit',
      '--message',
      `Merge main into ${branch}`,
      'origin/main',
    ],
    cwd: worktree,
    environment,
  },);
  if (answer.exitStatus === 0) return;
  /**
   Paths Git left unmerged.
   */
  const conflicts = await conflictedPaths({
    cwd: worktree,
    environment,
  },);
  if (conflicts.length > 0) throw new Error(`merge conflict in ${conflicts.join(', ',)}; the merge is left in ${worktree}`,);
  throw new Error(`merging origin/main into ${branch} failed: ${`${answer.stdout}${answer.stderr}`.trim()}`,);
}

/**
 Finds the main checkout of the repository a worktree belongs to.

 @param worktree - absolute path of the worktree

 @param environment - the environment Git gets

 @returns the first worktree Git lists, which is the main checkout

 @throws Error when Git lists no worktree

 @example
 ```ts
 await mainCheckoutOf({ worktree: '/r', environment: process.env });
 ```
 */
export async function mainCheckoutOf({
  worktree,
  environment,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<string> {
  /**
   Git's worktree listing.
   */
  const listing = await gitLine({
    cwd: worktree,
    args: [
      'worktree',
      'list',
      '--porcelain',
    ],
    environment,
  },);
  /**
   The listing's first line.
   */
  const first = listing.split('\n',)[0] ?? '';
  if (!first.startsWith('worktree ',)) throw new Error('cannot find the main checkout of this repository',);
  return first.slice('worktree '.length,);
}
