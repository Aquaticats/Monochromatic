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
 node package/monorepo-task/core-exec/src/quick-checks-before-main.ts --base <commit>
 ```

 @module
 */

import * as nodeFileSystem from 'node:fs/promises';

import { anyPathMatches, } from './ci-push-checks-paths.ts';
import { runProgram, } from './github-actions-step-support-program.ts';
import type {
  ProgramRequest,
  ProgramResult,
} from './github-actions-step-support-program.ts';
import * as table from './quick-checks-table.data.ts';

//region The shapes

/**
 What one check ended as: passed, failed, a program that could not start, or a check no changed path called for.
 */
export type QuickCheckStatus = 'passed' | 'failed' | 'cannot-start' | 'not-needed';

/**
 What one program run answered.
 */
export type QuickCheckProgramResult = ProgramResult;

/**
 One request to run a program, as the step support runner takes it.
 */
export type RunProgramRequest = ProgramRequest;

/**
 What runs one program for the quick-checks command; a unit test injects a stand-in runner here.
 */
export type RunProgram = (request: ProgramRequest,) => Promise<QuickCheckProgramResult>;

/**
 One check's result: its name, status, seconds and the lines that say why it is red.
 */
export type QuickCheckResult = {
  /**
   Plain words naming the check.
   */
  readonly name: string;
  /**
   What the check ended as.
   */
  readonly status: QuickCheckStatus;
  /**
   How many seconds the check took, zero when it was not needed.
   */
  readonly seconds: number;
  /**
   The command line and the last output lines that say why a red check is red.
   */
  readonly reasons: readonly string[];
};

/**
 Every check's result and whether any check was red.
 */
export type QuickChecksRun = {
  /**
   One result per check in the table, in table order.
   */
  readonly results: readonly QuickCheckResult[];
  /**
   Whether any check failed or could not start.
   */
  readonly failed: boolean;
};

/**
 One command's answer, with the command words that were run.
 */
type CommandOutcome = readonly [table.Command, QuickCheckProgramResult];

//endregion The shapes

//region The words and numbers the report uses

/**
 How many trailing output lines a red check shows.
 */
const WHY_LINE_COUNT = 20;

/**
 How many characters of one output line a red check shows.
 */
const WHY_LINE_LENGTH = 300;

/**
 How many milliseconds make one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Where a red check's whole output is written, relative to the repository root.
 */
const OUTPUT_FOLDER = '.cache/quick-checks';

/**
 The arguments that build the core-exec package once before a check that reads its built output.
 */
const CORE_EXEC_BUILD: table.Command = [
  'pants',
  '--no-pantsd',
  'export-codegen',
  '//package/monorepo-task/core-exec:build',
];

//endregion The words and numbers the report uses

//region Reading the checkout with Git

/**
 The base commit named on the command line.

 @param args - the arguments after the program's name

 @returns the commit the caller named, or an empty string when it named none

 @example
 ```ts
 requestedBaseOf(['--base', 'origin/main']);
 ```
 */
function requestedBaseOf(args: readonly string[],): string {
  if (args.length === 0) return '';
  /**
   The flag, its commit and every argument after them.
   */
  const [first = '', second = '', ...rest] = args;
  if (first.startsWith('--base=',)) return first.slice('--base='.length,);
  if ((first !== '--base') || (second === '') || second.startsWith('--',) || (rest.length > 0)) {
    throw new Error('usage: quick-checks-before-main.ts [--base <commit>]',);
  }
  return second;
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
async function runCaptured(request: ProgramRequest,): Promise<QuickCheckProgramResult> {
  return await runProgram({
    ...request,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
}

/**
 One Git command in the checkout's root, without a shell.

 @param args - the arguments after `git`

 @returns what Git answered

 @example
 ```ts
 await gitRead(['rev-parse', 'HEAD']);
 ```
 */
async function gitRead(args: readonly string[],): Promise<QuickCheckProgramResult> {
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
 One Git command whose words hold no spaces, given as one space-separated line.

 @param line - the arguments after `git` on one line

 @returns what Git answered

 @example
 ```ts
 await gitCommand('rev-parse HEAD');
 ```
 */
async function gitCommand(line: string,): Promise<QuickCheckProgramResult> {
  return await gitRead(line.split(' ',),);
}

/**
 One Git command that must succeed, answering its trimmed standard output.

 @param line - the arguments after `git` on one line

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
  const answer = await gitCommand(line,);
  if (answer.status !== 0) throw new Error(`git ${line} failed`,);
  return answer.stdout.trim();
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
   The repository-relative paths that differ between the base and `HEAD`.
   */
  const paths = (await gitLine(`diff --name-only ${base} HEAD`,))
    .split('\n',)
    .filter(function hasText(path: string,): boolean {
      return path !== '';
    },);
  return {
    base,
    head,
    paths,
    fileText: async function fileText(revision: string, path: string,): Promise<string> {
      /**
       What Git printed for that blob.
       */
      const blob = await gitRead([
        'show',
        `${revision}:${path}`,
      ],);
      return blob.status === 0 ? blob.stdout : '';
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
  const found = await gitCommand('grep --files-with-matches --fixed-strings -e .github/workflows -e .github/actions -- package/monorepo-task/core-exec/src',);
  if (found.status === 1) return [];
  if (found.status !== 0) throw new Error('git grep --files-with-matches failed',);
  return found.stdout
    .split('\n',)
    .filter(function isUnitTest(file: string,): boolean {
      return file.endsWith('.unit.test.ts',);
    },);
}

//endregion Reading the checkout with Git

//region Choosing and running the checks

/**
 Every quick check one change calls for, in the order the table lists them.

 @param checks - the quick-checks table

 @param change - what the change touches and holds

 @returns the checks that run

 @example
 ```ts
 await selectQuickChecks({ checks: QUICK_CHECKS, change });
 ```
 */
export async function selectQuickChecks({
  checks,
  change,
}: {
  readonly checks: readonly table.QuickCheck[];
  readonly change: table.Change;
},): Promise<readonly table.QuickCheck[]> {
  /**
   Whether each check is called for, in table order.
   */
  const wanted = await Promise.all(checks.map(async function wantedOf(check: table.QuickCheck,): Promise<boolean> {
    /**
     The selector that says what calls for this check.
     */
    const calledBy = check.calledBy;
    if (typeof calledBy === 'function') return await calledBy(change,);
    return change.paths.some(function matches(path: string,): boolean {
      return anyPathMatches({
        path,
        patterns: calledBy,
      },);
    },);
  },),);
  return checks.filter(function chosen(_, index: number,): boolean {
    return wanted[index] === true;
  },);
}

/**
 Whether a command answer is red.

 @param outcome - the command's answer

 @returns whether the program could not start or ended non-zero

 @example
 ```ts
 isRedOutcome(outcome);
 ```
 */
function isRedOutcome(outcome: CommandOutcome,): boolean {
  return (outcome[1].startErrorCode !== undefined) || (outcome[1].status !== 0);
}

/**
 The last non-empty lines of one output, each cut at the report's line length.

 @param text - what the program wrote to its output streams

 @returns the lines that say why

 @example
 ```ts
 whyLinesOf('one\ntwo\n');
 ```
 */
function whyLinesOf(text: string,): readonly string[] {
  /**
   The lines kept so far.
   */
  const kept: string[] = [];
  for (const line of text.split('\n',)) {
    /**
     The line without trailing spaces.
     */
    const trimmed = line.trimEnd();
    if (trimmed.length === 0) continue;
    kept.push(trimmed.slice(
      0,
      WHY_LINE_LENGTH,
    ),);
  }
  return kept.slice(-WHY_LINE_COUNT,);
}

/**
 The result word one status prints.

 @param status - the check's status

 @returns the word the line starts with

 @example
 ```ts
 statusWordOf('failed'); // 'FAILED'
 ```
 */
function statusWordOf(status: QuickCheckStatus,): string {
  if (status === 'failed') return 'FAILED';
  if (status === 'cannot-start') return 'cannot start';
  if (status === 'not-needed') return 'not needed';
  return 'passed';
}

/**
 Run every check the change calls for, naming the rest as not needed, and answer each one's result.

 @param checks - the quick-checks table

 @param change - what the change touches and holds

 @param root - the repository root

 @param runProgram - the program runner

 @returns one result per check in table order and whether any was red

 @example
 ```ts
 await runQuickChecks({ checks: QUICK_CHECKS, change, root: '/repo', runProgram });
 ```
 */
export async function runQuickChecks({
  checks,
  change,
  root,
  runProgram: run,
}: {
  readonly checks: readonly table.QuickCheck[];
  readonly change: table.Change;
  readonly root: string;
  readonly runProgram: RunProgram;
},): Promise<QuickChecksRun> {
  /**
   The checks this change selects.
   */
  const selected = await selectQuickChecks({
    checks,
    change,
  },);
  /**
   The names that run, for the checks the change does not call for to be named as not needed.
   */
  const selectedNames = new Set(selected.map(function nameOf(check: table.QuickCheck,): string {
    return check.name;
  },),);
  /**
   The command lines of each check, or none for a check that does not run.
   */
  const commandsByCheck: readonly (readonly table.Command[])[] = await Promise.all(checks.map(async function commandsOf(check: table.QuickCheck,): Promise<readonly table.Command[]> {
    if (!selectedNames.has(check.name,)) return [];
    /**
     The command lines the row names.
     */
    const runs = check.runs;
    return typeof runs === 'function'
      ? await runs(async function workflowTestFiles(): Promise<readonly string[]> {
        return await workflowTestFilesOf();
      },)
      : runs;
  },),);
  /**
   One command line of one check, run as it is asked.
   */
  async function runCommand(command: table.Command,): Promise<CommandOutcome> {
    /**
     The program's name.
     */
    const [file = '', ...args] = command;
    return [
      command,
      await run({
        file,
        args,
        cwd: root,
        env: { SINCE: change.base, },
      },),
    ];
  }
  /**
   Whether a selected check reads core-exec's built output and needs the one build first.
   */
  const needsBuild = selected.some(function readsBuild(check: table.QuickCheck,): boolean {
    return check.buildsCoreExecFirst === true;
  },);
  /**
   What the core-exec build ends as, started beside the first node checks, or nothing when no check needs it.
   */
  const buildPromise: Promise<CommandOutcome | undefined> = needsBuild
    ? runCommand(CORE_EXEC_BUILD,)
    : Promise.resolve(undefined,);
  /**
   What each check's commands answered, and when each check started and ended, by table index.
   */
  const outcomesByCheck: CommandOutcome[][] = checks.map(function none(): CommandOutcome[] {
    return [];
  },);
  /**
   When each check's first command started, on a monotonic clock.
   */
  const beginByCheck = checks.map(function zero(): number {
    return 0;
  },);
  /**
   When each check's last command ended, on a monotonic clock.
   */
  const endByCheck = checks.map(function zero(): number {
    return 0;
  },);
  /**
   The Pants command lines, in table order, with the index of the check that runs each.
   */
  const pantsItems: { readonly index: number; readonly command: table.Command }[] = [];
  /**
   The promises of the node commands, all started at once.
   */
  const nodeWork: Promise<void>[] = [];
  commandsByCheck.forEach(function startCommands(commands, index: number,): void {
    for (const command of commands) {
      if (command[0] === 'pants') {
        pantsItems.push({
          index,
          command,
        },);
        continue;
      }
      if (command[0] !== 'node') continue;
      /**
       What this check waits on before its node command starts: the core-exec build when it needs it.
       */
      const waitsFor = checks[index]?.buildsCoreExecFirst === true
        ? buildPromise
        : Promise.resolve(undefined,);
      nodeWork.push(waitsFor.then(async function runNode(buildOutcome: CommandOutcome | undefined,): Promise<void> {
        /**
         When this command started, on a monotonic clock.
         */
        const begin = performance.now();
        if (beginByCheck[index] === 0) beginByCheck[index] = begin;
        if ((buildOutcome !== undefined) && isRedOutcome(buildOutcome,)) {
          outcomesByCheck[index]?.push(buildOutcome,);
          endByCheck[index] = performance.now();
          return;
        }
        outcomesByCheck[index]?.push(await runCommand(command,),);
        endByCheck[index] = performance.now();
      },),);
    }
  },);
  /**
   The Pants commands, one after another after the core-exec build link.
   */
  const pantsChain = pantsItems.reduce(function chain(previous: Promise<undefined>, item): Promise<undefined> {
    return previous.then(async function runNext(): Promise<undefined> {
      /**
       When this command started, on a monotonic clock.
       */
      const begin = performance.now();
      if (beginByCheck[item.index] === 0) beginByCheck[item.index] = begin;
      /**
       What the Pants command answered.
       */
      const outcome = await runCommand(item.command,);
      outcomesByCheck[item.index]?.push(outcome,);
      endByCheck[item.index] = performance.now();
      return undefined;
    },);
  }, buildPromise.then(function afterBuild(): undefined {
    return undefined;
  },),);
  await Promise.all([
    ...nodeWork,
    pantsChain,
  ],);
  /**
   One result per check, in table order.
   */
  const results = await Promise.all(checks.map(async function resultOf(check: table.QuickCheck, index: number,): Promise<QuickCheckResult> {
    if (!selectedNames.has(check.name,)) {
      return {
        name: check.name,
        status: 'not-needed',
        seconds: 0,
        reasons: [],
      };
    }
    /**
     What each command of this check answered.
     */
    const outcomes = outcomesByCheck[index] ?? [];
    if (outcomes.length === 0) {
      return {
        name: check.name,
        status: 'cannot-start',
        seconds: 0,
        reasons: ['no command to run for this check',],
      };
    }
    /**
     Whether a command of the check could not start.
     */
    const cannotStart = outcomes.some(function cannotStartOf(outcome: CommandOutcome,): boolean {
      return outcome[1].startErrorCode !== undefined;
    },);
    /**
     Whether a command of the check ran and refused.
     */
    const failed = outcomes.some(function redOf(outcome: CommandOutcome,): boolean {
      return isRedOutcome(outcome,);
    },);
    /**
     The lines to print under the check's result line.
     */
    const reasons: string[] = [];
    if (cannotStart || failed) {
      for (const outcome of outcomes) {
        if (!isRedOutcome(outcome,)) continue;
        reasons.push(`$ ${outcome[0].join(' ',)}`,);
        if (outcome[1].startErrorCode !== undefined) {
          reasons.push(`could not start ${outcome[0][0] ?? ''}: ${outcome[1].startErrorCode}`,);
          continue;
        }
        reasons.push(...whyLinesOf(`${outcome[1].stdout}${outcome[1].stderr}`,),);
      }
      /**
       The whole output file's path, relative to the repository root.
       */
      const relative = `${OUTPUT_FOLDER}/${String(index,)}.log`;
      await nodeFileSystem.mkdir(
        `${root}/${OUTPUT_FOLDER}`,
        { recursive: true, },
      );
      await nodeFileSystem.writeFile(
        `${root}/${relative}`,
        outcomes
          .map(function textOf(outcome: CommandOutcome,): string {
            return `$ ${outcome[0].join(' ',)}\n${outcome[1].stdout}${outcome[1].stderr}`;
          },)
          .join('\n',),
      );
      reasons.push(`whole output: ${relative}`,);
    }
    /**
     The check's whole run in seconds, rounded to tenths.
     */
    const seconds = Math.round(
      (((endByCheck[index] ?? 0) - (beginByCheck[index] ?? 0)) / MILLISECONDS_PER_SECOND) * 10,
    ) / 10;
    return {
      name: check.name,
      status: cannotStart ? 'cannot-start' : failed ? 'failed' : 'passed',
      seconds,
      reasons,
    };
  },),);
  return {
    results,
    failed: results.some(function isRed(result: QuickCheckResult,): boolean {
      return (result.status === 'failed') || (result.status === 'cannot-start');
    },),
  };
}

//endregion Choosing and running the checks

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
   The commit the caller named with `--base`, or an empty string when it named none.
   */
  const requested = requestedBaseOf(args,);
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
   Every check's result and whether any check was red.
   */
  const outcome = await runQuickChecks({
    checks: table.QUICK_CHECKS,
    change,
    root,
    runProgram: runCaptured,
  },);
  for (const result of outcome.results) {
    /**
     The seconds column's text, or a dash when the check did not run.
     */
    const secondsText = result.status === 'not-needed'
      ? '-'
      : `${result.seconds.toFixed(1,)}s`;
    console.log(`${statusWordOf(result.status,)} ${secondsText} ${result.name}`,);
    for (const reason of result.reasons) {
      console.log(`  ${reason}`,);
    }
  }
  if (outcome.failed) process.exitCode = 1;
}

//endregion The entry

if (import.meta.main) {
  try {
    await main(process.argv.slice(2,),);
  }
  catch (error) {
    console.error(`quick checks: ${String(error,)}`,);
    process.exitCode = 1;
  }
}
