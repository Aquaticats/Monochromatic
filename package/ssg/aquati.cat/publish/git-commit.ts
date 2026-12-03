/**
 The commit a checkout holds, read through `git`.

 `publish:manifest` records the commit a build was made from, and the workflow
 knows it as the input it resolved, but a person running the task on a checkout
 knows it only as that checkout's own `HEAD`. So the task reads `HEAD` here rather
 than taking a commit on the command line, and `--commit` stays as the override
 for a build made from something other than a clean `HEAD`.

 `git` is called as a plain word, never by an absolute path, so this repository's
 own guards still see it.

 @module
 */

import {
  access,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import spawn, { type Result, } from 'nano-spawn';

//region Names

/**
 Character whose presence means `git` answered with more than the hash alone.
 */
const WORD_SEPARATOR = ' ';

/**
 A checkout whose `HEAD` could not be read as a commit hash.
 */
export class HeadCommitError extends Error {
  /**
   Build one failure.

   @internal

   @param message - what `git` answered, or why its answer was not a commit hash
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'HeadCommitError';
  }
}

//endregion Names

//region Reading

/**
 The working tree's root, found by walking up to the folder that holds `.git`.

 `git` is asked from there rather than from the caller's own directory, because
 this repository's wrapper refuses a command run below the root: the manifest task
 runs in the package folder, and `git rev-parse HEAD` there exits 1 with the
 wrapper's `require-root` finding.

 @internal

 @param directory - directory to start the walk from

 @returns the first ancestor holding `.git`, which is a folder in a clone and a
   file in a worktree

 @throws HeadCommitError when no ancestor holds one
 */
async function findRepositoryRoot(directory: string,): Promise<string> {
  /**
   The directory the walk is at, made absolute once so every step is a parent of
   an absolute path.
   */
  const current = resolve(directory,);
  try {
    await access(join(
      current,
      '.git',
    ),);
    return current;
  }
  catch (cause) {
    if (!isAbsent(cause,)) {
      throw new HeadCommitError(
        `cannot read ${join(
          current,
          '.git',
        )} while looking for the repository root: ${String(cause,)}`,
      );
    }
    /**
     The directory one level up, which is the same folder at the filesystem root.
     */
    const parent = dirname(current,);
    if (parent === current) {
      throw new HeadCommitError(
        `no folder holding .git is above ${directory}, so no commit can be read`,
      );
    }
    return await findRepositoryRoot(parent,);
  }
}

/**
 Report whether a failed read means "nothing there" rather than "could not read".

 Only the operating system's own answer tells the two apart, and this walk treats
 a folder with no `.git` as one more step up rather than as a failure.

 @internal

 @param cause - whatever the read threw

 @returns true when the path was absent
 */
function isAbsent(cause: unknown,): boolean {
  return ((typeof cause) === 'object')
    && (cause !== null)
    && (Reflect.get(
      cause,
      'code',
    ) === 'ENOENT');
}

/**
 Ask `git` for `HEAD`, naming what failed.

 @internal

 @param cwd - repository working tree to ask

 @returns the answer as `git` wrote it

 @throws HeadCommitError when `git` fails
 */
async function spawnGitHead({ cwd, }: { readonly cwd: string; },): Promise<Result> {
  try {
    return await spawn(
      'git',
      [
        'rev-parse',
        'HEAD',
      ],
      {
        cwd,
        // A probe of a history that is not the caller's work: a prompt or a
        // page-through here would hang the task rather than fail it.
        env: {
          GIT_TERMINAL_PROMPT: '0',
          GIT_PAGER: 'cat',
        },
      },
    );
  }
  catch (cause) {
    throw new HeadCommitError(
      `git rev-parse HEAD failed in ${cwd}: ${String(cause,)}`,
    );
  }
}

/**
 The full commit hash a working tree's `HEAD` names.

 @internal

 @param cwd - repository working tree to ask

 @returns the commit's 40 lowercase hex characters

 @throws HeadCommitError when `git` fails or answers with anything but one word

 @example
 ```ts
 const commit = await readHeadCommit({ cwd: process.cwd() });
 ```
 */
export async function readHeadCommit({ cwd, }: { readonly cwd: string; },): Promise<string> {
  /**
   `git`'s answer, or the failure it raised.
   */
  const answer = await spawnGitHead({
    cwd: await findRepositoryRoot(cwd,),
  },);
  /**
   The answer with its line ending removed, which must be the hash alone.
   */
  const hash = answer.stdout
    .trim();
  if ((hash === '') || hash.includes(WORD_SEPARATOR,)) {
    throw new HeadCommitError(
      `git rev-parse HEAD in ${cwd} answered ${JSON.stringify(hash,)}, and one commit hash is what this reads`,
    );
  }
  return hash;
}

//endregion Reading
