/**
 The worktrees and package links around a landing: counting the worktrees standing for the merge timing line, removing the
 branch's worktree with the wrapper's unforced `git worktree remove`, and bringing package links up to date when
 `pnpm-lock.yaml` moved.

 @module
 */

import { stat, } from 'node:fs/promises';
import { CHECK_TIMEOUT_MILLISECONDS, } from './landing-constants.ts';
import {
  type Report,
  withoutTerminalColors,
} from './landing-report.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import {
  type GitRunner,
  WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
} from './worktree-of-a-run.ts';

/**
 How many characters of a refused removal's reason line are kept.
 */
const REMOVAL_REASON_CHARACTERS = 260;

/**
 Counts the worktrees a checkout has registered, which the merge timing line reports.

 @param git - how git is asked and the main checkout
 
 @param checkoutFolder - one of the fields the request names.

 @returns how many lines `git worktree list` printed

 @example
 ```ts
 const standing = await standingWorktreesOf({ git, checkoutFolder: '/repo', });
 ```
 */
export async function standingWorktreesOf({
  git,
  checkoutFolder,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
},): Promise<number> {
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
  /**
   The nonempty lines of its listing.
   */
  const lines = listed.stdout
    .split('\n',)
    .filter(function nonempty(line,) {
      return line !== '';
    },);
  return lines.length;
}

/**
 Reads the worktrees holding a branch from `git worktree list --porcelain`.

 @param git - how git is asked, the main checkout and the branch
 
 @param checkoutFolder - one of the fields the request names.
 
 @param branch - one of the fields the request names.

 @returns the folder of each worktree that holds the branch

 @example
 ```ts
 const folders = await worktreesHolding({ git, checkoutFolder: '/repo', branch: 'feat/x', });
 ```
 */
export async function worktreesHolding({
  git,
  checkoutFolder,
  branch,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly branch: string;
},): Promise<readonly string[]> {
  /**
   What `git worktree list --porcelain` printed.
   */
  const listed = await git({
    folder: checkoutFolder,
    words: [
      'worktree',
      'list',
      '--porcelain',
    ],
  },);
  /**
   The folders of the worktrees that hold the branch.
   */
  const folders: string[] = [];
  for (const block of listed.stdout
    .split('\n\n',)) {
    /**
     The lines of one worktree's record.
     */
    const lines = block.split('\n',);
    if (!lines.includes(`branch refs/heads/${branch}`,)) {
      continue;
    }
    /**
     The record's first line, which names the worktree's folder.
     */
    const folderLine = lines.find(function namesFolder(line,) {
      return line.startsWith('worktree ',);
    },);
    if (folderLine !== undefined) {
      folders.push(folderLine.slice('worktree '.length,),);
    }
  }
  return folders;
}

/**
 Says whether a path is a folder that is still there.

 @param folder - the path to look at

 @returns whether it is a folder

 @example
 ```ts
 const there = await folderIsThere('/repo/.claude/worktrees/pi-a',);
 ```
 */
async function folderIsThere(folder: string,): Promise<boolean> {
  try {
    return (await stat(folder,)).isDirectory();
  }
  catch (_error: unknown) {
    // A worktree folder that is gone needs no removal.
    return false;
  }
}

/**
 Says whether a line names why a worktree removal was refused, as the scratch script selected them.

 @param line - one line of the removal's output

 @returns whether the line names a refusal reason

 @example
 ```ts
 const reason = namesARefusalReason('the worktree is refused: it holds it',);
 ```
 */
function namesARefusalReason(line: string,): boolean {
  /**
   The line in lowercase, for a case-insensitive match.
   */
  const lower = line.toLowerCase();
  return lower.includes('refused',) || lower.includes('cancelled',)
    || lower.includes('holds it',);
}

/**
 Removes the worktree holding a branch with the wrapper's unforced `git worktree remove`, reporting each removal's line.

 @param git - how git is asked, the main checkout, the branch and where the line goes
 
 @param checkoutFolder - one of the fields the request names.
 
 @param branch - one of the fields the request names.
 
 @param report - one of the fields the request names.

 @example
 ```ts
 await removeWorktreesOfBranch({ git, checkoutFolder: '/repo', branch: 'feat/x', report, });
 ```
 */
export async function removeWorktreesOfBranch({
  git,
  checkoutFolder,
  branch,
  report,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly branch: string;
  readonly report: Report;
},): Promise<void> {
  /**
   The worktrees holding the branch.
   */
  const folders = await worktreesHolding({
    git,
    checkoutFolder,
    branch,
  },);
  /* oxlint-disable eslint/no-await-in-loop -- a branch normally has one worktree, and each removal is reported before the next
     is tried. See doc/lint/sequential-awaits.md. */
  for (const folder of folders) {
    if (!await folderIsThere(folder,)) {
      continue;
    }
    /**
     What `git worktree remove` answered.
     */
    const removed = await git({
      folder: checkoutFolder,
      words: [
        'worktree',
        'remove',
        '--',
        folder,
      ],
      timeoutMilliseconds: WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
    },);
    if (removed.status === 0) {
      report('  worktree gone\n',);
      continue;
    }
    /**
     The refusal lines that name why the worktree was kept.
     */
    const lines = withoutTerminalColors(`${removed.stdout}${removed.stderr}`,)
      .split('\n',)
      .filter(namesARefusalReason,)
      .join(' | ')
      .slice(
      0,
      REMOVAL_REASON_CHARACTERS,
      );
    report(`  WORKTREE KEPT: ${lines}\n`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Brings a new dependency's package links up to date when the merge changed `pnpm-lock.yaml`.

 @param git - how git is asked, the main checkout, the commits before and after the merge, and how commands run
 
 @param checkoutFolder - one of the fields the request names.
 
 @param previous - one of the fields the request names.
 
 @param current - one of the fields the request names.
 
 @param run - one of the fields the request names.

 @returns an object holding what the install answered, when the lock moved

 @example
 ```ts
 const links = await installPackageLinksIfLockMoved({ git, checkoutFolder: '/repo', previous: 'a', current: 'b', run, });
 ```
 */
export async function installPackageLinksIfLockMoved({
  git,
  checkoutFolder,
  previous,
  current,
  run,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly previous: string;
  readonly current: string;
  readonly run: RunCommand;
},): Promise<{ readonly answered?: CommandOutput }> {
  /**
   Whether `pnpm-lock.yaml` is the same at both commits.
   */
  const changed = await git({
    folder: checkoutFolder,
    words: [
      'diff',
      '--quiet',
      previous,
      current,
      '--',
      'pnpm-lock.yaml',
    ],
  },);
  if (changed.status === 0) {
    return {};
  }
  return {
    answered: await run({
      command: 'mise',
      words: [
        'exec',
        '--',
        'pnpm',
        'install',
        '--offline',
        '--frozen-lockfile',
      ],
      folder: checkoutFolder,
      timeoutMilliseconds: CHECK_TIMEOUT_MILLISECONDS,
    },),
  };
}
