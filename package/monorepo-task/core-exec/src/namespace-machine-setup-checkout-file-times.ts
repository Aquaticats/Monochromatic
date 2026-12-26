/**
 Checkout file times of the Namespace cache volume: every tracked file gets the time its staged content was first seen
 beside the cache's builds, or the present time when that content is new, so Cargo's build-script mtime checks keep
 unchanged files older than their cached outputs and changed files newer than every build.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @module
 */

import {
  access,
  utimes,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  runProgram,
  say,
} from './github-actions-step-support.ts';
import {
  errorCodeOf,
  readFileTimes,
  writeFileTimes,
} from './namespace-machine-setup-file-times-list.ts';

//region Reading Git's staged files

/**
 One tracked file's path and content id.
 */
type TrackedFile = {
  /**
   Checkout-relative path.
   */
  readonly path: string;
  /**
   Git blob id of the staged content.
   */
  readonly id: string;
};

/**
 Fields before the tab in a `git ls-files --stage` record: mode, blob id and stage.
 */
const STAGED_RECORD_FIELDS_BEFORE_PATH = 3;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Whether a path exists.

 @param path - Path to check

 @returns Whether it can be accessed

 @example
 ```ts
 await pathExists('/cache');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') return false;
    throw error;
  }
}

/**
 Runs `git ls-files --stage -z` in the checkout and reads each staged file's path and blob id.

 @param cwd - The checkout

 @returns Tracked files with their staged content ids

 @throws {@link StepExitError} When Git refuses the listing

 @example
 ```ts
 const files = await stagedTrackedFilesOf({ cwd: process.cwd() });
 ```
 */
async function stagedTrackedFilesOf({ cwd, }: { readonly cwd: string; },): Promise<readonly TrackedFile[]> {
  /**
   Git's answer.
   */
  const answer = await runProgram({
    file: 'git',
    args: [
      'ls-files',
      '--stage',
      '-z',
    ],
    cwd,
    captureStdout: true,
    captureStderr: true,
  },);
  if (answer.status !== 0) {
    /**
     Git's error text without trailing whitespace.
     */
    const stderr = answer.stderr
      .trim();
    failWith({
      message: `::error::namespace-machine-setup: git ls-files --stage -z failed (${stderr}); the cache's file-time list cannot be updated.`,
      status: answer.status,
    },);
  }
  /**
   The staged files without the empty piece after the last NUL byte.
   */
  const files: TrackedFile[] = [];
  /**
   The records Git printed, split at their NUL separators.
   */
  const records = answer.stdout
    .split('\0',);
  for (const record of records) {
    if (record === '') continue;
    /**
     Where the metadata ends and the path begins.
     */
    const tabAt = record.indexOf('\t',);
    if (tabAt === (-1)) continue;
    /**
     Mode, blob id and stage.
     */
    const fields = record
      .slice(
        0,
        tabAt,
      )
      .split(' ',);
    if ((fields.length < STAGED_RECORD_FIELDS_BEFORE_PATH)
      || (fields[2] !== '0')) continue;
    /**
     The staged blob id.
     */
    const [, id,] = fields;
    if ((id === undefined)
      || (id === '')) continue;
    files.push({
      path: record.slice(tabAt + 1,),
      id,
    },);
  }
  return files;
}

//endregion

//region Giving the checkout the list's times

/**
 Gives every tracked file the time its current content was first seen beside the cache's builds, or the present time
 when that content is new to the list, and rewrites the list with only the tracked files still present and the system
 folder entries that stay.

 @param cwd - The checkout the step runs in

 @param home - The runner's home folder

 @param now - The moment new content is first seen

 @throws {@link StepExitError} When Git refuses the listing

 @example
 ```ts
 await syncCheckoutFileTimes({ cwd: process.cwd(), home: '/home/runner', now: new Date() });
 ```
 */
export async function syncCheckoutFileTimes({
  cwd,
  home,
  now = new Date(),
}: {
  readonly cwd: string;
  readonly home: string;
  readonly now?: Date;
},): Promise<void> {
  if (!(await pathExists(join(
    cwd,
    '.git',
  ),))) return;
  /**
   When the sync started, for the setup-time line.
   */
  const startedAt = performance.now();
  /**
   The list as it stands before this checkout's files are added.
   */
  const state = await readFileTimes({ home, },);
  /**
   The listed entries, or none when the list was missing or broken.
   */
  const previous = state.entries;
  /**
   The tracked files with their staged content ids.
   */
  const files = await stagedTrackedFilesOf({ cwd, },);
  /**
   The list after this step.
   */
  const next = new Map(previous,);
  // A system folder entry is absolute and is kept here until the post-install sync updates it; tracked files are
  // checkout-relative and every one absent from Git now leaves the list. Relative entries from the previous list go
  // first, so a deleted file leaves it.
  for (const path of [...previous.keys(),]) {
    if (!path.startsWith('/',)) next.delete(path,);
  }
  /**
   The present time in milliseconds, given to content the list has not seen.
   */
  const nowMilliseconds = now.getTime();
  /**
   Whether each tracked file kept its listed time.
   */
  const unchanged = await Promise.all(files.map(async function setOne(file: TrackedFile,): Promise<boolean> {
    /**
     The entry the list holds for this path, when its content matches.
     */
    const listed = previous.get(file.path,);
    /**
     Whether the current content was already in the list.
     */
    const same = (listed !== undefined) && (listed.id === file.id);
    /**
     The time this content gets.
     */
    const time = same ? listed.time : nowMilliseconds;
    next.set(
      file.path,
      {
        id: file.id,
        time,
      },
    );
    /**
     The time as a Date.
     */
    const date = new Date(time,);
    try {
      await utimes(
        join(
          cwd,
          file.path,
        ),
        date,
        date,
      );
    }
    catch (error) {
      if (errorCodeOf(error,) === 'ENOENT') return same;
      throw error;
    }
    return same;
  },),);
  await writeFileTimes({
    home,
    entries: next,
  },);
  /**
   How many files kept their listed time.
   */
  const kept = unchanged
    .filter(function isKept(same: boolean,): boolean {
      return same;
    },)
    .length;
  /**
   How many files got the present time.
   */
  const fresh = unchanged.length - kept;
  /**
   How long the sync over every tracked file took, in seconds.
   */
  const seconds = ((performance.now() - startedAt) / MILLISECONDS_PER_SECOND).toFixed(2,);
  say(`namespace-machine-setup: gave ${String(kept,)} tracked files their listed content time and ${String(fresh,)} the present time in ${seconds} seconds`,);
}

//endregion
