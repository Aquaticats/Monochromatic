/**
 The worktree a wrapper branch check runs in: the branch's standing worktree, or one made under the main checkout and
 removed when the check ends, and the one git command every step of the check runs through.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  access,
  mkdir,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  gitDeadlineMilliseconds,
  isMissingPathError,
} from './native-gate-paths.ts';
import {
  type GateCommandOutcome,
  runGateCommand,
} from './native-gate-run.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 How many characters of a failed command's output one line keeps.
 */
const COMMAND_TAIL_WIDTH = 200;

/**
 How many characters of a failed worktree add's error the refusal keeps.
 */
const WORKTREE_ADD_ERROR_WIDTH = 400;

/**
 How many characters of the branch's last name part a made worktree's folder keeps.
 */
const WORKTREE_BRANCH_NAME_WIDTH = 60;

/**
 The environment a command of the check runs with, which a test hands its fixture's own.
 */
export type BranchEnvironment = NodeJS.ProcessEnv;

/**
 The symbol one worktree block without a `worktree` line answers with.
 */
export const NO_WORKTREE_PATH: unique symbol = Symbol('Block of git worktree list names none: path field missing',);

/**
 The symbol `standingWorktreeOf` answers with when no worktree checks the branch out.
 */
export const NO_STANDING_WORKTREE: unique symbol = Symbol('Standing worktree absent: no block checks out this branch',);

/**
 One git command in one folder, under the gate's own git deadline.

 @param root - the folder the command runs in

 @param args - the git words after the program's name

 @param environment - the environment the command runs with

 @returns the command's status and both streams

 @example
 ```ts
 const listed = await gitOf({ root: '/work', args: ['status', '--short',], environment: process.env, });
 ```
 */
export async function gitOf({
  root,
  args,
  environment,
}: {
  readonly root: string;
  readonly args: readonly string[];
  readonly environment: BranchEnvironment;
},): Promise<GateCommandOutcome> {
  return await runGateCommand({
    program: 'git',
    args,
    deadlineMilliseconds: gitDeadlineMilliseconds,
    environment,
    workingDirectory: root,
  },);
}

/**
 The worktree blocks `git worktree list --porcelain` printed, in its own order.

 @param text - the command's whole output

 @returns each block's lines, the main checkout's first

 @example
 ```ts
 worktreeBlocksOf({ text: 'worktree /w\nHEAD abc\n\nworktree /v\n', }); // [['worktree /w', 'HEAD abc'], ['worktree /v']]
 ```
 */
export function worktreeBlocksOf({ text, }: { readonly text: string; },): readonly (readonly string[])[] {
  return text.split('\n\n',)
    .map(function linesOf(block: string,): readonly string[] {
      return block.split('\n',)
        .filter(function hasText(line: string,): boolean {
          return line.length > 0;
        },);
    },)
    .filter(function hasLines(lines: readonly string[],): boolean {
      return lines.length > 0;
    },);
}

/**
 The path in one worktree block's `worktree` line.

 @param lines - one block's lines

 @returns the path, or `NO_WORKTREE_PATH` when the block names none
 */
function worktreePathOf({ lines, }: { readonly lines: readonly string[]; },): string | typeof NO_WORKTREE_PATH {
  /**
   The worktree line of the block.
   */
  const line = lines.find(function isWorktreeLine(entry: string,): boolean {
    return entry.startsWith('worktree ',);
  },);
  if (line === undefined)
    return NO_WORKTREE_PATH;
  return line.slice('worktree '.length,);
}

/**
 The main checkout of the repository a folder belongs to.

 @param root - a folder inside one checkout or worktree of the repository

 @param environment - the environment git runs with

 @returns the main checkout's path, which `git worktree list --porcelain` prints first

 @throws RentedMachineError when git cannot list the worktrees or prints none

 @example
 ```ts
 const main = await mainCheckoutOf({ root: '/repo/.claude/worktrees/topic', environment: process.env, });
 ```
 */
