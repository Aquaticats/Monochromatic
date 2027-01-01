/**
 The quick check that asks cargo-shadow's install step about each `Cargo.lock` a branch changed, comparing it with the
 change's base so that only releases new against `origin/main` are judged by the repository's release age.

 Usage:

 ```sh
 SINCE=<base commit> node package/monorepo-task/core-exec/src/quick-checks-cargo-lock-age.ts
 ```

 @module
 */

import { dirname, } from 'node:path';

import { runProgram, } from './github-actions-step-support-program.ts';

//region The words and status cargo-shadow documents

/**
 The lockfile name the Cargo workspaces use.
 */
const LOCKFILE_NAME = 'Cargo.lock';

/**
 The documented exit status of a policy refusal, `INSTALL_FAILED_EXIT_CODE` in
 `package/cargo-shadow/cli/src/constants.rs:110`. Operational failures share it, so the refusal heading below tells
 them apart.
 */
const REFUSAL_STATUS = 1;

/**
 The start of cargo-shadow's refusal heading, from `package/cargo-shadow/cli/src/commands.rs:576` and
 `package/cargo-shadow/cli/src/command_report_printing.rs:64`.
 */
const POLICY_REFUSAL_PREFIX = 'Install refused; no Cargo.lock was left changed:';

/**
 The one sentence a passed check prints when cargo-shadow could not judge the release age.
 */
const NOT_CHECKED_SENTENCE
  = 'Cargo release age was not checked for the changed Cargo.lock files because cargo-shadow could not look, and GitHub\'s check still looks.';

//endregion The words and status cargo-shadow documents

//region Judging the changed lock files

/**
 Ask cargo-shadow's install step about each changed `Cargo.lock` in its own crate folder, comparing with `base` so only
 releases new against `origin/main` are judged.

 @param changedPaths - the repository-relative paths the change touched

 @param base - the commit the change starts after, which cargo-shadow compares the lock files with

 @param root - the repository root

 @param runProgram - the program runner

 @returns whether a release was refused and the lines the quick-checks report shows

 @example
 ```ts
 await checkChangedCargoLockAges({ changedPaths, base, root, runProgram });
 ```
 */
export async function checkChangedCargoLockAges({
  changedPaths,
  base,
  root,
  runProgram: run,
}: {
  readonly changedPaths: readonly string[];
  readonly base: string;
  readonly root: string;
  readonly runProgram: typeof runProgram;
},): Promise<{
  readonly failed: boolean;
  readonly reasons: readonly string[];
}> {
  /**
   The changed paths that are Cargo lock files.
   */
  const lockPaths = changedPaths.filter(function isCargoLock(path: string,): boolean {
    return (path === LOCKFILE_NAME) || path.endsWith(`/${LOCKFILE_NAME}`,);
  },);
  if (lockPaths.length === 0) {
    return {
      failed: false,
      reasons: [],
    };
  }
  /**
   What cargo-shadow answered about each changed lock file, asked side by side.
   */
  const results = await Promise.all(lockPaths.map(async function ask(lockPath: string,) {
    /**
     What cargo-shadow answered.
     */
    const result = await run({
      file: 'cargo-shadow',
      args: [
        'install',
        '--frozen-lockfile',
        '--crate-dir',
        dirname(lockPath,),
      ],
      cwd: root,
      env: { CARGO_SHADOW_TRUST_BASE: base, },
      captureStdout: true,
      captureStderr: true,
      reportStartFailure: false,
    },);
    /**
     Cargo-shadow's standard error.
     */
    const { stderr, } = result;
    /**
     Whether cargo-shadow refused a release.
     */
    const refused = (result.status === REFUSAL_STATUS) && stderr.includes(POLICY_REFUSAL_PREFIX,);
    /**
     Whether cargo-shadow could not judge the lock file's release age.
     */
    const unchecked = refused ? false : result.status !== 0;
    /**
     Both of cargo-shadow's streams, unchanged.
     */
    const output = `${result.stdout}${result.stderr}`;
    /**
     Those streams without the final line break.
     */
    const trimmed = output.trimEnd();
    /**
     Each line of the output.
     */
    const outputLines = trimmed.split('\n',);
    /**
     The refusal lines naming their lock file, or the one sentence that the age was not checked.
     */
    const lines = refused ? outputLines.map(function named(line: string,): string {
      return `${lockPath}: ${line}`;
    },) : [];
    if (unchecked) lines.push(NOT_CHECKED_SENTENCE,);
    return lines;
  },),);
  /**
   The lines the report shows under the check, without repeating the one sentence.
   */
  const reasons: readonly string[] = [...new Set(results.flat(),),];
  /**
   Whether any lock file's release was refused.
   */
  const failed = reasons.some(function isRefusal(reason: string,): boolean {
    return reason !== NOT_CHECKED_SENTENCE;
  },);
  return {
    failed,
    reasons,
  };
}

//endregion Judging the changed lock files

//region The command line entry

/**
 Run the check in the checkout this process works in and print what the report shows.

 @example
 ```ts
 await main();
 ```
 */
async function main(): Promise<void> {
  /**
   The base commit the quick-checks command gave the check.
   */
  const { SINCE: base, } = process.env;
  if ((base === undefined) || (base === '')) {
    throw new Error('SINCE must name the base commit to compare with',);
  }
  /**
   The repository root the command runs in.
   */
  const root = process.cwd();
  /**
   What Git answered about the changed paths.
   */
  const diff = await runProgram({
    file: 'git',
    args: [
      'diff',
      // A lock file the change deletes names no release, and its folder may be gone.
      '--diff-filter=d',
      '--name-only',
      base,
      'HEAD',
    ],
    cwd: root,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (diff.status !== 0) {
    /**
     What Git wrote to standard error.
     */
    const detail = diff.stderr;
    throw new Error(`git diff --name-only ${base} HEAD failed: ${detail}`,);
  }
  /**
   What Git wrote to standard output.
   */
  const diffText = diff.stdout;
  /**
   Each line of what Git printed.
   */
  const diffLines = diffText.split('\n',);
  /**
   The changed lock files and paths, read from Git.
   */
  const changedPaths = diffLines.filter(function hasText(path: string,): boolean {
    return path !== '';
  },);
  /**
   What the check found.
   */
  const outcome = await checkChangedCargoLockAges({
    changedPaths,
    base,
    root,
    runProgram,
  },);
  for (const reason of outcome.reasons) console.log(reason,);
  if (outcome.failed) process.exitCode = 1;
}

//endregion The command line entry

if (import.meta.main) {
  try {
    await main();
  }
  catch (error) {
    console.error(`quick check cargo lock age: ${String(error,)}`,);
    process.exitCode = 1;
  }
}
