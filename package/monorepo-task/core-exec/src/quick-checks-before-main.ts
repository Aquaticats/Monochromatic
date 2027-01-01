#!/usr/bin/env node

/**
 The quick checks a change needs before it goes to `main`, one command that chooses them by the files the change touches
 and prints every check's result beside the others.

 The base commit is the merge base of `origin/main` and `HEAD`, read from the checkout's own history; the command never
 fetches. `--base <commit>` compares with another commit instead, which the controls of this command use on a throwaway
 worktree. The table is `quick-checks-table.data.ts`. Every `node` command runs at once; every `pants` command runs one
 after another in one chain beside them, with the core-exec build as the chain's first link for the checks that need it.

 Usage:

 ```sh
 node package/monorepo-task/core-exec/src/quick-checks-before-main.ts
 node package/monorepo-task/core-exec/src/quick-checks-before-main.ts --base <commit> [--only <check name>]...
 ```

 @module
 */

import {
  runProgram,
  type ProgramRequest,
  type ProgramResult,
} from './github-actions-step-support-program.ts';
import {
  runQuickChecks,
  type QuickCheckResult,
} from './quick-checks-running.ts';
import * as table from './quick-checks-table.data.ts';

//region Reading the checkout with Git

/**
 The base commit and the check names the command line named.

 @param args - the arguments after the program's name

 @returns the base commit, empty when none was named, the only check names, empty when all run, and whether a red check prints as soon as it ends

 @throws Error when an argument is unknown or lacks its value

 @example
 ```ts
 programOptionsOf(['--base', 'origin/main', '--only', 'lint']);
 ```
 */
function programOptionsOf(args: readonly string[],): {
  readonly base: string;
  readonly only: readonly string[];
  readonly printRedEarly: boolean
} {
  /**
   The options named so far.
   */
  const options: {
    base: string;
    only: string[];
    printRedEarly: boolean;
  } = {
    base: '',
    only: [],
    printRedEarly: false,
  };
  /**
   The argument positions consumed as another flag's value.
   */
  const consumed = new Set<number>();
  for (const [at, argument,] of args.entries()) {
    if (consumed.has(at,)) continue;
    if (argument.startsWith('--base=',)) {
      if (options.base !== '') throw new Error('--base needs one commit to compare against',);
      options.base = argument.slice('--base='.length,);
      if (options.base === '') throw new Error('--base needs one commit to compare against',);
      continue;
    }
    if (argument === '--print-red-early') {
      options.printRedEarly = true;
      continue;
    }
    if ((argument !== '--base') && (argument !== '--only')) {
      throw new Error('usage: quick-checks-before-main.ts [--base <commit>] [--only <check name>]... [--print-red-early]',);
    }
    /**
     The value after the flag.
     */
    const value = args[at + 1] ?? '';
    if ((value === '') || value.startsWith('--',)) {
      throw new Error(`${argument} needs one value`,);
    }
    consumed.add(at + 1,);
    if (argument === '--base') {
      if (options.base !== '') throw new Error('--base needs one commit to compare against',);
      options.base = value;
    }
    else {
      options.only
        .push(value,);
    }
  }
  return {
    base: options.base,
    only: options.only,
    printRedEarly: options.printRedEarly,
  };
}

/**
 One program run for the command, capturing both output streams and reporting a program that cannot start as an answer.

 @param request - the program, its arguments, its folder and the environment it adds

 @returns what the program answered

 @example
 ```ts
 await runCaptured({ file: 'node', args: ['script.ts'], cwd: '/repo', });
 ```
 */
