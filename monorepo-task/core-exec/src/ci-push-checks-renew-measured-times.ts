/**
 Renews the push checks' measured-time lists from the newest finished whole runs of `main`.

 Each list is one JSON file of milliseconds by item. It reads at most three newest completed scheduled runs, takes the
 middle of each item's measurements, and writes a number only when it moved by more than those runs differ among
 themselves. An item no run measured keeps its number; an item whose package or file is gone leaves the list.

 @module
 */

import {
  access,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { runGh, } from './daily-update-check-effects.ts';
import {
  REPOSITORY,
  runJobLogsOf,
} from './daily-update-job-logs.ts';
import { MEASURED_TIME_LISTS, } from './ci-push-checks-measured-time.ts';
import { ownMeasuredTimeLinesOf, } from './ci-push-checks-measured-times-log.ts';
import {
  isRecord,
  renewedMeasuredTimeFiles,
  type MeasuredTimeFile,
} from './ci-push-checks-measured-times-list-renewal.ts';
import type {
  GhRequest,
  GhResult,
} from './daily-update-package-check-types.ts';

import RENEWAL from './ci-push-checks-measured-times-config.data.json' with { type: 'json', };

/**
 Asks GitHub for the runs and their logs, as the daily update's GitHub runner does.
 */
export type MeasuredTimesGhRunner = (request: GhRequest) => Promise<GhResult>;

/**
 The workflow whose runs are read.
 */
const PUSH_CHECKS_WORKFLOW = 'push-checks.yml';

/**
 How many runs the run-list API is asked for at most.
 */
const RUNS_LISTED = 10;

/**
 The lists each measuring job's own check fills, by the start of the job's name.
 */
const MEASURED_TIME_LISTS_BY_JOB_PREFIX: readonly {
  readonly prefix: string;
  readonly lists: readonly string[]
}[] = [
  {
    prefix: 'TypeScript package type checks and tests',
    lists: [
      MEASURED_TIME_LISTS.packageTests,
      MEASURED_TIME_LISTS.packageTestFiles,
    ],
  },
  {
    prefix: 'Rust crate tests',
    lists: [MEASURED_TIME_LISTS.rustTests,],
  },
  {
    prefix: 'Rust Clippy and rustfmt',
    lists: [MEASURED_TIME_LISTS.rustLint,],
  },
  {
    prefix: 'closure rule check',
    lists: [MEASURED_TIME_LISTS.closurePackages,],
  },
];

/**
 The measured-time lines of one job that its own check printed.

 @param name - the job's name

 @param text - the job's log

 @returns those lines, joined

 @internal
 */
function ownLinesOfJob({
  name,
  text,
}: {
  readonly name: string;
  readonly text: string;
},): string {
  /**
   The entry of the check this job runs.
   */
  const measuringJob = MEASURED_TIME_LISTS_BY_JOB_PREFIX.find(function measuresIn(job,): boolean {
    return name.startsWith(job.prefix,);
  },);
  return ownMeasuredTimeLinesOf({
    text,
    lists: measuringJob?.lists ?? [],
  },);
}

/**
 Parses the run-list answer, naming the list of runs in the refusal.

 @param text - the answer's text

 @returns the parsed JSON

 @internal
 */
function parsedRunsAnswerOf({ text, }: { readonly text: string; },): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new Error(
      `the list of whole runs of main was not JSON: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
}

/**
 The numbers of the newest completed scheduled runs of `main`.

 @param gh - the GitHub runner

 @returns the run numbers, newest first, at most the kept count

 @internal
 */
async function runIdsOf({ gh, }: { readonly gh: MeasuredTimesGhRunner; },): Promise<readonly number[]> {
  /**
   What the run-list request answered.
   */
  const answer = await gh({
    args: [
      'api',
      '--method',
      'GET',
      `repos/${REPOSITORY}/actions/workflows/${PUSH_CHECKS_WORKFLOW}/runs?branch=main&event=schedule&status=completed&per_page=${String(RUNS_LISTED,)}`,
    ],
    stdin: '',
  },);
  if (answer.exitCode !== 0) throw new Error(`the list of whole runs of main failed (gh exit status ${String(answer.exitCode,)}): ${answer.stderr
    .trim()}`,);
  /**
   The parsed answer.
   */
  const parsed: unknown = parsedRunsAnswerOf({ text: answer.stdout, },);
  if ((!isRecord(parsed,)) || (!Array.isArray(parsed.workflow_runs,))) throw new Error('the list of whole runs of main answered no workflow_runs array',);
  /**
   The selected run numbers.
   */
  const ids: number[] = [];
  for (const entry of parsed.workflow_runs) {
    if (ids.length >= RENEWAL.measurementsKept) break;
    if (!isRecord(entry,)) continue;
    if (((typeof entry.id) !== 'number')
      || (!Number.isSafeInteger(entry.id,))
      || ((entry.conclusion !== 'success') && (entry.conclusion !== 'failure'))
      || (entry.event !== 'schedule')) continue;
    ids.push(entry.id,);
  }
  return ids;
}

/**
 Lists the newest completed whole runs of `main` and reads their logs.

 @param readText - reads one list file's current text

 @param pathExists - whether a package or file path still exists in the tree

 @param runGh - asks GitHub for the runs and their logs

 @returns the changed list files and the log lines to print

 @internal
 */
export async function renewMeasuredTimes({
  readText,
  pathExists,
  runGh: askGithub,
}: {
  readonly readText: (path: string) => Promise<string>;
  readonly pathExists: (path: string) => Promise<boolean>;
  readonly runGh: MeasuredTimesGhRunner;
},): Promise<{
  readonly files: readonly MeasuredTimeFile[];
  readonly lines: readonly string[]
}> {
  /**
   The numbers of the newest completed scheduled runs.
   */
  const runIds = await runIdsOf({ gh: askGithub, },);
  /**
   The job logs read from those runs.
   */
  const logs: string[] = [];
  /**
   The log lines to print.
   */
  const lines: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one run's logs are read at a time. */
  for (const runId of runIds) {
    try {
      /**
       What the measuring jobs of this run wrote.
       */
      const jobLogs = await runJobLogsOf({
        gh: askGithub,
        runId,
        jobNamePrefixes: MEASURED_TIME_LISTS_BY_JOB_PREFIX.map(function prefixOf(job,): string {
          return job.prefix;
        },),
      },);
      logs.push(jobLogs.map(ownLinesOfJob,)
        .join('\n',),);
      lines.push(`measured times: read run ${String(runId,)}`,);
    }
    catch (error) {
      lines.push(`measured times: skipped run ${String(runId,)}: ${caughtValueText(error,)}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    files: await renewedMeasuredTimeFiles({
      logs,
      pathExists,
      readText,
    },),
    lines,
  };
}

