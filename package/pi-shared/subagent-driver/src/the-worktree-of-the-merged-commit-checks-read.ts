/**
 The fresh detached worktree a landing's after-merge checks run in: a worktree at the merged commit, made under the checkout's
 `.claude/worktrees/` place and removed once the checks end, so another writer's uncommitted files in the main checkout decide
 none of their verdicts. Before removal the disposer ends the file-enforcer server a check may have left holding the worktree.

 @module
 */

import {
  randomUUID,
} from 'node:crypto';
import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type Report,
  timedLineOf,
} from './landing-report.ts';
import { quietWindowsOf, } from './quiet-windows-of-the-git-wrapper.ts';
import {
  CHECKS_WORKTREE_PREFIX,
  recordChecksWorktreeLeft,
} from './a-record-of-a-checks-worktree-left.ts';
import { POLL_MILLISECONDS, } from './driver-constants.ts';
import { refusalTextOf, } from './the-git-and-process-questions-of-checks-worktrees-left.ts';
import { waitForFileEnforcerServersToEnd, } from './the-file-enforcer-servers-of-a-worktree.ts';
import { waitForProcessesInWorktreeToEnd, } from './wait-for-processes-in-a-worktree-to-end.ts';
import {
  type GitRunner,
  WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
} from './worktree-of-a-run.ts';

/**
 The folder under the checkout that holds every worktree of the repository.
 */
const WORKTREES_FOLDER = '.claude/worktrees';

/**
 How many times a failed wrapper removal is tried: once more after the mount, or the wrapper's own cleanup, has gone.
 */
const REMOVAL_ATTEMPTS = 2;

/**
 How long a removal waits for the worktree's mount point to go before it gives up, measured from the 2026-12-20 landings
 whose mounted checks worktree was removed by hand about a minute later.
 */
const MOUNT_GONE_TIMEOUT_MILLISECONDS = 60_000;

/**
 The mount table this machine's mount points are read from.
 */
const MOUNT_INFO_PATH = '/proc/self/mountinfo';

/**
 The zero-based field of a mount table line that names the mount point.
 */
const MOUNT_POINT_FIELD_INDEX = 4;

/**
 Decodes the octal escapes a mount table uses for paths with spaces or other awkward characters.

 @param path - the path as the mount table prints it

 @returns the path as the file system names it

 @example
 ```ts
 const path = unescapedMountPath('inside\\040with\\040space',);
 ```
 */
function unescapedMountPath(path: string,): string {
  /**
   The path with its escaped spaces decoded.
   */
  const spaces = path.replaceAll(
    String.raw`\040`,
    ' ',
  );
  /**
   The path with its escaped tabs decoded.
   */
  const tabs = spaces.replaceAll(
    String.raw`\011`,
    '\t',
  );
  /**
   The path with its escaped line feeds decoded.
   */
  const lines = tabs.replaceAll(
    String.raw`\012`,
    '\n',
  );
  return lines.replaceAll(
    String.raw`\134`,
    '\\',
  );
}

/**
 Says whether one folder is a mount point in this process's mount table.

 @param worktree - the folder to look for

 @returns whether the folder is mounted now

 @example
 ```ts
 const mounted = await worktreeIsAMountPoint({ worktree: '/repo/.claude/worktrees/landing-checks-1-a', });
 ```
 */
async function worktreeIsAMountPoint({ worktree, }: { readonly worktree: string },): Promise<boolean> {
  try {
    /**
     This process's mount table.
     */
    const table = await readFile(
      MOUNT_INFO_PATH,
      { encoding: 'utf8', },
    );
    return table.split('\n',)
      .some(function namesIt(line,) {
        /**
         The mount point field, the fifth field of a mount table line.
         */
        const mountPoint = line.split(' ',)
          .at(MOUNT_POINT_FIELD_INDEX,);
        return (mountPoint !== undefined) && (unescapedMountPath(mountPoint,) === worktree);
      },);
  }
  catch (_error: unknown) {
    // This machine's mount table cannot be read here, so the worktree cannot be shown to be a mount point still.
    return false;
  }
}

/**
 Removes the checks worktree through the Git wrapper, trying once more when the mount has gone.

 @param git - how git is asked

 @param checkoutFolder - the main checkout the worktree belongs to

 @param worktree - the checks worktree to remove

 @returns what the wrapper answered, and whether the worktree is gone

 @example
 ```ts
 const removed = await removeChecksWorktreeThroughGitWrapper({ git, checkoutFolder: '/repo', worktree: '/repo/.claude/worktrees/landing-checks-1-a', });
 ```
 */
