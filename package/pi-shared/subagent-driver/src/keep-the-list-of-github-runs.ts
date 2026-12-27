#!/usr/bin/env node
/**
 `keep-the-list-of-github-runs`: asks GitHub for this repository's newest runs once for every session and agent, and keeps
 one shared list of them up to date under the user's state folder. See `README.md` for the options.

 A run that is not over is followed until it is, also when newer runs push it off GitHub's first page. An ask that fails is
 logged and the next one goes on, so a refusal or an outage delays the list rather than ending this command. The file is
 replaced whole, so a reader never sees half of it.

 @module
 */

import {
  argv,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  DEFAULT_GITHUB_REPOSITORY,
  DEFAULT_SECONDS_BETWEEN_ASKS,
  MAX_FOLLOWED_GITHUB_RUNS,
  MAX_KEPT_GITHUB_RUNS,
  askGithubFor,
  defaultGithubRunsListFile,
  githubRunFromAnswer,
  githubRunLineOf,
  githubRunLineWithState,
  githubRunStateOfLine,
  parseGithubRunsList,
  readGithubRunsListOrNothing,
  writeGithubRunsList,
  type GithubRun,
} from './github-runs-list.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  type RequiredOption,
  requiredSeconds,
  requiredText,
} from './required-option-values.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which its usage line starts with.
 */
const COMMAND = 'keep-the-list-of-github-runs';

/**
 How many characters of a failed ask's explanation a log line keeps.
 */
const LOG_FAILURE_CHARACTERS: number = 300;

/**
 The command's command line, for the error message.
 */
const USAGE = `${COMMAND} [--repository=<owner/name>] [--file=<file>] [--seconds-between-asks=<n>]`;

/**
 A command line this command cannot use.
 */