export async function mainCheckoutOf({
  root,
  environment,
}: {
  readonly root: string;
  readonly environment: BranchEnvironment;
},): Promise<string> {
  /**
   What `git worktree list --porcelain` printed.
   */
  const answer = await gitOf({
    root,
    args: [
      'worktree',
      'list',
      '--porcelain',
    ],
    environment,
  },);
  if (answer.status !== 0) {
    /**
     The last part of the failed command's output.
     */
    const tail = (answer.stderr || answer.stdout).trim()
      .slice(-COMMAND_TAIL_WIDTH,);
    throw new RentedMachineError(`git worktree list --porcelain failed at '${root}': ${tail}`,);
  }
  /**
   The first worktree block's path.
   */
  const [first,] = worktreeBlocksOf({ text: answer.stdout, },);
  if (first === undefined)
    throw new RentedMachineError(`git worktree list --porcelain at '${root}' named no worktree`,);
  /**
   The main checkout's path.
   */
  const path = worktreePathOf({ lines: first, },);
  if ((typeof path) === 'symbol')
    throw new RentedMachineError(`git worktree list --porcelain at '${root}' named no worktree path`,);
  return path;
}

/**
 The worktree that has one branch checked out, if any.

 @param repositoryRoot - the main checkout the worktree list is read from

 @param branch - the branch's full name

 @param environment - the environment git runs with

 @returns the standing worktree's path, or `NO_STANDING_WORKTREE` when no worktree checks that branch out

 @throws RentedMachineError when git cannot list the worktrees

 @example
 ```ts
 const standing = await standingWorktreeOf({ repositoryRoot: '/repo', branch: 'fix/topic', environment: process.env, });
 ```
 */
export async function standingWorktreeOf({
  repositoryRoot,
  branch,
  environment,
}: {
  readonly repositoryRoot: string;
  readonly branch: string;
  readonly environment: BranchEnvironment;
},): Promise<string | typeof NO_STANDING_WORKTREE> {
  /**
   What `git worktree list --porcelain` printed.
   */
  const answer = await gitOf({
    root: repositoryRoot,
    args: [
      'worktree',
      'list',
      '--porcelain',
    ],
    environment,
  },);
  if (answer.status !== 0) {
    /**
     The last part of the failed command's output.
     */
    const tail = (answer.stderr || answer.stdout).trim()
      .slice(-COMMAND_TAIL_WIDTH,);
    throw new RentedMachineError(`git worktree list --porcelain failed at '${repositoryRoot}': ${tail}`,);
  }
  /**
   The branch line of one block.
   */
  const branchLine = `branch refs/heads/${branch}`;
  /**
   The block that has the branch checked out.
   */
  const block = worktreeBlocksOf({ text: answer.stdout, },)
    .find(function holdsTheBranch(lines: readonly string[],): boolean {
      return lines.includes(branchLine,);
    },);
  if (block === undefined)
    return NO_STANDING_WORKTREE;
  /**
   The standing block's path.
   */
  const path = worktreePathOf({ lines: block, },);
  return path === NO_WORKTREE_PATH ? NO_STANDING_WORKTREE : path;
}

/**
 The worktree a branch check runs in: the branch's standing worktree, or one made under the main checkout.

 A standing worktree whose `.git` is gone is refused, because a half-removed worktree still appears in the listing and
 cannot run the branch's commands.

 @param repositoryRoot - the main checkout the branch's worktree is found or made under

 @param branch - the branch's full name

 @param environment - the environment git runs with

 @param print - where the worktree add's own line goes

 @returns the worktree's path, and the path of the worktree this call made when it made one

 @throws RentedMachineError when a standing worktree is half removed or the add fails

 @example
 ```ts
 const found = await ensureWorktreeForBranch({ repositoryRoot: '/repo', branch: 'fix/topic', environment: process.env, print: console.log, });
 ```
 */
