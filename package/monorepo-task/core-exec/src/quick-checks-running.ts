/**
 Choosing the quick checks a change calls for, running their commands side by side and printing what each ended as.

 @module
 */

import * as nodeFileSystem from 'node:fs/promises';

import { anyPathMatches, } from './ci-push-checks-paths.ts';
import { LINT_CHANGED_FILES_ONLY, } from './ci-push-checks-types.ts';
import { whyLinesOf, } from './quick-checks-why-lines.ts';
import type * as stepSupport from './github-actions-step-support.ts';
import type * as table from './quick-checks-table.data.ts';

//region The shapes

/**
 What one check ended as: passed, failed, a program that could not start, not judged, or a check no changed path called
 for.
 */
export type QuickCheckStatus = 'passed' | 'failed' | 'cannot-start' | 'not-judged' | 'not-needed';

/**
 What one program run answered.
 */
export type QuickCheckProgramResult = stepSupport.ProgramResult;

/**
 One request to run a program, as the step support runner takes it.
 */
export type RunProgramRequest = stepSupport.ProgramRequest;

/**
 What runs one program for the quick-checks command; a unit test injects a stand-in runner here.
 */
export type RunProgram = (request: stepSupport.ProgramRequest,) => Promise<QuickCheckProgramResult>;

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
 One command's answer, with the command line that was run.
 */
type CommandOutcome = QuickCheckProgramResult & {
  /**
   The command words, joined by spaces, as the report prints them again.
   */
  readonly commandLine: string;
};

/**
 One command line to run, with the table index of the check that runs it.
 */
type RunItem = {
  /**
   The table index of the check that runs the command.
   */
  readonly index: number;
  /**
   The command words.
   */
  readonly command: table.Command;
};

//endregion The shapes

//region The words and numbers the report uses

/**
 How many milliseconds make one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The exit status a check ends with when it could not judge the change and left the question to GitHub.
 */
export const NOT_JUDGED_STATUS = 2;

/**
 The sign that nothing is built first because no selected check reads built output.
 */
const NO_BUILD: unique symbol = Symbol('runQuickChecks builds nothing first, because no selected check names a target in buildsFirst',);

/**
 The words before the targets that are built before the checks that read what they write.
 */
const BUILD_TARGETS: table.Command = [
  'pants',
  '--no-pantsd',
  'export-codegen',
];

//endregion The words and numbers the report uses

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
    const { calledBy, } = check;
    if ((typeof calledBy) === 'function') return await calledBy(change,);
    for (const path of change.paths) {
      if (anyPathMatches({
        path,
        patterns: calledBy,
      },)) return true;
    }
    return false;
  },),);
  /**
   The checks that run, in table order.
   */
  const chosenChecks: table.QuickCheck[] = [];
  for (const [index, check,] of checks.entries()) {
    if (wanted[index] === true) chosenChecks.push(check,);
  }
  return chosenChecks;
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
  return (outcome.startErrorCode !== undefined) || (outcome.status !== 0);
}

