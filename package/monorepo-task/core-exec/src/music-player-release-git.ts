/**
 The Git boundary of the platform plan step of `.github/workflows/music-player-release.yml`: the two commands that say what
 a branch changed against `main`, and nothing else.

 What a branch changed is read as a two-dot diff of two commits' trees (`git diff <base> HEAD`), never as a walk of the
 branch's history: the checkout is shallow (`fetch-depth: 2`), so it holds the trees and needs no ancestry for this. A
 dispatch carries no `before` commit, so `main` is fetched at `--depth=1` first; the repository is public and the checkout
 persists no credentials, so that fetch is anonymous, exactly like the one the `detect` step already makes for a push. A
 branch that is behind `main` therefore counts main's own changes as its own, which can only widen a run to every
 platform, never narrow it.

 Every failure ends the step. A proof run never guesses a subset: a fetch or a diff the machine cannot make fails the run
 with a message naming the command, and the run is dispatched again.

 @module
 */

import {
  failWith,
  runProgram,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

//region The two commands

/**
 The ref a real release is dispatched from, and the ref a branch's change is compared with.
 */
export const MAIN_REF = 'refs/heads/main';

/**
 The ref the fetch above leaves `main`'s tip at, which the comparison names.
 */
const FETCHED_MAIN = 'refs/remotes/origin/main';

/**
 The one command word this module runs.
 */
const GIT = 'git';

/**
 What a `git` command left behind.
 */
type GitAnswer = {
  /**
   Whether the command ended with status 0.
   */
  readonly ok: boolean;
  /**
   Standard output, which the path list is read from.
   */
  readonly stdout: string;
};

/**
 Runs one `git` command in the checkout, which prints its own standard error into the step's log.

 @param args - Argument vector, which no shell reads

 @returns the status and standard output

 @example
 ```ts
 const answer = await runGit(['rev-parse', 'HEAD',],);
 ```
 */
async function runGit(args: readonly string[],): Promise<GitAnswer> {
  /**
   What the command left, its standard error passing through to the step.
   */
  const answer = await runProgram({
    file: GIT,
    args,
    captureStdout: true,
    cwd: process.cwd(),
  },);
  return {
    ok: (answer.status === 0),
    stdout: answer.stdout,
  };
}

/**
 Runs one `git` command and ends the step with a message naming it when it fails.

 @param args - Argument vector

 @returns standard output

 @throws {@link StepExitError} With status 1, naming the command and what the run does instead

 @example
 ```ts
 const head = await gitOrFail(['rev-parse', 'HEAD',],);
 ```
 */
async function gitOrFail(args: readonly string[],): Promise<string> {
  /**
   What the command left.
   */
  const answer = await runGit(args,);
  if (answer.ok)
    return answer.stdout;
  /**
   The whole refusal, which names the command and what the run does instead of proving a subset.
   */
  const refusal = `::error::git ${args.join(' ',)} failed, so this run cannot tell what the branch changed. The run builds every platform rather than prove a subset it cannot justify; dispatch it again, and send platforms=all to skip this comparison.`;
  sayOnStandardError(refusal,);
  throw new StepExitError(1,);
}

//endregion The two commands

//region What the ref changed

/**
 The commit a branch's changed paths are read against: the push event's own `before` commit, or `main`'s tip.

 @param baseSha - The event's `before` commit, empty on a dispatch or when the push created the branch

 @param repositoryUrl - The repository's address, to fetch `main` from when the `before` commit is not in the checkout

 @returns the commit to compare with

 @throws {@link StepExitError} With status 1 when `main` cannot be fetched, or when the address is not set

 @example
 ```ts
 const base = await baseCommitOf({ baseSha: event.before, repositoryUrl, },);
 ```
 */
export async function baseCommitOf(
  {
    baseSha,
    repositoryUrl,
  }: {
    readonly baseSha: string;
    readonly repositoryUrl: string;
  },
): Promise<string> {
  if ((baseSha !== '') && (await runGit([
    'cat-file',
    '-e',
    `${baseSha}^{commit}`,
  ],)).ok)
    return baseSha;
  if (repositoryUrl === '') {
    failWith({
      message: '::error::REPO_URL is not set, so this run cannot fetch main to see what the branch changed. The run builds every platform rather than prove a subset it cannot justify; set REPO_URL on the step that runs this program (see .github/workflows/music-player-release.yml), or send platforms=all.',
      status: 1,
    },);
  }
  await gitOrFail([
    'fetch',
    '--no-tags',
    '--depth=1',
    repositoryUrl,
    `+${MAIN_REF}:${FETCHED_MAIN}`,
  ],);
  return FETCHED_MAIN;
}

/**
 Every path a ref changed against a commit.

 @param base - The commit to compare with

 @returns the changed paths, one per entry, in the order Git prints them

 @throws {@link StepExitError} With status 1 when the comparison fails

 @example
 ```ts
 const paths = await changedPathsSince('refs/remotes/origin/main',);
 ```
 */
export async function changedPathsSince(base: string,): Promise<readonly string[]> {
  // No rename detection, so a moved file names both of its paths, and NUL separation, so a name holding a line break stays
  // one path.
  return (await gitOrFail([
    'diff',
    '--name-only',
    '--no-renames',
    '-z',
    base,
    'HEAD',
    '--',
  ],))
    .split('\0',)
    .filter(function notEmpty(path: string,): boolean {
      return path !== '';
    },);
}

//endregion What the ref changed
