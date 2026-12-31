/**
 Runs the quick checks in a worktree, compares a red run with `origin/main`, and then runs the caller's before-landing
 command.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { acceptRedFindingsOnMain, } from './land-a-branch-main-comparison.ts';
import { run, } from './land-a-branch-running-a-program.ts';

//region The shapes

/**
 What one quick-checks run answered.
 */
export type QuickChecksOutcome = {
  readonly exitStatus: number;
  readonly output: string;
};

/**
 Runs the quick checks in a worktree; a unit test injects its stand-in here.
 */
export type QuickChecksRunner = (request: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly base?: string;
  readonly onlyChecks?: readonly string[];
  readonly scriptWorktree?: string;
}) => Promise<QuickChecksOutcome>;

//endregion The shapes

//region Running the checks

/**
 The quick-checks program run in the worktree.
 */
const QUICK_CHECKS_SCRIPT = 'package/monorepo-task/core-exec/src/quick-checks-before-main.ts';

/**
 Log of the quick checks inside the landing's log folder.
 */
const QUICK_CHECKS_LOG = 'quick-checks.log';

/**
 Log of the before-landing command inside the landing's log folder.
 */
const BEFORE_LANDING_LOG = 'before-landing.log';

/**
 Runs the quick checks before `main` in the worktree.

 @param worktree - absolute path of the worktree

 @param environment - the environment the program gets

 @param base - the commit to compare with instead of the merge base, when given

 @param onlyChecks - the only check names to run, when given

 @param scriptWorktree - the worktree holding the quick-checks program, when it is not the one the checks run in

 @returns the exit status and both output streams

 @example
 ```ts
 await runQuickChecksBeforeMain({ worktree: '/r', environment: process.env });
 ```
 */
export async function runQuickChecksBeforeMain({
  worktree,
  environment,
  base,
  onlyChecks,
  scriptWorktree,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly base?: string;
  readonly onlyChecks?: readonly string[];
  readonly scriptWorktree?: string;
},): Promise<QuickChecksOutcome> {
  /**
   The quick-checks program's path.
   */
  const script = resolve(
    scriptWorktree ?? worktree,
    QUICK_CHECKS_SCRIPT,
  );
  /**
   The arguments after the quick-checks program's name.
   */
  const args = [script,];
  if (base !== undefined) {
    args.push(
      '--base',
      base,
    );
  }
  for (const name of onlyChecks ?? []) {
    args.push(
      '--only',
      name,
    );
  }
  /**
   What the quick-checks program answered.
   */
  const answer = await run({
    program: 'node',
    args,
    cwd: worktree,
    environment,
  },);
  return {
    exitStatus: answer.exitStatus,
    output: `${answer.stdout}${answer.stderr}`,
  };
}

/**
 Runs the quick checks and the before-landing command, keeping both outputs in the worktree's log folder.

 @param worktree - absolute path of the worktree

 @param beforeLanding - the caller's command line, when one was given

 @param quickChecks - the quick-checks runner

 @param environment - the environment the programs get

 @param logFolder - folder holding the logs

 @param report - receives each step's line

 @returns whether the quick checks were red only with findings that stand on `origin/main` too

 @throws Error naming the log when a check is red and not left to `origin/main`

 @example
 ```ts
 await runChecks({ worktree: '/r', quickChecks, environment, logFolder: '/r/.cache/logs', report: console.log });
 ```
 */
export async function runChecks({
  worktree,
  beforeLanding,
  quickChecks,
  environment,
  logFolder,
  report,
}: {
  readonly worktree: string;
  readonly beforeLanding?: string;
  readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv;
  readonly logFolder: string;
  readonly report: (line: string) => void;
},): Promise<boolean> {
  /**
   What the quick checks answered.
   */
  const quick = await quickChecks({
    worktree,
    environment,
  },);
  /**
   Log holding the quick checks' output.
   */
  const quickLog = join(
    logFolder,
    QUICK_CHECKS_LOG,
  );
  await writeFile(
    quickLog,
    quick.output,
  );
  /**
   Whether the quick checks were red only with findings that stand on `origin/main` too.
   */
  let leftToMain = false;
  if (quick.exitStatus !== 0) {
    /**
     What comparing the red findings with `origin/main` answered.
     */
    const comparison = await acceptRedFindingsOnMain({
      worktree,
      quickChecks,
      environment,
      output: quick.output,
    },);
    if (!comparison.accepted) {
      /**
       Why the comparison could not leave them to `origin/main`, when it gave a reason.
       */
      const reason = comparison.reason === undefined ? '' : `; ${comparison.reason}`;
      throw new Error(`the quick checks are red; output is ${quickLog}${reason}`,);
    }
    for (const finding of comparison.findings ?? []) {
      /**
       The finding on one line.
       */
      const oneLine = finding.replaceAll(
        '\n',
        ' ',
      );
      report(`left to main, not from this branch: ${oneLine}`,);
    }
    leftToMain = true;
  }
  if (beforeLanding === undefined) return leftToMain;
  /**
   What the before-landing command answered.
   */
  const before = await run({
    program: beforeLanding,
    args: [],
    cwd: worktree,
    environment,
    shell: true,
  },);
  /**
   Log holding the before-landing command's output.
   */
  const beforeLog = join(
    logFolder,
    BEFORE_LANDING_LOG,
  );
  await writeFile(
    beforeLog,
    `${before.stdout}${before.stderr}`,
  );
  if (before.exitStatus !== 0) throw new Error(`--before-landing failed; output is ${beforeLog}`,);
  return leftToMain;
}

//endregion Running the checks