async function runCaptured(request: ProgramRequest,): Promise<ProgramResult> {
  return await runProgram({
    ...request,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
}

/**
 One Git command in the checkout's root, without a shell.

 @param line - the arguments after `git`, joined by spaces

 @returns what Git answered

 @example
 ```ts
 await git('rev-parse HEAD');
 ```
 */
async function git(line: string,): Promise<ProgramResult> {
  /**
   The command words, split on null where a word holds spaces and on spaces otherwise.
   */
  const parts = line.split('\u0000',);
  /**
   The arguments after `git`.
   */
  const args = parts.length === 1 ? line.split(' ',) : parts;
  /**
   What Git answered, with both streams captured.
   */
  const result = await runCaptured({
    file: 'git',
    args,
    cwd: process.cwd(),
  },);
  if (result.startErrorCode !== undefined) {
    throw new Error(`git could not start: ${result.startErrorCode}`,);
  }
  return result;
}

/**
 One Git command that must succeed, answering its trimmed standard output.

 @param line - the arguments after `git`, joined by spaces

 @returns what Git wrote, trimmed

 @example
 ```ts
 await gitLine('rev-parse HEAD');
 ```
 */
async function gitLine(line: string,): Promise<string> {
  /**
   What Git answered.
   */
  const answer = await git(line,);
  if (answer.status !== 0) throw new Error(`git ${line} failed`,);
  /**
   What Git wrote to standard output.
   */
  const { stdout, } = answer;
  return stdout.trim();
}

/**
 Read the change between the base and `HEAD` from the checkout's own history.

 @param requested - the commit the caller named with `--base`, or an empty string when it named none

 @returns what the change touches and holds

 @example
 ```ts
 await readChangeOf('');
 ```
 */
async function readChangeOf(requested: string,): Promise<table.Change> {
  /**
   The commit under test, resolved to its full identifier.
   */
  const head = await gitLine('rev-parse HEAD',);
  /**
   The commit the change is compared against, resolved to its full identifier.
   */
  const base = requested === ''
    ? await gitLine('merge-base origin/main HEAD',)
    : await gitLine(`rev-parse --verify ${requested}^{commit}`,);
  /**
   What Git says changed between the base and `HEAD`.
   */
  const diff = await gitLine(`diff --name-only ${base} HEAD`,);
  /**
   The repository-relative paths that differ between the base and `HEAD`.
   */
  const paths = diff
    .split('\n',)
    .filter(function hasText(path: string,): boolean {
      return path !== '';
    },);
  return {
    base,
    head,
    paths,
    textAt: async function textAt(path: string,): Promise<readonly string[]> {
      /**
       What Git printed for that blob at the base.
       */
      const oldBlob = await git(`show\u0000${base}:${path}`,);
      /**
       What Git printed for that blob at the head.
       */
      const newBlob = await git(`show\u0000${head}:${path}`,);
      return [
        oldBlob.status === 0 ? oldBlob.stdout : '',
        newBlob.status === 0 ? newBlob.stdout : '',
      ];
    },
  };
}

/**
 Every core-exec unit-test file whose source names `.github/workflows` or `.github/actions`, as Git lists them.

 @returns each test's repository-relative path, in Git's order

 @example
 ```ts
 await workflowTestFilesOf();
 ```
 */
async function workflowTestFilesOf(): Promise<readonly string[]> {
  /**
   What Git Grep printed.
   */
  const found = await git('grep --files-with-matches --fixed-strings -e .github/workflows -e .github/actions -- package/monorepo-task/core-exec/src',);
  if (found.status === 1) return [];
  if (found.status !== 0) throw new Error('git grep --files-with-matches failed',);
  /**
   What Git Grep printed to standard output.
   */
  const { stdout, } = found;
  return stdout
    .split('\n',)
    .filter(function isUnitTest(file: string,): boolean {
      return file.endsWith('.unit.test.ts',);
    },);
}

//endregion Reading the checkout with Git

//region The report and the entry

/**
 The result word one status prints.

 @param status - the check's status

 @returns the word the line starts with

 @example
 ```ts
 statusWordOf('failed'); // 'FAILED'
 ```
 */
function statusWordOf(status: string,): string {
  if (status === 'failed') return 'FAILED';
  if (status === 'cannot-start') return 'cannot start';
  if (status === 'not-judged') return 'not judged';
  if (status === 'not-needed') return 'not needed';
  return 'passed';
}

/**
 Prints one check's result line and the lines under it.

 @param result - the check's result
 */
function printResult(result: QuickCheckResult,): void {
  /**
   The check's seconds.
   */
  const { seconds, } = result;
  /**
   The seconds column's text, or a dash when the check did not run.
   */
  const secondsText = result.status === 'not-needed'
    ? '-'
    : `${seconds.toFixed(1,)}s`;
  console.log(`${statusWordOf(result.status,)} ${secondsText} ${result.name}`,);
  for (const reason of result.reasons) console.log(`  ${reason}`,);
}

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
   The parsed arguments.
   */
  const options = programOptionsOf(args,);
  /**
   The commit the caller named with `--base`, or an empty string when it named none.
   */
  const requested = options.base;
  /**
   Every check name the table holds.
   */
  /**
   Every check name in the table.
   */
  const allNames = table.QUICK_CHECKS
    .map(function nameOf(check,): string {
      return check.name;
    },);
  /**
   Every check name as a set.
   */
  const knownNames = new Set(allNames,);
  for (const name of options.only) {
    if (!knownNames.has(name,)) throw new Error(`no quick check is named: ${name}`,);
  }
  /**
   The check names this run restricts to.
   */
  const { only, } = options;
  /**
   Whether every check in the table runs.
   */
  const runsAll = only.length === 0;
  /**
   The named checks as a set.
   */
  const selectedNames = new Set(only,);
  /**
   The checks this run judges: every one, or only the named ones.
   */
  /**
   The checks whose names were named.
   */
  const namedChecks = table.QUICK_CHECKS
    .filter(
    function isNamed(check,): boolean {
      return selectedNames.has(check.name,);
    },
    );
  /**
   The checks this run judges.
   */
  const checks = runsAll ? table.QUICK_CHECKS : namedChecks;
  /**
   The repository root the checkout belongs to.
   */
  const root = await gitLine('rev-parse --show-toplevel',);
  process.chdir(root,);
  /**
   What the change touches and holds.
   */
  const change = await readChangeOf(requested,);
  console.log(`quick checks from ${change.base} to ${change.head}`,);
  /**
   The red check names already printed early.
   */
  const printedRedChecks = new Set<string>();
  /**
   Every check's result and whether any check was red.
   */
  const outcome = await runQuickChecks({
    checks,
    change,
    root,
    runProgram: runCaptured,
    workflowTestFiles: workflowTestFilesOf,
    ...(options.printRedEarly
      ? {
        onCheckRed: function printRed(result: QuickCheckResult,): Promise<void> {
          printedRedChecks.add(result.name,);
          printResult(result,);
          return Promise.resolve();
        },
      }
      : {}),
  },);
  for (const result of outcome.results) {
    if (printedRedChecks.has(result.name,)) continue;
    printResult(result,);
  }
  if (outcome.failed) process.exitCode = 1;
}

//endregion The report and the entry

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
