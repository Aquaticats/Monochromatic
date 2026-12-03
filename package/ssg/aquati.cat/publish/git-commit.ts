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
  const answer = await spawnGitHead({ cwd, },);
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
