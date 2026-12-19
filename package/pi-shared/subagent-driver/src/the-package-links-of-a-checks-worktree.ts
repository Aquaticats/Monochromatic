/**
 Waits until the package links of a landing's fresh checks worktree resolve before any check runs there: waits for the relink
 record the Git wrapper handed the commit service, or runs `pnpm install --offline --frozen-lockfile` when a plain Git add left a
 lockfile and `node_modules` and no record.

 @module
 */

import {
  access,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { errorCodeOf, } from './error-code-of.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 The missing path code.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 How often the relink queue's states are read while the checks wait.
 */
const RELINK_POLL_MILLISECONDS = 100;

/**
 The worktree's package links could not be brought up to its depth.
 */
export class PackageLinksNotRelinkedError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'PackageLinksNotRelinkedError';
}

/**
 Says whether a path is there.

 @param path - the path to look for

 @returns whether the path exists

 @example
 ```ts
 const there = await pathIsThere('/repo/pnpm-lock.yaml',);
 ```
 */
async function pathIsThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Says whether a path is a directory.

 @param path - the path to look at

 @returns whether it is a directory

 @example
 ```ts
 const there = await folderIsThere('/repo/node_modules',);
 ```
 */
async function folderIsThere(path: string,): Promise<boolean> {
  try {
    return (await stat(path,)).isDirectory();
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Reads the relink record id from the wrapper's worktree-add line.

 @param output - what the wrapper printed

 @returns the id, when the line named one

 @example
 ```ts
 const found = relinkIdIn({ output: '... its record relink-0123 shows its progress ...', });
 ```
 */
function relinkIdIn({ output, }: { readonly output: string },): { readonly id?: string } {
  /**
   Where `record relink-` begins.
   */
  const at = output.indexOf('record relink-',);
  if (at === (-1)) {
    return {};
  }
  /**
   Where the id begins.
   */
  const start = at + 'record '.length;
  /**
   Where the id ends.
   */
  const end = output.indexOf(
    ' ',
    start,
  );
  return (end === (-1)) ? {} : { id: output.slice(
    start,
    end,
  ), };
}

/**
 Reads the queue folder below the repository's common Git directory.

 @param git - how git is asked
 
 @param checkoutFolder - the main checkout the worktree was added from

 @returns the queue folder, when Git named its common directory

 @example
 ```ts
 const found = await queueFolderOf({ git, checkoutFolder: '/repo', });
 ```
 */
async function queueFolderOf({
  git,
  checkoutFolder,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
},): Promise<{ readonly folder?: string }> {
  /**
   What `git rev-parse --path-format=absolute --git-common-dir` answered.
   */
  const answered = await git({
    folder: checkoutFolder,
    words: [
      'rev-parse',
      '--path-format=absolute',
      '--git-common-dir',
    ],
  },);
  if (answered.status !== 0) {
    return {};
  }
  /**
   The common Git directory, trimmed.
   */
  const common = answered.stdout
    .trim();
  return (common === '') ? {} : { folder: join(
    common,
    'monochromatic-git-policy-cli',
    'work',
  ), };
}

/**
 Waits until the commit service has settled one relink record.

 @param folder - the queue folder
 
 @param id - the record id
 
 @param timeoutMilliseconds - the bound on waiting

 @throws PackageLinksNotRelinkedError when the record failed or did not settle in the bound

 @example
 ```ts
 await waitForRelinkRecord({ folder: '/repo/.git/monochromatic-git-policy-cli/work', id: 'relink-0123', timeoutMilliseconds: 60_000, });
 ```
 */
async function waitForRelinkRecord({
  folder,
  id,
  timeoutMilliseconds,
}: {
  readonly folder: string;
  readonly id: string;
  readonly timeoutMilliseconds: number;
},): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + timeoutMilliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- the queue's state is read after a short pause until the service settles the record
     or the bound passes. See doc/lint/sequential-awaits.md. */
  for (;;) {
    if (await pathIsThere(join(
      folder,
      'done',
      id,
    ),)) {
      return;
    }
    if (await pathIsThere(join(
      folder,
      'failed',
      id,
    ),)) {
      throw new PackageLinksNotRelinkedError(
        `the commit service settled the checks worktree's relink record ${id} as failed in ${folder}, so the checks were not run on package links that may not resolve.`,
      );
    }
    if (Date.now() >= deadline) {
      throw new PackageLinksNotRelinkedError(
        `the checks worktree's relink record ${id} in ${folder} did not settle within ${String(timeoutMilliseconds,)} ms, so the checks were not run on package links that may not resolve.`,
      );
    }
    await wait(RELINK_POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Runs the wrapper's own offline pnpm install in the checks worktree.

 @param worktree - the checks worktree
 
 @param run - how a command is run
 
 @param timeoutMilliseconds - the bound on the install

 @throws PackageLinksNotRelinkedError when pnpm did not relink the worktree's links

 @example
 ```ts
 await relinkWithPnpm({ worktree: '/repo/.claude/worktrees/landing-checks-a', run, timeoutMilliseconds: 60_000, });
 ```
 */
async function relinkWithPnpm({
  worktree,
  run,
  timeoutMilliseconds,
}: {
  readonly worktree: string;
  readonly run: RunCommand;
  readonly timeoutMilliseconds: number;
},): Promise<void> {
  /**
   What pnpm answered.
   */
  const answered: CommandOutput = await run({
    command: 'pnpm',
    words: [
      'install',
      '--offline',
      '--frozen-lockfile',
    ],
    folder: worktree,
    environment: { NODE_OPTIONS: '', },
    timeoutMilliseconds,
  },);
  if (answered.status !== 0) {
    throw new PackageLinksNotRelinkedError(
      `pnpm install --offline --frozen-lockfile could not relink the checks worktree ${worktree}: ${`${answered.stdout}${answered.stderr}${answered.problem ?? ''}`.trim()}`,
    );
  }
}

/**
 Makes the checks worktree's package links resolve before any check runs there.

 @param worktree - the fresh worktree of the merged commit
 
 @param addedOutput - what the wrapper printed for the worktree add
 
 @param checkoutFolder - the main checkout the worktree was added from
 
 @param git - how git is asked
 
 @param run - how a command is run
 
 @param timeoutMilliseconds - the bound on waiting or installing

 @throws PackageLinksNotRelinkedError when the links could not be brought up to the worktree

 @example
 ```ts
 await ensurePackageLinksOfChecksWorktree({ worktree: '/repo/.claude/worktrees/landing-checks-a', addedOutput: '', checkoutFolder: '/repo', git, run, timeoutMilliseconds: 60_000, });
 ```
 */
export async function ensurePackageLinksOfChecksWorktree({
  worktree,
  addedOutput,
  checkoutFolder,
  git,
  run,
  timeoutMilliseconds,
}: {
  readonly worktree: string;
  readonly addedOutput: string;
  readonly checkoutFolder: string;
  readonly git: GitRunner;
  readonly run: RunCommand;
  readonly timeoutMilliseconds: number;
},): Promise<void> {
  /**
   The queued relink record the wrapper's line names, when one was handed to the commit service.
   */
  const queued = relinkIdIn({ output: addedOutput, },);
  if (queued.id !== undefined) {
    /**
     The queue folder below the repository's common Git directory.
     */
    const { folder, } = await queueFolderOf({
      git,
      checkoutFolder,
    },);
    if (folder === undefined) {
      throw new PackageLinksNotRelinkedError(
        `the worktree add queued the relink record ${queued.id}, but its queue folder could not be read, so the checks were not run on package links that may not resolve.`,
      );
    }
    await waitForRelinkRecord({
      folder,
      id: queued.id,
      timeoutMilliseconds,
    },);
    return;
  }
  if (addedOutput.includes('has work queued',)) {
    throw new PackageLinksNotRelinkedError(
      'the worktree add queued package relinking, but no relink record id could be read from its output, so the checks were not run on package links that may not resolve.',
    );
  }
  // A wrapper that ran the repair itself prints this line; a plain Git add prints nothing, and one whose worktree has a lockfile
  // and node_modules runs pnpm here with the arguments the wrapper would.
  if (addedOutput.includes('work at its new location',)) {
    return;
  }
  if ((!await pathIsThere(join(
    worktree,
    'pnpm-lock.yaml',
  ),)) || (!await folderIsThere(join(
    worktree,
    'node_modules',
  ),))) {
    return;
  }
  await relinkWithPnpm({
    worktree,
    run,
    timeoutMilliseconds,
  },);
}
