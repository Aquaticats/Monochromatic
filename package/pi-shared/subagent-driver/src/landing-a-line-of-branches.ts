/**
 A line of landings: each settings file in the order the caller gave them, one after another, its output kept in a `.log` file
 beside the specification, its merge under the shared lock, and its `after` commands run in the main checkout once it landed.
 The summary lines keep the words the scratch script printed.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  isAbsolute,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type LandingContext,
  type LandingOutcome,
  landOneBranch,
} from './landing-one-branch.ts';
import {
  timedLineOf,
  withoutTerminalColors,
} from './landing-report.ts';
import {
  type LandingSettings,
  parseLandingSettings,
} from './landing-settings.ts';

/**
 How much of a failed landing's log the summary prints.
 */
const FAILURE_EXCERPT_CHARACTERS = 1_500;

/**
 How many characters one failed line of that excerpt keeps.
 */
const FAILURE_LINE_CHARACTERS = 260;

/**
 How many trailing characters of an `after` command's words the line shows.
 */
const AFTER_COMMAND_CHARACTERS = 110;

/**
 How many trailing characters of an `after` command's output the line shows.
 */
const AFTER_OUTPUT_CHARACTERS = 220;

/**
 Says whether a line of a failed landing's log names a failure, as the scratch script selected them.

 @param line - one line of the log

 @returns whether the summary's excerpt quotes it

 @example
 ```ts
 const names = namesAFailureLine('2026-12-18T12:00:00-05:00 RED, no issue touched: [x]',);
 ```
 */
function namesAFailureLine(line: string,): boolean {
  if (line.includes('RED',) || line.includes('NOT',)
    || line.includes('STOPPED',)
    || line.includes('rror',)
    || line.includes('conflict',)
    || line.includes('could not be removed',)) {
    return true;
  }
  /**
   Where ` exit ` appears in the line.
   */
  const exitAt = line.indexOf(' exit ',);
  if (exitAt === (-1)) {
    return false;
  }
  /**
   The first character after ` exit `, which is nonzero for a failed check.
   */
  const statusDigit = line.charAt(exitAt + ' exit '.length,);
  return (statusDigit >= '1') && (statusDigit <= '9');
}

/**
 Reads a specification file and its settings, naming a read or parse failure instead of throwing.

 @param file - the specification's path

 @returns the settings, or the failure's text

 @example
 ```ts
 const read = await specificationOrProblem('/state/one.json');
 ```
 */
async function specificationOrProblem(file: string,): Promise<{
  readonly settings?: LandingSettings;
  readonly problem?: string;
}> {
  try {
    return { settings: parseLandingSettings({ text: await readFile(
      file,
      { encoding: 'utf8', },
    ), },), };
  }
  catch (error) {
    return { problem: caughtValueText(error,), };
  }
}

/**
 Runs one specification's landing and answers what it ended with, naming a thrown refusal in the log.

 @param settings - the specification's settings
 
 @param context - the landing context
 
 @param appendLog - where the landing's lines go

 @returns what the landing ended with

 @example
 ```ts
 const outcome = await outcomeOfLanding({ settings, context, appendLog, });
 ```
 */
async function outcomeOfLanding({
  settings,
  context,
  appendLog,
}: {
  readonly settings: LandingSettings;
  readonly context: LandingContext;
  readonly appendLog: (line: string) => void;
},): Promise<LandingOutcome> {
  try {
    return await landOneBranch({
      settings,
      context: {
        ...context,
        report: appendLog,
        errorReport: appendLog,
      },
    },);
  }
  catch (error) {
    appendLog(`${caughtValueText(error,)}\n`,);
    return {
      status: 1,
      landed: false,
      red: false,
    };
  }
}

/**
 Lands one specification, keeping its log and answering whether it landed, whether a check was red, and its `after` commands.

 @param specification - the specification and the landing context
 
 @param context - one of the fields the request names.

 @returns whether it landed, whether a check was red, its log and its `after` commands

 @example
 ```ts
 const done = await landOneSpecification({ specification: 'one.json', context, });
 ```
 */
