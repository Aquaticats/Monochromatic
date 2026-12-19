/**
 The package links a landing's checks read in their fresh worktree: wait for the relink the Git wrapper handed to the commit
 service, or run the same offline install when no relink record was handed over, and run no check while the links still name the
 folder depth of the main checkout.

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
 The name of the file whose presence shows pnpm has links to rewrite.
 */
const LOCKFILE_NAME = 'pnpm-lock.yaml';

/**
 The folder pnpm links packages into.
 */
const MODULES_FOLDER_NAME = 'node_modules';

/**
 The marker before a relink record id in the wrapper's worktree-add line.
 */
const RECORD_MARKER = 'record ';

/**
 The marker after a relink record id in that line.
 */
const PROGRESS_MARKER = ' shows its progress';

/**
 The prefix every relink record id carries.
 */
const RELINK_ID_PREFIX = 'relink-';

/**
 The queue states text the wrapper's line puts after the queue folder.
 */
const QUEUE_STATES_SUFFIX = '/{pending,claimed,done,failed}`';

/**
 The folder below the common Git directory that holds the wrapper's work queue.
 */
const WORK_QUEUE_FOLDER_PARTS = [
  'monochromatic-git-policy-cli',
  'work',
];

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
 Reads the queue folder from the wrapper's worktree-add line.

 @param output - what the wrapper printed

 @returns the queue folder, when the line named one

 @example
 ```ts
 const found = queueDirectoryIn({ output: '... `/repo/.git/monochromatic-git-policy-cli/work/{pending,claimed,done,failed}` ...', });
 ```
 */
function queueDirectoryIn({ output, }: { readonly output: string },): { readonly workDirectory?: string } {
  /**
   Where the queue states suffix begins.
   */
  const end = output.indexOf(QUEUE_STATES_SUFFIX,);
  if (end === (-1)) {
    return {};
  }
  /**
   Where the backtick before the folder begins.
   */
  const start = output.lastIndexOf(
    '`',
    end,
  );
  if (start === (-1)) {
    return {};
  }
  /**
   The folder text.
   */
  const workDirectory = output.slice(
    start + 1,
    end,
  );
  return (workDirectory === '') ? {} : { workDirectory, };
}

/**
 Reads the relink record id the wrapper's worktree-add line names.

 @param output - what the wrapper printed

 @returns the record id and queue folder, when it queued one

 @example
 ```ts
 const queued = relinkRecordOf({ output: '... its record relink-0123 shows its progress in `/repo/.git/.../work/{pending,claimed,done,failed}`', });
 ```
 */
function relinkRecordOf({ output, }: { readonly output: string },): {
  readonly id?: string;
  readonly workDirectory?: string;
} {
  for (let from = 0; ;) {
    /**
     Where the next record marker begins.
     */
    const markerAt = output.indexOf(
      RECORD_MARKER,
      from,
    );
    if (markerAt === (-1)) {
      return {};
    }
    /**
     Where the id begins.
     */
    const idStart = markerAt + RECORD_MARKER.length;
    /**
     Where its progress text begins.
     */
    const idEnd = output.indexOf(
      PROGRESS_MARKER,
      idStart,
    );
    if (idEnd === (-1)) {
      return {};
    }
    /**
     The id text.
     */
    const id = output.slice(
      idStart,
      idEnd,
    );
    if (id.startsWith(RELINK_ID_PREFIX,)) {
      return {
        id,
        ...queueDirectoryIn({ output, },),
      };
    }
    from = idEnd + PROGRESS_MARKER.length;
  }
}

/**
 Reads the queue folder below the repository's common Git directory.

 @param git - how git is asked
 
 @param checkoutFolder - the main checkout the worktree was added from

 @returns the queue folder, when Git named its common directory

 @example
 ```ts
 const found = await workDirectoryFromGit({ git, checkoutFolder: '/repo', });
 ```
 */
async function workDirectoryFromGit({
  git,
  checkoutFolder,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
},): Promise<{ readonly workDirectory?: string }> {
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
  if (common === '') {
    return {};
  }
  return { workDirectory: join(
    common,
    ...WORK_QUEUE_FOLDER_PARTS,
  ), };
}