/**
 Run every check the change calls for, naming the rest as not needed, and answer each one's result.

 @param checks - the quick-checks table

 @param change - what the change touches and holds

 @param root - the repository root

 @param runProgram - the program runner

 @param workflowTestFiles - the Git listing of the core-exec tests that name the workflow folders

 @param onCheckRed - receives each red check's result as soon as the check ends, after its whole output is written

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
  workflowTestFiles,
  onCheckRed,
}: {
  readonly checks: readonly table.QuickCheck[];
  readonly change: table.Change;
  readonly root: string;
  readonly runProgram: RunProgram;
  readonly workflowTestFiles?: () => Promise<readonly string[]>;
  readonly onCheckRed?: (result: QuickCheckResult,) => Promise<void>;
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
  const commandsByCheck = await Promise.all(checks.map(async function commandsOf(check: table.QuickCheck,): Promise<readonly table.Command[]> {
    if (!selectedNames.has(check.name,)) return [];
    /**
     The command lines the row names.
     */
    const { runs, } = check;
    if ((typeof runs) !== 'function') return runs;
    if (workflowTestFiles === undefined) return [];
    return await runs(workflowTestFiles,);
  },),);
  /**
   One command line of one check, run as it is asked.

   @param command - the command words

   @returns the command line and what the program answered
   */
  async function runCommand(command: table.Command,): Promise<CommandOutcome> {
    /**
     The program's name.
     */
    const [file = '', ...args] = command;
    /**
     What the program answered.
     */
    const result = await run({
      file,
      args,
      cwd: root,
      env: {
        SINCE: change.base,
        [LINT_CHANGED_FILES_ONLY]: '1',
      },
    },);
    return {
      ...result,
      commandLine: command.join(' ',),
    };
  }
  /**
   The targets the selected checks need built, each once.
   */
  const targetsToBuild = new Set(selected.flatMap(function targetOf({ buildsFirst, },): readonly string[] {
    return (buildsFirst === undefined) ? [] : [buildsFirst,];
  },),);
  /**
   What the one build of them all ends as, started beside the first node checks, or the no-build sign.
   */
  const buildPromise: Promise<CommandOutcome | typeof NO_BUILD> = (targetsToBuild.size === 0)
    ? Promise.resolve(NO_BUILD,)
    : runCommand([
      ...BUILD_TARGETS,
      ...targetsToBuild,
    ],);
  /**
   One command line to run, with the index of the check that runs it.
   */
  const items: RunItem[] = [];
  for (const [index, commands,] of commandsByCheck.entries()) {
    for (const command of commands) {
      items.push({
        index,
        command,
      },);
    }
  }
  /**
   What each check's commands answered, by table index.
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
   How many commands of each check have not ended yet.
   */
  const remainingByCheck = commandsByCheck.map(function count(commands: readonly table.Command[],): number {
    return commands.length;
  },);
  /**
   One result promise per check, resolved as soon as that check's commands end.
   */
  const resultsByCheck = checks.map(function resultPromise() {
    return Promise.withResolvers<QuickCheckResult>();
  },);
  /**
   One check's result, after its commands ended.

   @param check - the check in the table

   @param index - the check's place in the table

   @returns what the check ended as
   */
  async function resultOf({
    check,
    index,
  }: {
    readonly check: table.QuickCheck;
    readonly index: number
  },): Promise<QuickCheckResult> {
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
      return outcome.startErrorCode !== undefined;
    },);
    /**
     Whether a command of the check ran and refused.
     */
    const failed = outcomes.some(function redOf(outcome: CommandOutcome,): boolean {
      return isRedOutcome(outcome,) && (outcome.status !== check.notJudgedStatus);
    },);
    /**
     Whether a command of the check said it could not judge the change.
     */
    const notJudged = (check.notJudgedStatus !== undefined)
      && outcomes.some(function notJudgedOf(outcome: CommandOutcome,): boolean {
        return (outcome.startErrorCode === undefined) && (outcome.status === check.notJudgedStatus);
      },);
    /**
     The lines to print under the check's result line.
     */
    const reasons: string[] = [];
    if (cannotStart || failed) {
      for (const outcome of outcomes) {
        if ((!isRedOutcome(outcome,)) || (outcome.status === check.notJudgedStatus)) continue;
        reasons.push(`$ ${outcome.commandLine}`,);
        if (outcome.startErrorCode !== undefined) {
          reasons.push(`could not start: ${outcome.startErrorCode === 'EAGAIN' ? 'the computer refused to start another program (EAGAIN)' : outcome.startErrorCode}`,);
          continue;
        }
        /**
         What the program wrote to both streams.
         */
        const text = `${outcome.stdout}${outcome.stderr}`;
        reasons.push(...whyLinesOf(text,),);
      }
      /**
       The whole output file's path, relative to the repository root.
       */
      const relative = `.cache/quick-checks/${String(index,)}.log`;
      await nodeFileSystem.mkdir(
        `${root}/.cache/quick-checks`,
        { recursive: true, },
      );
      /**
       The whole output of the check's commands.
       */
      const text = outcomes
        .map(function textOf(outcome: CommandOutcome,): string {
          return `$ ${outcome.commandLine}\n${outcome.stdout}${outcome.stderr}`;
        },)
        .join('\n',);
      await nodeFileSystem.writeFile(
        `${root}/${relative}`,
        text,
      );
      reasons.push(`whole output: ${relative}`,);
    }
    else if (notJudged) {
      for (const outcome of outcomes) {
        if ((outcome.startErrorCode === undefined) && (outcome.status === check.notJudgedStatus)) {
          reasons.push(...whyLinesOf(`${outcome.stdout}${outcome.stderr}`,),);
        }
      }
    }
    /**
     The check's whole run in seconds, rounded to tenths.
     */
    const seconds = Math.round(
      (((endByCheck[index] ?? 0) - (beginByCheck[index] ?? 0)) / MILLISECONDS_PER_SECOND) * 10,
    ) / 10;
    return {
      name: check.name,
      status: cannotStart ? 'cannot-start' : failed ? 'failed' : notJudged ? 'not-judged' : 'passed',
      seconds,
      reasons,
    };
  }
  /**
   Resolves one check's result and hands a red one to the callback, after its whole output is written.

   @param index - the check's place in the table
   */
  async function finishCheck(index: number,): Promise<void> {
    /**
     The check at this place in the table.
     */
    const check = checks[index];
    if (check === undefined) return;
    /**
     What this check ended as.
     */
    const result = await resultOf({
      check,
      index,
    },);
    if (((result.status === 'failed') || (result.status === 'cannot-start')) && (onCheckRed !== undefined)) {
      await onCheckRed(result,);
    }
    resultsByCheck[index]
      ?.resolve(result,);
  }
  /**
   Records one command's answer and resolves the check when it was its last command.

   @param index - the check's place in the table

   @param outcome - what the command answered
   */
  async function commandEnded({
    index,
    outcome,
  }: {
    readonly index: number;
    readonly outcome: CommandOutcome
  },): Promise<void> {
    outcomesByCheck[index]
      ?.push(outcome,);
    endByCheck[index] = performance.now();
    remainingByCheck[index] = (remainingByCheck[index] ?? 0) - 1;
    if ((remainingByCheck[index] ?? 0) <= 0) await finishCheck(index,);
  }
  /**
   One node command, started at once beside the Pants chain.

   @param item - the command line and the check that runs it
   */
  async function runNodeCommand(item: RunItem,): Promise<void> {
    /**
     The table index of the check that runs the command.
     */
    const { index, } = item;
    /**
     The command words.
     */
    const { command, } = item;
    /**
     What this check's commands answered so far.
     */
    const list = outcomesByCheck[index];
    if (list === undefined) return;
    /**
     When this command started, on a monotonic clock.
     */
    const begin = performance.now();
    if (beginByCheck[index] === 0) beginByCheck[index] = begin;
    /**
     The check that runs the command.
     */
    const row = checks[index];
    if (row === undefined) return;
    if (row.buildsFirst !== undefined) {
      /**
       What the build answered.
       */
      const buildOutcome = await buildPromise;
      if ((buildOutcome !== NO_BUILD) && isRedOutcome(buildOutcome,)) {
        list.push(buildOutcome,);
        endByCheck[index] = performance.now();
        remainingByCheck[index] = 0;
        await finishCheck(index,);
        return;
      }
    }
    /**
     What the node command answered.
     */
    await commandEnded({
      index,
      outcome: await runCommand(command,),
    },);
  }
  /**
   The promises of the node commands, all started at once.
   */
  const nodeWork: Promise<void>[] = [];
  for (const item of items) {
    /**
     The command words of this item.
     */
    const { command, } = item;
    if (command[0] === 'node') nodeWork.push(runNodeCommand(item,),);
  }
  for (const [index, remaining,] of remainingByCheck.entries()) if (remaining === 0) void finishCheck(index,);
  /* oxlint-disable eslint/no-await-in-loop -- Pants commands share one store and lock, so they run one after another. */
  await buildPromise;
  for (const item of items) {
    /**
     The command words of this item.
     */
    const { command, } = item;
    if (command[0] !== 'pants') continue;
    /**
     The table index of the check that runs the command.
     */
    const { index, } = item;
    /**
     What this check's commands answered so far.
     */
    const list = outcomesByCheck[index];
    if (list === undefined) continue;
    /**
     When this command started, on a monotonic clock.
     */
    const begin = performance.now();
    if (beginByCheck[index] === 0) beginByCheck[index] = begin;
    /**
     What the Pants command answered.
     */
    await commandEnded({
      index,
      outcome: await runCommand(command,),
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  await Promise.all(nodeWork,);
  /**
   One result per check in table order.
   */
  const results = await Promise.all(resultsByCheck.map(function resultOfCheck(deferred,) {
    return deferred.promise;
  },),);
  return {
    results,
    failed: results.some(function isRed(result: QuickCheckResult,): boolean {
      return (result.status === 'failed') || (result.status === 'cannot-start');
    },),
  };
}

//endregion Choosing and running the checks