async function landOneSpecification({
  specification,
  context,
}: {
  readonly specification: string;
  readonly context: LandingContext;
},): Promise<{
  readonly landed: boolean;
  readonly red: boolean;
  readonly checksNotRun?: string;
  readonly settlementFailure?: string;
  readonly worktreeLeft?: string;
  readonly log: string;
  readonly after: readonly (readonly string[])[];
}> {
  /**
   The specification's path, as the scratch script read it from its own folder.
   */
  const file = isAbsolute(specification,)
    ? specification
    : join(
      context.stateFolder,
      specification,
    );
  /**
   The landing's log lines, written beside the specification.
   */
  const logLines: string[] = [];
  /**
   Appends a line to the log, ending it with a newline when the line has none.

   @param line - the line to append
   */
  function appendLog(line: string,): void {
    logLines.push(line.endsWith('\n',) ? line : `${line}\n`,);
  }
  /**
   What the specification file held, or why it could not be read.
   */
  const read = await specificationOrProblem(file,);
  /**
   The settings the specification file held, when it parsed.
   */
  const { settings, } = read;
  /**
   The commands to run in the main checkout after this landing, when it landed green.
   */
  const after = settings?.after ?? [];
  /**
   What the landing ended with, or a landing that never started when the specification could not be read.
   */
  const outcome = settings === undefined
    ? {
      status: 1,
      landed: false,
      red: false,
    }
    : await outcomeOfLanding({
      settings,
      context,
      appendLog,
    },);
  if (settings === undefined) {
    appendLog(`${read.problem ?? 'the specification could not be read'}\n`,);
  }
  /**
   The log's text.
   */
  const log = logLines.join('',);
  await writeFile(
    file.replaceAll(
      '.json',
      '.log',
    ),
    log,
    { encoding: 'utf8', },
  );
  return {
    landed: outcome.landed,
    red: outcome.red,
    ...((outcome.checksNotRun === undefined) ? {} : { checksNotRun: outcome.checksNotRun, }),
    ...((outcome.settlementFailure === undefined) ? {} : { settlementFailure: outcome.settlementFailure, }),
    ...((outcome.worktreeLeft === undefined) ? {} : { worktreeLeft: outcome.worktreeLeft, }),
    log,
    after,
  };
}

/**
 Lands each settings file of a line in turn.

 @param specifications - the specification names and the landing context
 
 @param context - one of the fields the request names.

 @returns the process status, zero once the line ends, one when any specification did not land green

 @example
 ```ts
 const status = await landSpecificationsInLine({ specifications: ['one.json'], context, });
 ```
 */