/**
 Says which state of the queue the record is in.

 @param workDirectory - the queue folder
 
 @param id - the record id

 @returns `done`, `failed`, or `waiting` when it is still pending or claimed

 @example
 ```ts
 const state = await relinkStateOf({ workDirectory: '/repo/.git/monochromatic-git-policy-cli/work', id: 'relink-0123', });
 ```
 */
async function relinkStateOf({
  workDirectory,
  id,
}: {
  readonly workDirectory: string;
  readonly id: string;
},): Promise<'done' | 'failed' | 'waiting'> {
  if (await pathIsThere(join(
    workDirectory,
    'done',
    id,
  ),)) {
    return 'done';
  }
  if (await pathIsThere(join(
    workDirectory,
    'failed',
    id,
  ),)) {
    return 'failed';
  }
  return 'waiting';
}

/**
 Waits until the commit service has settled the relink record.

 @param workDirectory - the queue folder
 
 @param id - the record id
 
 @param timeoutMilliseconds - the bound on waiting

 @example
 ```ts
 await waitForRelinkRecord({ workDirectory: '/repo/.git/monochromatic-git-policy-cli/work', id: 'relink-0123', timeoutMilliseconds: 60_000, });
 ```
 */
async function waitForRelinkRecord({
  workDirectory,
  id,
  timeoutMilliseconds,
}: {
  readonly workDirectory: string;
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
    /**
     What the queue says about the record now.
     */
    const state = await relinkStateOf({
      workDirectory,
      id,
    },);
    if (state === 'done') {
      return;
    }
    if (state === 'failed') {
      throw new PackageLinksNotRelinkedError(
        `the commit service settled the checks worktree's relink record ${id} as failed in ${workDirectory}, so the checks were not run on package links that may not resolve.`,
      );
    }
    if (Date.now() >= deadline) {
      throw new PackageLinksNotRelinkedError(
        `the checks worktree's relink record ${id} in ${workDirectory} did not settle within ${String(timeoutMilliseconds,)} ms, so the checks were not run on package links that may not resolve.`,
      );
    }
    await wait(RELINK_POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Runs the wrapper's own offline pnpm install in the checks worktree when no relink record was handed over.

 @param worktree - the checks worktree
 
 @param run - how a command is run
 
 @param timeoutMilliseconds - the bound on the install

 @example
 ```ts
 await relinkPnpmInTheWorktree({ worktree: '/repo/.claude/worktrees/landing-checks-a', run, timeoutMilliseconds: 60_000, });
 ```
 */
async function relinkPnpmInTheWorktree({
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
  const queued = relinkRecordOf({ output: addedOutput, },);
  if (queued.id !== undefined) {
    /**
     The queue folder, from the wrapper's line or the repository's common Git directory.
     */
    const workDirectory = queued.workDirectory ?? (await workDirectoryFromGit({
      git,
      checkoutFolder,
    },)).workDirectory;
    if (workDirectory === undefined) {
      throw new PackageLinksNotRelinkedError(
        `the worktree add queued the relink record ${queued.id}, but its queue folder could not be read, so the checks were not run on package links that may not resolve.`,
      );
    }
    await waitForRelinkRecord({
      workDirectory,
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
  // A wrapper that ran the repair itself prints this line; a plain Git add used by a test or another tool prints nothing, and
  // one whose worktree has a lockfile and node_modules runs pnpm here with the same arguments the wrapper would.
  if (addedOutput.includes('work at its new location',)) {
    return;
  }
  /**
   Whether the worktree carries the lockfile pnpm reads.
   */
  const hasLockfile = await pathIsThere(join(
    worktree,
    LOCKFILE_NAME,
  ),);
  /**
   Whether the worktree carries a node_modules folder pnpm can rewrite.
   */
  const hasModules = await folderIsThere(join(
    worktree,
    MODULES_FOLDER_NAME,
  ),);
  if ((!hasLockfile) || (!hasModules)) {
    return;
  }
  await relinkPnpmInTheWorktree({
    worktree,
    run,
    timeoutMilliseconds,
  },);
}
