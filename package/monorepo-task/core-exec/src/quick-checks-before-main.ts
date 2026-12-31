#!/usr/bin/env node

/**
 The quick checks a change needs before it goes to `main`, one command that chooses them by the files the change touches
 and prints every check's result beside the others.

 The base commit is the merge base of `origin/main` and `HEAD`, read from the checkout's own history; the command never
 fetches. `--base <commit>` compares with another commit instead, which the controls of this command use on a throwaway
 worktree. A changed-paths check takes its reads from the push-checks catalogue when that catalogue already has the
 check, and from the table otherwise; the table is `quick-checks-table.data.ts`.

 Usage:

 ```sh
 node package/monorepo-task/core-exec/src/quick-checks-before-main.ts
 node package/monorepo-task/core-exec/src/quick-checks-before-main.ts --base <commit>
 ```

 @module
 */

import { resolve, } from 'node:path';

import {
  runProgram as runStepProgram,
} from './github-actions-step-support-program.ts';
import {
  gitRunnerOf,
  readChangeOf,
  repositoryRootOf,
  requestedBaseOf,
} from './quick-checks-change-reader.ts';
import { printResults, } from './quick-checks-reporting.ts';
import { runQuickChecks, } from './quick-checks-run.ts';
import { QUICK_CHECKS, } from './quick-checks-table.data.ts';
import type {
  QuickCheckProgramResult,
  RunProgramRequest,
} from './quick-checks-types.ts';

//region Running one program

/**
 Run one program of a check, capturing both output streams and reporting a program that cannot start as an answer.

 @param request - the program, its arguments, its folder and the environment it adds

 @returns what the program answered

 @example
 ```ts
 await runOneQuickProgram({ program: 'node', args: ['script.ts'], cwd: '/repo', env: {} });
 ```
 */
async function runOneQuickProgram(request: RunProgramRequest,): Promise<QuickCheckProgramResult> {
  /**
   What the program left, as the step support runner answered it.
   */
  const result = await runStepProgram({
    file: request.program,
    args: request.args,
    cwd: request.cwd,
    env: request.env,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  return {
    status: result.status,
    stdout: result.stdout,
    stderr: result.stderr,
    ...(result.startErrorCode === undefined ? {} : { startErrorCode: result.startErrorCode, }),
  };
}

//endregion Running one program

//region The entry

/**
 Run the command over the checkout this process works in.

 @param args - the arguments after the program's name

 @example
 ```ts
 await main(process.argv.slice(2));
 ```
 */
async function main(args: readonly string[],): Promise<void> {
  /**
   The commit the caller named with `--base`, when it named one.
   */
  const requested = requestedBaseOf(args,);
  /**
   The repository root the checkout belongs to.
   */
  const root = await repositoryRootOf(process.cwd(),);
  if (resolve(process.cwd(),) !== root) process.chdir(root,);
  /**
   The Git program every read of the change goes through.
   */
  const runner = gitRunnerOf({ root, },);
  /**
   What the change touches and holds, and the dependency graph its checks close over.
   */
  const {
    change,
    graph,
  } = await readChangeOf({
    runner,
    requested,
    checks: QUICK_CHECKS,
  },);
  console.log(`quick checks from ${change.baseCommit} to ${change.headCommit}`,);
  /**
   Every check's result and whether any check was red.
   */
  const outcome = await runQuickChecks({
    checks: QUICK_CHECKS,
    change,
    graph,
    base: change.baseCommit,
    root,
    runProgram: runOneQuickProgram,
  },);
  printResults(outcome.results,);
  if (outcome.failed) process.exitCode = 1;
}

//endregion The entry

if (import.meta.main) {
  try {
    /**
     The arguments after the program's name.
     */
    const programArguments = process.argv;
    await main(programArguments.slice(2,),);
  }
  catch (error) {
    console.error(`quick checks: ${String(error,)}`,);
    process.exitCode = 1;
  }
}