export class KeepGithubRunsOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'KeepGithubRunsOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw keepGithubRunsOptionsErrorOf('--file needs a value',);
 ```
 */
function keepGithubRunsOptionsErrorOf(message: string,): Error {
  return new KeepGithubRunsOptionsError(message,);
}

/**
 Describes one option for the shared readers that refuse it.

 @param value - the option's value as the parser read it

 @param name - the option's name without its leading dashes

 @returns what a reader of an option needs to refuse it

 @example
 ```ts
 const option = optionOf({ value: '/state/runs.txt', name: 'file', });
 ```
 */
function optionOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): RequiredOption {
  return {
    value,
    name,
    usage: USAGE,
    errorOf: keepGithubRunsOptionsErrorOf,
  };
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exit(0,);
}

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

/**
 What the option parser read.
 */
let values: Readonly<Record<string, unknown>>;
try {
  const parsed = parseCommandLine({
    commandLine: words,
    options: {
      repository: { type: 'string', },
      file: { type: 'string', },
      'seconds-between-asks': { type: 'string', },
    },
    usage: USAGE,
    errorOf: keepGithubRunsOptionsErrorOf,
  },);
  values = parsed.values;
}
catch (error) {
  if (error instanceof KeepGithubRunsOptionsError) {
    throw error;
  }
  throw new KeepGithubRunsOptionsError(
    `${String(error,)}\nUsage: ${USAGE}`,
    { cause: error, },
  );
}

/**
 The repository whose runs are listed.
 */
const repository = (values.repository === undefined)
  ? DEFAULT_GITHUB_REPOSITORY
  : requiredText(optionOf({
    value: values.repository,
    name: 'repository',
  },),);

/**
 The shared list's file.
 */
const file = (values.file === undefined)
  ? defaultGithubRunsListFile()
  : requiredText(optionOf({
    value: values.file,
    name: 'file',
  },),);

/**
 Seconds between two asks of GitHub.
 */
const secondsBetweenAsks = (values['seconds-between-asks'] === undefined)
  ? DEFAULT_SECONDS_BETWEEN_ASKS
  : requiredSeconds(optionOf({
    value: values['seconds-between-asks'],
    name: 'seconds-between-asks',
  },),);

/**
 The API folder of the repository.
 */
const repositoryPath = `repos/${repository}/`;

/**
 Every run line this command holds, by its number, including runs that were pushed off GitHub's first page.
 */
const lines = new Map<number, string>();

/**
 What the list held when this command started, so the runs in it are told over even before the first answer.
 */
const shown = await readGithubRunsListOrNothing({ file, },);
if (shown !== undefined) {
  for (const [id, line,] of parseGithubRunsList({ shown, },).runs) {
    lines.set(
      id,
      line,
    );
  }
}

/**
 Extracts the runs a first-page answer lists.

 @param answer - what `gh api` answered

 @returns the workflow runs the answer holds

 @throws Error when the answer holds no list of workflow runs

 @example
 ```ts
 const runs = workflowRunsIn({ workflow_runs: [], });
 ```
 */
function workflowRunsIn(answer: unknown,): readonly GithubRun[] {
  /**
   The answer's `workflow_runs` field, read as anything because GitHub's JSON is not checked here.
   */
  const runs = ((typeof answer) === 'object') && (answer !== null) && ('workflow_runs' in answer)
    ? answer.workflow_runs
    : undefined;
  if (!Array.isArray(runs,)) {
    throw new Error('gh api answered no workflow_runs list',);
  }
  return runs.map(function runOf(value,) {
    return githubRunFromAnswer(value,);
  },);
}

/**
 Takes one ask of GitHub, updates the held lines and writes the list whole.

 @returns nothing once the list is written, or once a failed ask has been logged

 @example
 ```ts
 await oneAsk();
 ```
 */
async function oneAsk(): Promise<void> {
  try {
    /**
     Every run number GitHub's first page named this time.
     */
    const seen = new Set<number>();
    /**
     The newest runs GitHub listed on its first page.
     */
    const answered = await askGithubFor({ path: `${repositoryPath}actions/runs?per_page=100`, },);
    for (const run of workflowRunsIn(answered,)) {
      seen.add(run.id,);
      lines.set(
        run.id,
        githubRunLineOf({ run, },),
      );
    }
    /**
     Runs this command holds that are not over and were pushed off the first page, at most a page's worth of asks.
     */
    const followed = [...lines,]
      .filter(function notSeenAndNotOver(entry,) {
        return (!seen.has(entry[0],))
          && (githubRunStateOfLine({ line: entry[1], },).status !== 'completed');
      },)
      .slice(
        0,
        MAX_FOLLOWED_GITHUB_RUNS,
      );
    for (const [id, previous,] of followed) {
      try {
        /**
         The run as GitHub answered its own ask.
         */
        const answeredRun = await askGithubFor({ path: `${repositoryPath}actions/runs/${String(id,)}`, },);
        const run = githubRunFromAnswer(answeredRun,);
        lines.set(
          id,
          githubRunLineOf({ run, },),
        );
      }
      catch (error) {
        // The run's ask failed, so the line says its conclusion is unknown and the next ask goes on.
        lines.set(
          id,
          githubRunLineWithState({
            line: previous,
            status: 'completed',
            conclusion: 'unknown',
          },),
        );
        console.error(`run ${String(id,)} could not be read: ${String(error,).slice(
          0,
          LOG_FAILURE_CHARACTERS,
        )}`,);
      }
    }
    /**
     The earliest runs past the number the list keeps, newest first.
     */
    const kept = [...lines,]
      .toSorted(function newestFirst(left, right,) {
        return right[0] - left[0];
      },)
      .slice(
        0,
        MAX_KEPT_GITHUB_RUNS,
      );
    lines.clear();
    for (const [id, line,] of kept) {
      lines.set(
        id,
        line,
      );
    }
    await writeGithubRunsList({
      file,
      lines: kept.map(function lineOf(entry,) {
        return entry[1];
      },),
      askedAt: new Date()
        .toISOString(),
    },);
  }
  catch (error) {
    // A failed ask is logged and the next one goes on, so an outage delays the list rather than ending its writer.
    console.error(`asking GitHub for runs failed: ${String(error,).slice(
      0,
      LOG_FAILURE_CHARACTERS,
    )}`,);
  }
}

/* oxlint-disable eslint/no-await-in-loop -- one ask, a wait, then the next ask: the wait is what keeps the command from
   spending the account's calls, and a promise per ask would ask GitHub in a tight loop. See doc/lint/sequential-awaits.md. */
for (;;) {
  await oneAsk();
  await wait(secondsBetweenAsks * MILLISECONDS_PER_SECOND,);
}
/* oxlint-enable eslint/no-await-in-loop */