export async function landSpecificationsInLine({
  specifications,
  context,
}: {
  readonly specifications: readonly string[];
  readonly context: LandingContext;
},): Promise<number> {
  /**
   The specifications that did not land, in order.
   */
  const left: string[] = [];
  /**
   The specifications that landed on main while a check after the merge stayed red, in order.
   */
  const redLanded: string[] = [];
  /**
   The specifications that landed on main while the checks after the merge did not run, each with its reason, in order.
   */
  const checksNotRunLanded: string[] = [];
  /**
   The specifications that landed green on main while a `gh` issue settlement failed, each with its reason, in order.
   */
  const settlementFailedLanded: string[] = [];
  /**
   The specifications whose landing left a checks worktree standing, each with the worktree, in order.
   */
  const worktreeLeftBehind: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- a line lands one branch after another, because each landing changes main and the
     next one's checks and worktree removal read what it left; the `after` commands of one landing also run in order. See
     doc/lint/sequential-awaits.md. */
  for (const specification of specifications) {
    /**
     What this specification's landing did.
     */
    const done = await landOneSpecification({
      specification,
      context,
    },);
    /**
     The summary word for this specification, keeping `RED` as the verdict of a landed branch whose post-merge check failed.
     */
    const summary = done.landed
      ? (done.checksNotRun !== undefined
        ? `LANDED, CHECKS NOT RUN: the branch is on main and its checks were not run: ${done.checksNotRun}`
        : (done.red
          ? `LANDED, RED: the branch is on main and a check after the merge is red${(done.worktreeLeft === undefined) ? '' : `; checks worktree left behind: ${done.worktreeLeft}`}`
          : (done.settlementFailure !== undefined
            ? `LANDED, ISSUE SETTLEMENT FAILED: the branch is on main and its issues were not all settled: ${done.settlementFailure}${(done.worktreeLeft === undefined) ? '' : `; checks worktree left behind: ${done.worktreeLeft}`}`
            : ((done.worktreeLeft === undefined)
              ? 'LANDED'
              : `LANDED, CHECKS WORKTREE LEFT: the branch is on main and its checks worktree could not be removed: ${done.worktreeLeft}`))))
      : 'DID NOT LAND';
    context.report(`${timedLineOf({ line: `${specification} ${summary}`, },)}\n`,);
    if (!done.landed) {
      left.push(specification,);
    }
    else if (done.red) {
      redLanded.push(specification,);
    }
    else if (done.checksNotRun !== undefined) {
      checksNotRunLanded.push(`${specification} (${done.checksNotRun})`,);
    }
    else if (done.settlementFailure !== undefined) {
      settlementFailedLanded.push(`${specification} (${done.settlementFailure})`,);
    }
    if (done.worktreeLeft !== undefined) {
      worktreeLeftBehind.push(`${specification} (${done.worktreeLeft})`,);
    }
    if ((!done.landed)
      || done.red
      || (done.checksNotRun !== undefined)
      || (done.settlementFailure !== undefined)
      || (done.worktreeLeft !== undefined)) {
      /**
       The log's own lines that name a failure, cut to the excerpt width.
       */
      const excerpt = done.log
        .split('\n',)
        .filter(namesAFailureLine,)
        .map(function shortened(line,) {
          return line.slice(
            0,
            FAILURE_LINE_CHARACTERS,
          );
        },)
        .join('\n',)
        .slice(-FAILURE_EXCERPT_CHARACTERS,);
      if (excerpt !== '') {
        context.report(`${excerpt}\n`,);
      }
      continue;
    }
    for (const command of done.after) {
      /**
       What the command answered.
       */
      const answered = await context.run({
        command: command[0] ?? '',
        words: command.slice(1,),
        folder: context.checkoutFolder,
        environment: { NODE_OPTIONS: '', },
        timeoutMilliseconds: context.checkTimeoutMilliseconds,
      },);
      /**
       What it printed, without terminal colour codes.
       */
      const outputText = withoutTerminalColors(`${answered.stdout}${answered.stderr}${(answered.problem === undefined) ? '' : `\n${answered.problem}`}`,)
        .trim();
      /**
       The output's trailing characters with line breaks joined for the one line.
       */
      const outputTail = outputText.slice(-AFTER_OUTPUT_CHARACTERS,)
        .replaceAll(
        '\n',
        ' / ',
        );
      /**
       The command's own words, cut to their trailing characters.
       */
      const commandTail = command.join(' ',)
        .slice(-AFTER_COMMAND_CHARACTERS,);
      context.report(`${timedLineOf({ line: `  after it: ${commandTail} exit ${String(answered.status,)} | ${outputTail}`, },)}\n`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The closing line's list of specifications that did not land.
   */
  const notLanded = (left.length === 0) ? 'none' : left.join(', ',);
  /**
   The closing line's parts: what did not land, and each landed verdict that stopped short of green.
   */
  const closingParts = [`did not land: ${notLanded}`];
  if (redLanded.length > 0) {
    closingParts.push(`landed on main with RED checks: ${redLanded.join(', ',)} (the branch is on main and a check after the merge is red)`);
  }
  if (checksNotRunLanded.length > 0) {
    closingParts.push(`landed on main with checks not run: ${checksNotRunLanded.join(', ',)} (the branch is on main and its checks were not run)`);
  }
  if (settlementFailedLanded.length > 0) {
    closingParts.push(`landed on main with issue settlement failed: ${settlementFailedLanded.join(', ',)} (the branch is on main and its issues were not all settled)`);
  }
  if (worktreeLeftBehind.length > 0) {
    closingParts.push(`landed on main with checks worktree left: ${worktreeLeftBehind.join(', ',)} (the branch is on main and its checks worktree could not be removed)`);
  }
  context.report(`${timedLineOf({ line: closingParts.join('; ',), },)}\n`,);
  return ((left.length > 0) || (redLanded.length > 0)
    || (checksNotRunLanded.length > 0)
    || (settlementFailedLanded.length > 0)
    || (worktreeLeftBehind.length > 0)) ? 1 : 0;
}