/**
 The command's entry: prints the lines and writes changed lists.
 */
async function main(): Promise<void> {
  /**
   The checkout the command runs in.
   */
  const cwd = process.cwd();
  /**
   What the runs say and which files changed.
   */
  const renewal = await renewMeasuredTimes({
    readText: async function readList(path: string,): Promise<string> {
      return await readFile(
        join(
          cwd,
          path,
        ),
        'utf8',
      );
    },
    pathExists: async function listExists(path: string,): Promise<boolean> {
      try {
        await access(join(
          cwd,
          path,
        ),);
        return true;
      }
      catch (error) {
        // Only a missing path takes an item off its list; any other refusal says nothing about the package.
        if (isRecord(error,) && (error.code === 'ENOENT')) return false;
        throw error;
      }
    },
    runGh: async function askGithub(request) {
      return await runGh({
        directory: cwd,
        request,
      },);
    },
  },);
  for (const line of renewal.lines) process.stdout
    .write(`${line}\n`,);
  await Promise.all(renewal.files
    .map(async function writeOne(file,) {
      await writeFile(
        join(
          cwd,
          file.path,
        ),
        file.text,
        'utf8',
      );
      process.stdout
        .write(`measured times: wrote ${file.path}\n`,);
    },),);
}

if (import.meta.main) await main();
