#!/usr/bin/env node

/**
 Lands a finished branch on `main` without a whole GitHub run first.

 Usage:

 ```sh
 node package/monorepo-task/core-exec/src/land-a-branch-on-main.ts --worktree=<path> --message=<merge message> [--before-landing=<command>]
 ```

 Every refusal prints a last line that starts with `not landed: ` and ends with a status other than zero.

 @module
 */

/* oxlint-disable stylistic/chain-per-line -- landing command helper keeps short member chains compact beside their names. */
/* oxlint-disable stylistic/destructure-per-line -- landing command helper keeps short destructuring compact beside its name. */
/* oxlint-disable stylistic/import-per-line -- landing command helper keeps its small named imports compact. */
/* oxlint-disable stylistic/max-statements-per-line -- landing command helper keeps one short guard statement per line. */
/* oxlint-disable stylistic/no-mixed-operators -- landing command helper keeps simple option arithmetic beside its result. */
/* oxlint-disable stylistic/object-property-per-line -- landing command helper keeps short argument objects compact beside their calls. */
/* oxlint-disable stylistic/type-property-per-line -- landing command helper keeps short request types compact beside their names. */

import { landBranch, runQuickChecksBeforeMain, type QuickChecksRunner, } from './land-a-branch-landing.ts';

/**
 Reads the value of one `--flag=value` argument.

 @param args - the arguments after the program's name

 @param flag - the flag and its equals sign

 @returns the value after the equals sign, or an empty string when the argument was not given

 @example
 ```ts
 valueOfFlag({ args: ['--message=Land it'], flag: '--message=' });
 ```
 */
function valueOfFlag({ args, flag, }: { readonly args: readonly string[]; readonly flag: string; },): string {
  /**
   The argument that starts with the flag.
   */
  const argued = args.find(function startsWithFlag(argument: string,): boolean { return argument.startsWith(flag,); },);
  if (argued === undefined) return '';
  return argued.slice(flag.length,);
}

/**
 Reads the command's arguments.

 @param args - the arguments after the program's name

 @returns the worktree, the merge message and the before-landing command when given

 @throws Error when an argument is unknown or a required argument is missing

 @example
 ```ts
 landingOptionsOf(['--worktree=/r', '--message=Land it']);
 ```
 */
function landingOptionsOf(args: readonly string[],): { readonly worktree: string; readonly message: string; readonly beforeLanding?: string; } {
  /**
   The usage line every argument refusal prints.
   */
  const usage = 'usage: land-a-branch-on-main.ts --worktree=<path> --message=<merge message> [--before-landing=<command>]';
  for (const argument of args) {
    if (!argument.startsWith('--worktree=',) && !argument.startsWith('--message=',) && !argument.startsWith('--before-landing=',)) throw new Error(usage,);
  }
  /**
   The worktree holding the branch.
   */
  const worktree = valueOfFlag({ args, flag: '--worktree=', },);
  /**
   The merge commit's message.
   */
  const message = valueOfFlag({ args, flag: '--message=', },);
  if (worktree === '' || message === '') throw new Error(usage,);
  /**
   The before-landing command line, when one was given.
   */
  const beforeLanding = valueOfFlag({ args, flag: '--before-landing=', },);
  return beforeLanding === '' ? { worktree, message, } : { worktree, message, beforeLanding, };
}

/**
 Runs the landing command and answers its exit status, printing `not landed: ` before a refusal's reason.

 @param args - the arguments after the program's name

 @param quickChecks - the quick-checks runner

 @param environment - the environment every program gets

 @param report - receives each printed line

 @param deadlineSeconds - how long to wait for `origin/main` to hold the merge, when a test sets it

 @returns zero when landed, one when refused

 @example
 ```ts
 await runLandingCommand({ args, quickChecks: runQuickChecksBeforeMain, environment: process.env, report: console.log });
 ```
 */
export async function runLandingCommand({ args, quickChecks, environment, report, deadlineSeconds, }: {
  readonly args: readonly string[]; readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv; readonly report: (line: string,) => void; readonly deadlineSeconds?: number;
},): Promise<number> {
  try {
    /**
     The parsed arguments.
     */
    const options = landingOptionsOf(args,);
    await landBranch({ worktree: options.worktree, message: options.message, ...(options.beforeLanding === undefined ? {} : { beforeLanding: options.beforeLanding, }), ...(deadlineSeconds === undefined ? {} : { deadlineSeconds, }), quickChecks, environment, report, },);
    return 0;
  }
  catch (error) {
    report(`not landed: ${String(error,)}`,);
    return 1;
  }
}

if (import.meta.main) {
  /**
   The exit status the command reported.
   */
  const status = await runLandingCommand({ args: process.argv.slice(2,), quickChecks: runQuickChecksBeforeMain, environment: process.env, report: console.log, },);
  if (status !== 0) process.exitCode = status;
}
