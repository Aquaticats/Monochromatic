#!/usr/bin/env node

/**
 The quick check that asks cargo-shadow's install step about each `Cargo.lock` a branch changed, comparing it with the
 change's base so that only releases new against `origin/main` are judged by the repository's release age.

 Usage:

 ```sh
 SINCE=<base commit> node package/monorepo-task/core-exec/src/quick-checks-cargo-lock-age.ts
 ```

 @module
 */

import { join, } from 'node:path';

import {
  runProgram,
  type ProgramRequest,
  type ProgramResult,
} from './github-actions-step-support-program.ts';
import { QUICK_CHECK_NOTE_PREFIX, } from './quick-checks-notes.ts';

//region The words cargo-shadow prints and the check reads

/**
 The lockfile name the Cargo workspaces use.
 */
const LOCKFILE_NAME = 'Cargo.lock';

/**
 Where the checkout links the cargo-shadow catalog program, which answers the same frozen install check the GitHub
 rust-frozen-lockfile job asks.
 */
const CARGO_SHADOW_PATH = [
  '.cache',
  'chromapm-bin',
  'cargo-shadow',
] as const;

/**
 The start of the refusal heading cargo-shadow prints, from `package/cargo-shadow/cli/src/install_step.rs:621`.
 */
const POLICY_REFUSAL_PREFIX = 'Install refused; no Cargo.lock was left changed:';

/**
 The part of cargo-shadow's warning line that says its install step did not complete, from
 `package/cargo-shadow/cli/src/shim.rs:355`.
 */
const INCOMPLETE_INSTALL_MARK = 'the install step did not complete';

/**
 The words a red finding line carries in cargo-shadow's report.
 */
const FINDING_MARK = '- ';

/**
 What the sentence for a registry that could not be asked says.
 */
const NOT_CHECKED_SENTENCE = 'Cargo release age was not checked for the changed Cargo.lock files because the registry could not be asked, and GitHub\'s check still looks.';

/**
 The answer of "no refusal heading stands in the output".
 */
const NO_REFUSAL: unique symbol = Symbol('no refusal heading in cargo-shadow output',);

//endregion The words cargo-shadow prints and the check reads

//region Judging the changed lock files

/**
 What the check found: whether a policy refused a release, and the lines to show under the result.
 */
export type CargoLockAgeOutcome = {
  /**
   Whether a changed lock file holds a release cargo-shadow refused.
   */
  readonly failed: boolean;
  /**
   The red findings naming the lock file, or the one sentence that the age was not checked.
   */
  readonly reasons: readonly string[];
};

/**
 One program to run, as the quick-checks command runs it.

 @example
 ```ts
 const run: CargoLockAgeRunProgram = runProgram;
 ```
 */
export type CargoLockAgeRunProgram = (request: ProgramRequest,) => Promise<ProgramResult>;

/**
 Whether one changed path is a Cargo lock file.

 @param path - repository-relative path

 @returns whether it is a `Cargo.lock` at the root or in a folder

 @example
 ```ts
 isCargoLock('package/a/b/Cargo.lock'); // true
 ```
 */
function isCargoLock(path: string,): boolean {
  return (path === LOCKFILE_NAME) || path.endsWith(`/${LOCKFILE_NAME}`,);
}

/**
 The crate directory a lock file belongs to, relative to the repository root.

 @param lockPath - repository-relative lock file path

 @returns the folder, or `.` for the root lock file

 @example
 ```ts
 crateDirOf('package/a/b/Cargo.lock'); // 'package/a/b'
 ```
 */
function crateDirOf(lockPath: string,): string {
  if (lockPath === LOCKFILE_NAME) return '.';
  return lockPath.slice(
    0,
    -(LOCKFILE_NAME.length + 1),
  );
}

/**
 The finding lines cargo-shadow printed after its refusal heading.

 @param output - cargo-shadow's standard output and standard error

 @returns the finding lines without their markers, or no refusal when no heading stands there

 @example
 ```ts
 policyFindingsOf('Install refused; no Cargo.lock was left changed: 1 finding(s).\n- a@1.0.0');
 ```
 */
