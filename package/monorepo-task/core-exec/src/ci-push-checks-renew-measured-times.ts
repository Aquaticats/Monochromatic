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

import { runGh, } from './daily-update-check-effects.ts';
import {
  isRecord,
  renewedMeasuredTimeFiles,
  type MeasuredTimeFile,
} from './ci-push-checks-measured-times-list-renewal.ts';
import {
  logTextOfZip,
  measurementsOfLog,
} from './ci-push-checks-measured-times-log.ts';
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
   The request state, parsed runs, logs and log lines.
   */
  const state: {
    readonly answer: GhResult;
    parsed?: unknown;
    readonly logs: string[];
    readonly lines: string[];
    taken: number;
    logAnswer: GhResult;
  } = {
    answer: await askGithub({
      args: [
        'api',
        '--method',
        'GET',
        `repos/${RENEWAL.repository}/actions/workflows/${RENEWAL.workflowFile}/runs?branch=main&event=schedule&status=completed&per_page=${String(RENEWAL.runsListed,)}`,
      ],
      stdin: '',
    },),
    logs: [],
    lines: [],
    taken: 0,
    logAnswer: {
      exitCode: 0,
      stdout: '',
      stderr: '',
    },
  };
  if (state.answer
    .exitCode
    !== 0) throw new Error(`the list of whole runs of main failed (gh exit status ${String(state.answer
      .exitCode,)}): ${state.answer
        .stderr
        .trim()}`,);
  try {
    state.parsed = JSON.parse(state.answer
      .stdout,);
  }
  catch (error) {
    throw new Error(
      `the list of whole runs of main was not JSON: ${String(error,)}`,
      { cause: error, },
    );
  }
  if ((!isRecord(state.parsed,)) || (!Array.isArray(state.parsed
    .workflow_runs,))) throw new Error('the list of whole runs of main answered no workflow_runs array',);
  /* oxlint-disable eslint/no-await-in-loop -- reading one run's log archive at a time keeps memory bounded. */
  for (const entry of state.parsed
    .workflow_runs
    .slice(
    0,
    RENEWAL.runsListed,
    )) {
    if (!isRecord(entry,)) continue;
    if (((typeof entry.id) !== 'number')
      || (!Number.isSafeInteger(entry.id,))
      || ((entry.conclusion !== 'success') && (entry.conclusion !== 'failure'))
      || (entry.event !== 'schedule')) continue;
    if (state.taken >= RENEWAL.measurementsKept) break;
    state.taken += 1;
    state.logAnswer = await askGithub({
      args: [
        'api',
        `repos/${RENEWAL.repository}/actions/runs/${String(entry.id,)}/logs`,
      ],
      stdin: '',
      binary: true,
    },);
    if ((state.logAnswer
      .exitCode
      !== 0) && (state.logAnswer
        .stdoutBytes
        === undefined)
      && (state.logAnswer
        .stdout
        .trim()
        === '')) {
      state.lines
        .push(`measured times: skipped run ${String(entry.id,)}: ${state.logAnswer
          .stderr
          .trim()}`,);
      continue;
    }
    state.logs
      .push(state.logAnswer
        .stdoutBytes
        === undefined
        ? state.logAnswer
          .stdout
        : await logTextOfZip({ archive: state.logAnswer
          .stdoutBytes, },),);
    state.lines
      .push(`measured times: read run ${String(entry.id,)}`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    files: await renewedMeasuredTimeFiles({
      logs: state.logs,
      pathExists,
      readText,
    },),
    lines: state.lines,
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
    readText: async function readList(path: string,): Promise<string> { return await readFile(
      join(
        cwd,
        path,
      ),
      'utf8',
    ); },
    pathExists: async function listExists(path: string,): Promise<boolean> {
      try {
        await access(join(
          cwd,
          path,
        ),);
        return true;
      }
      catch (error) {
        void String(error,);
        return false;
      }
    },
    runGh: async function askGithub(request) { return await runGh({
      directory: cwd,
      request,
    },); },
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