async function removeChecksWorktreeThroughGitWrapper({
  git,
  checkoutFolder,
  worktree,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly worktree: string;
},): Promise<{
  readonly removed: boolean;
  readonly refusal: string;
}> {
  /**
   What the last removal answered.
   */
  const state: {
    refusal: string;
  } = { refusal: '', };
  /* oxlint-disable eslint/no-await-in-loop -- a mounted clone's removal is tried again only after its mount has gone. See
     doc/lint/sequential-awaits.md. */
  for (let attempt = 0; attempt < REMOVAL_ATTEMPTS; attempt += 1) {
    /**
     What the wrapper's removal answered.
     */
    const removed = await git({
      folder: checkoutFolder,
      words: [
        'worktree',
        'remove',
        '--force',
        worktree,
      ],
      timeoutMilliseconds: WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
    },);
    if (removed.status === 0) {
      return {
        removed: true,
        refusal: '',
      };
    }
    state.refusal = refusalTextOf({ answered: removed, },);
    if (state.refusal === '') {
      state.refusal = removed.problem ?? `git worktree remove exited ${String(removed.status,)}`;
    }
    if (attempt === (REMOVAL_ATTEMPTS - 1)) {
      break;
    }
    if (await worktreeIsAMountPoint({ worktree, },)) {
      /**
       When waiting for the mount to go ends.
       */
      const deadline = Date.now() + MOUNT_GONE_TIMEOUT_MILLISECONDS;
      while (await worktreeIsAMountPoint({ worktree, },)) {
        if (Date.now() >= deadline) {
          return {
            removed: false,
            refusal: state.refusal,
          };
        }
        await wait(POLL_MILLISECONDS,);
      }
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    removed: false,
    refusal: state.refusal,
  };
}

/**
 The worktree a landing's checks were to run in could not be made.

 The branch is already merged when this is thrown, so the refusal names the worktree operation rather than the merge.
 */
export class ChecksWorktreeError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ChecksWorktreeError';
}

/**
 The fresh worktree one landing's checks run in, disposed after the checks.
 */
export type ChecksWorktree = {
  /**
   The folder holding the detached worktree of the merged commit.
   */
  readonly folder: string;

  /**
   What the wrapper printed for the worktree add, which names any relink record it queued.
   */
  readonly addedOutput: string;

  /**
   What became of the worktree's removal, read once its disposal has ended.
   */
  readonly removal: {
    /**
     The checks worktree a failed removal left standing, when one did.
     */
    leftBehind?: string;
  };

  /**
   Removes the worktree and its registration, whether the checks passed, failed or threw.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a fresh detached worktree of the merged commit, whose disposal removes it.

 @param git - how git is asked, the main checkout and the commit to check out
 
 @param checkoutFolder - one of the fields the request names.
 
 @param commit - one of the fields the request names.
 
 @param report - where a cleanup that could not finish is named

 @param removal - the holder the caller reads after disposal to learn whether the worktree was left behind

 @returns the worktree, what the add printed, and its disposer

 @throws ChecksWorktreeError when git could not make the detached worktree

 @example
 ```ts
 await using worktree = await makeChecksWorktreeOfTheMergedCommit({ git, checkoutFolder: '/repo', commit: 'abc123', report, removal: {} });
 ```
 */
export async function makeChecksWorktreeOfTheMergedCommit({
  git,
  checkoutFolder,
  commit,
  report,
  removal,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly commit: string;
  readonly report: Report;
  readonly removal: { leftBehind?: string };
},): Promise<ChecksWorktree> {
  /**
   The unique worktree folder this call owns.
   */
  const worktree = join(
    checkoutFolder,
    ...WORKTREES_FOLDER.split('/',),
    `${CHECKS_WORKTREE_PREFIX}${String(process.pid,)}-${randomUUID()}`,
  );
  await mkdir(
    dirname(worktree,),
    { recursive: true, },
  );
  /**
   What `git worktree add --detach` answered.
   */
  const added = await git({
    folder: checkoutFolder,
    words: [
      'worktree',
      'add',
      '--detach',
      worktree,
      commit,
    ],
    silenceWindows: quietWindowsOf({ environment: process.env, },),
  },);
  if (added.leftRunning === true) {
    throw new ChecksWorktreeError(
      `git worktree add for the checks worktree ${worktree} was left running after it showed no sign of work: ${added.problem ?? ''}`,
    );
  }
  if (added.status !== 0) {
    throw new ChecksWorktreeError(
      `git worktree add could not make the worktree ${worktree} at ${commit} to run the checks in: ${added.stderr
        .trim()}`,
    );
  }
  return {
    folder: worktree,
    addedOutput: `${added.stdout}${added.stderr}`,
    removal,
    async [Symbol.asyncDispose](): Promise<void> {
      try {
        await waitForFileEnforcerServersToEnd({ worktree, },);
      }
      catch (error) {
        report(`${timedLineOf({ line: `checks worktree server could not be ended: ${caughtValueText(error,)}`, },)}\n`,);
      }
      try {
        await waitForProcessesInWorktreeToEnd({ worktree, },);
      }
      catch (error) {
        report(`${timedLineOf({ line: `checks worktree process could not be ended: ${caughtValueText(error,)}`, },)}\n`,);
      }
      /**
       What the wrapper's removal answered, and whether the worktree is gone.
       */
      const removed = await removeChecksWorktreeThroughGitWrapper({
        git,
        checkoutFolder,
        worktree,
      },);
      if (removed.removed) {
        return;
      }
      removal.leftBehind = worktree;
      report(`${timedLineOf({ line: `checks worktree could not be removed: ${worktree}: ${removed.refusal}`, },)}\n`,);
      try {
        await recordChecksWorktreeLeft({
          checkoutFolder,
          worktree,
        },);
      }
      catch (recordError) {
        report(`${timedLineOf({ line: `checks worktree record could not be written: ${caughtValueText(recordError,)}`, },)}\n`,);
      }
    },
  };
}
