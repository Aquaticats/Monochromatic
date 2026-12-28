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
  NO_GITHUB_RUNS_LIST,
  defaultGithubRunsListFile,
  githubRunLineOf,
  githubRunLineWithState,
  githubRunStateOfLine,
  parseGithubRunsList,
  readGithubRunsListOrNothing,
  writeGithubRunsList,
} from './github-runs-list.ts';
import {
  askGithubFor,
  githubRunFromAnswer,
  type GithubRun,
} from './github-run-answer.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { isRecord, } from './read-pi-fields.ts';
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

parseCommandLine({
  commandLine: words,
  options: {
    repository: { type: 'string', },
    file: { type: 'string', },
    'seconds-between-asks': { type: 'string', },
  },
  usage: USAGE,
  errorOf: keepGithubRunsOptionsErrorOf,
},);

/**
 The repository option as the caller wrote it.
 */
const repositoryGiven = optionIn({
  commandLine: words,
  option: '--repository=',
},);

/**
 The repository whose runs are listed.
 */
const repository = (repositoryGiven === '')
  ? DEFAULT_GITHUB_REPOSITORY
  : requiredText(optionOf({
    value: repositoryGiven,
    name: 'repository',
  },),);

/**
 The file option as the caller wrote it.
 */
const fileGiven = optionIn({
  commandLine: words,
  option: '--file=',
},);

/**
 The shared list's file.
 */
const file = (fileGiven === '')
  ? defaultGithubRunsListFile()
  : requiredText(optionOf({
    value: fileGiven,
    name: 'file',
  },),);

/**
 The seconds-between-asks option as the caller wrote it.
 */
const secondsBetweenAsksGiven = optionIn({
  commandLine: words,
  option: '--seconds-between-asks=',
},);

/**
 Seconds between two asks of GitHub.
 */
const secondsBetweenAsks = (secondsBetweenAsksGiven === '')
  ? DEFAULT_SECONDS_BETWEEN_ASKS
  : requiredSeconds(optionOf({
    value: secondsBetweenAsksGiven,
    name: 'seconds-between-asks',
  },),);

/**
 What `gh api` prints in its error about a run that GitHub does not have: `gh: Not Found (HTTP 404)`.
 */
const NO_SUCH_RUN = 'HTTP 404';

/**
 The API folder of the repository.
 */
const repositoryPath = `repos/${repository}/`;

/**
 One run's number and the line the list holds for it.
 */
type GithubRunEntry = readonly [
  number,
  string,
];

/**
 Every run line this command holds, by its number, including runs that were pushed off GitHub's first page.
 */
const lines = new Map<number, string>();

/**
 What the list held when this command started, so the runs in it are told over even before the first answer.
 */
const shown = await readGithubRunsListOrNothing({ file, },);
if (shown !== NO_GITHUB_RUNS_LIST) {
  /**
   The list as it stood when this command started.
   */
  const held = parseGithubRunsList({ shown, },);
  for (const [id, line,] of held.runs) {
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
  if (!isRecord(answer,)) {
    throw new Error('gh api answered no workflow_runs list',);
  }
  /**
   The answer's `workflow_runs` field, read as anything because GitHub's JSON is not checked here.
   */
  const { workflow_runs: runs, } = answer;
  if (!Array.isArray(runs,)) {
    throw new Error('gh api answered no workflow_runs list',);
  }
  return runs.map(function runOf(value: unknown,) {
    return githubRunFromAnswer(value,);
  },);
}

/**
 Takes one ask of GitHub, updates the held lines and writes the list whole.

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
      .filter(function notSeenAndNotOver(entry: GithubRunEntry,) {
        /**
         Whether this run was already on GitHub's first page this time.
         */
        const seenThisAsk = seen.has(entry[0],);
        /**
         The run's status and conclusion from the line this command holds.
         */
        const heldState = githubRunStateOfLine({ line: entry[1], },);
        return (!seenThisAsk) && (heldState.status !== 'completed');
      },)
      .slice(
      0,
      MAX_FOLLOWED_GITHUB_RUNS,
      );
    /* oxlint-disable eslint/no-await-in-loop -- one held run at a time, at most a page's worth, so a failed ask marks only that run and the next ask goes on; see doc/lint/sequential-awaits.md */
    for (const [id, previous,] of followed) {
      try {
        /**
         The run as GitHub answered its own ask.
         */
        const answeredRun = await askGithubFor({ path: `${repositoryPath}actions/runs/${String(id,)}`, },);
        /**
         The run as this command reads GitHub's answer.
         */
        const run = githubRunFromAnswer(answeredRun,);
        lines.set(
          id,
          githubRunLineOf({ run, },),
        );
      }
      catch (error) {
        /**
         The failure's text as the log line carries it.
         */
        const failureText = String(error,);
        // Only a run GitHub no longer has is told over, since nobody can wait for it. After any other failure the line
        // stays as it is and the next ask tries again: a wait would take a run that still goes for one that failed.
        if (failureText.includes(NO_SUCH_RUN,)) {
          lines.set(
            id,
            githubRunLineWithState({
              line: previous,
              status: 'completed',
              conclusion: 'unknown',
            },),
          );
        }
        /**
         The failure's opening that the log line keeps.
         */
        const failureReason = failureText.slice(
          0,
          LOG_FAILURE_CHARACTERS,
        );
        console.error(`run ${String(id,)} could not be read: ${failureReason}`,);
      }
    }
    /* oxlint-enable eslint/no-await-in-loop */
    /**
     The earliest runs past the number the list keeps, newest first.
     */
    const kept = [...lines,]
      .toSorted(function newestFirst(
        left: GithubRunEntry,
        right: GithubRunEntry,
      ) {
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
      lines: kept.map(function lineOf(entry: GithubRunEntry,) {
        return entry[1];
      },),
      askedAt: new Date()
        .toISOString(),
    },);
  }
  catch (error) {
    // A failed ask is logged and the next one goes on, so an outage delays the list rather than ending its writer.
    /**
     The failure's text as the log line carries it.
     */
    const failureText = String(error,);
    /**
     The failure's opening that the log line keeps.
     */
    const failureReason = failureText.slice(
      0,
      LOG_FAILURE_CHARACTERS,
    );
    console.error(`asking GitHub for runs failed: ${failureReason}`,);
  }
}

/* oxlint-disable eslint/no-await-in-loop -- one ask, a wait, then the next ask: the wait is what keeps the command from
   spending the account's calls, and a promise per ask would ask GitHub in a tight loop. See doc/lint/sequential-awaits.md. */
for (;;) {
  await oneAsk();
  await wait(secondsBetweenAsks * MILLISECONDS_PER_SECOND,);
}
/* oxlint-enable eslint/no-await-in-loop */