function policyFindingsOf(output: string,): readonly string[] | typeof NO_REFUSAL {
  /**
   Every line of both output streams.
   */
  const lines = output.split('\n',);
  /**
   Where the refusal heading stands, or -1.
   */
  const headingAt = lines.findIndex(function isHeading(line: string,): boolean {
    return line.startsWith(POLICY_REFUSAL_PREFIX,);
  },);
  if (headingAt === (-1)) return NO_REFUSAL;
  /**
   The finding lines below the heading, without their markers.
   */
  const findings = lines
    .slice(headingAt + 1,)
    .filter(function isFinding(line: string,): boolean {
      return line.startsWith(FINDING_MARK,);
    },)
    .map(function withoutMark(line: string,): string {
      return line
        .slice(FINDING_MARK.length,)
        .trim();
    },);
  return findings.length > 0 ? findings : [POLICY_REFUSAL_PREFIX,];
}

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
  readonly runProgram: CargoLockAgeRunProgram;
},): Promise<CargoLockAgeOutcome> {
  /**
   The changed paths that are Cargo lock files.
   */
  const lockPaths = changedPaths.filter(isCargoLock,);
  if (lockPaths.length === 0) return {
    failed: false,
    reasons: [],
  };
  /**
   What cargo-shadow answered about each changed lock file.
   */
  const results = await Promise.all(lockPaths.map(async function ask(lockPath: string,) {
    /**
     What cargo-shadow answered.
     */
    const result = await run({
      file: join(root, ...CARGO_SHADOW_PATH,),
      args: [
        'install',
        '--frozen-lockfile',
        '--crate-dir',
        crateDirOf(lockPath,),
      ],
      cwd: root,
      env: { CARGO_SHADOW_TRUST_BASE: base, },
      captureStdout: true,
      captureStderr: true,
      reportStartFailure: false,
    },);
    /**
     Both output streams joined.
     */
    const output = `${result.stdout}${result.stderr}`;
    return {
      lockPath,
      result,
      output,
      refusal: policyFindingsOf(output,),
    };
  },),);
  /**
   The refusal findings naming the lock file they belong to.
   */
  const findings = results.flatMap(function findingsOf(entry,) {
    if (typeof entry.refusal === 'symbol') return [];
    return entry.refusal.map(function named(finding: string,): string {
      return `${entry.lockPath}: ${finding}`;
    },);
  },);
  /**
   Whether a changed lock file's age could not be judged.
   */
  const unchecked = results.some(function notJudged(entry,): boolean {
    if (typeof entry.refusal !== 'symbol') return false;
    return (entry.result.startErrorCode !== undefined)
      || (entry.result.status !== 0)
      || entry.output.includes(INCOMPLETE_INSTALL_MARK,);
  },);
  /**
   The lines the report shows under the check.
   */
  const reasons = [...findings,];
  if (unchecked) reasons.push(NOT_CHECKED_SENTENCE,);
  return {
    failed: findings.length > 0,
    reasons,
  };
}

//endregion Judging the changed lock files

//region The command line entry

/**
 The paths Git says changed between the base and `HEAD`.

 @param base - the base commit
 @param root - the repository root

 @returns the repository-relative changed paths

 @example
 ```ts
 await changedPathsOf({ base: 'origin/main', root: process.cwd() });
 ```
 */
async function changedPathsOf({
  base,
  root,
}: {
  readonly base: string;
  readonly root: string;
},): Promise<readonly string[]> {
  /**
   What Git answered.
   */
  const result = await runProgram({
    file: 'git',
    args: [
      'diff',
      '--name-only',
      base,
      'HEAD',
    ],
    cwd: root,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if ((result.startErrorCode !== undefined) || (result.status !== 0)) {
    /**
     What Git wrote to standard error.
     */
    const detail = result.stderr.trim();
    throw new Error(`git diff --name-only ${base} HEAD failed: ${detail}`,);
  }
  return result.stdout
    .split('\n',)
    .filter(function hasText(path: string,): boolean {
      return path !== '';
    },);
}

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
  const base = process.env.SINCE;
  if ((base === undefined) || (base === '')) {
    throw new Error('SINCE must name the base commit to compare with',);
  }
  /**
   The repository root the command runs in.
   */
  const root = process.cwd();
  /**
   What the check found.
   */
  const outcome = await checkChangedCargoLockAges({
    changedPaths: await changedPathsOf({
      base,
      root,
    },),
    base,
    root,
    runProgram,
  },);
  for (const reason of outcome.reasons) {
    console.log(outcome.failed ? reason : `${QUICK_CHECK_NOTE_PREFIX}${reason}`,);
  }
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