export async function ensureWorktreeForBranch({
  repositoryRoot,
  branch,
  environment,
  print,
}: {
  readonly repositoryRoot: string;
  readonly branch: string;
  readonly environment: BranchEnvironment;
  readonly print: (line: string,) => void;
},): Promise<{
  readonly worktree: string;
  readonly madeWorktree?: string;
}> {
  /**
   The worktree the branch already has checked out, absent when none does.
   */
  const standing = await standingWorktreeOf({
    repositoryRoot,
    branch,
    environment,
  },);
  if ((typeof standing) !== 'symbol') {
    /**
     Whether the standing worktree still has its `.git` entry.
     */
    let hasGit = true;
    try {
      await access(join(
        standing,
        '.git',
      ),);
    }
    catch (error) {
      if (isMissingPathError({ error, },))
        hasGit = false;
      else
        throw error;
    }
    if (!hasGit)
      throw new RentedMachineError('the worktree is half removed',);
    return { worktree: standing, };
  }
  /**
   The branch's last name part, which the made worktree's folder carries.
   */
  const lastPart = branch.split('/',)
    .at(-1,)
    ?.slice(
    0,
    WORKTREE_BRANCH_NAME_WIDTH,
    )
    ?? '';
  /**
   The folder the made worktree stands in, under the main checkout's own worktrees folder.
   */
  const made = join(
    repositoryRoot,
    '.claude',
    'worktrees',
    `checked-at-beam-${lastPart}`,
  );
  await mkdir(
    dirname(made,),
    { recursive: true, },
  );
  /**
   What `git worktree add` answered.
   */
  const added = await gitOf({
    root: repositoryRoot,
    args: [
      'worktree',
      'add',
      made,
      branch,
    ],
    environment,
  },);
  print(`a worktree made for the branch: exit ${String(added.status,)}`,);
  /**
   The worktree the branch now has checked out.
   */
  const madeStanding = await standingWorktreeOf({
    repositoryRoot,
    branch,
    environment,
  },);
  if ((typeof madeStanding) === 'symbol') {
    /**
     The last part of the add's error.
     */
    const errorText = added.stderr
      .trim()
      .slice(-WORKTREE_ADD_ERROR_WIDTH,);
    throw new RentedMachineError(errorText,);
  }
  return {
    worktree: madeStanding,
    madeWorktree: madeStanding,
  };
}

/**
 Remove the worktree this check made, whether the run was green or red, and print the removal's status.

 @param repositoryRoot - the main checkout the worktree is removed from

 @param worktree - the worktree this run made

 @param environment - the environment git runs with

 @param print - where the removal's line goes

 @example
 ```ts
 await removeMadeWorktree({ repositoryRoot: '/repo', worktree: '/repo/.claude/worktrees/checked-at-beam-topic', environment: process.env, print: console.log, });
 ```
 */
export async function removeMadeWorktree({
  repositoryRoot,
  worktree,
  environment,
  print,
}: {
  readonly repositoryRoot: string;
  readonly worktree: string;
  readonly environment: BranchEnvironment;
  readonly print: (line: string,) => void;
},): Promise<void> {
  /**
   What `git worktree remove` answered.
   */
  const removed = await gitOf({
    root: repositoryRoot,
    args: [
      'worktree',
      'remove',
      worktree,
    ],
    environment,
  },);
  /**
   The last part of the failure, empty when the removal succeeded.
   */
  const failure = removed.status === 0
    ? ''
    : removed.stderr
      .trim()
      .slice(-COMMAND_TAIL_WIDTH,);
  print(`the worktree made for the branch: remove exit ${String(removed.status,)} ${failure}`,);
}

/**
 Whether a regular file stands at one path.

 @param path - the path to look at

 @returns whether a file stands at that path

 @example
 ```ts
 await isAFileAt({ path: '/repo/package.json', }); // true
 ```
 */
export async function isAFileAt({ path, }: { readonly path: string; },): Promise<boolean> {
  try {
    /**
     What stands at the path.
     */
    const entry = await stat(path,);
    return entry.isFile();
  }
  catch (error) {
    if (isMissingPathError({ error, },))
      return false;
    throw error;
  }
}
