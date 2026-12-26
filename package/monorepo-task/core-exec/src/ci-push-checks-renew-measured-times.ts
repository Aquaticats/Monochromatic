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
import { MEASURED_TIME_LISTS, } from './ci-push-checks-measured-time.ts';
import { logTextOfZip, measurementsOfLog, } from './ci-push-checks-measured-times-log.ts';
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
 One list file's path and renewed text.
 */
export type MeasuredTimeFile = {
  readonly path: string;
  readonly text: string;
};

/**
 The middle and the spread of some measurements.

 @param measurements - the times of one item

 @returns the middle measurement and the largest minus the smallest

 @internal
 */
function middleAndSpreadOf(measurements: readonly number[],): { readonly median: number; readonly spread: number; } {
  /**
   The sorted measurements, the middle one and the largest minus the smallest.
   */
  const state: {
    readonly sorted: readonly number[];
    upper: number;
    lower: number;
    spread: number;
  } = {
    sorted: [...measurements,].toSorted(function ascending(left: number, right: number,): number {
      return left - right;
    },),
    upper: -1,
    lower: -1,
    spread: 0,
  };
  state.upper = state.sorted[Math.floor(state.sorted.length / 2,)] ?? -1;
  if (state.upper < 0) throw new Error('no measurements have no middle or spread',);
  state.spread = (state.sorted.at(-1,) ?? 0) - (state.sorted[0] ?? 0);
  if ((state.sorted.length % 2) === 1) return {
    median: state.upper,
    spread: state.spread,
  };
  state.lower = state.sorted[(state.sorted.length / 2) - 1] ?? -1;
  if (state.lower < 0) throw new Error('the lower middle of an even list is absent',);
  return {
    median: Math.round((state.lower + state.upper) / 2,),
    spread: state.spread,
  };
}

/**
 Narrows an unknown value to a JSON object.
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return (typeof value === 'object') && (value !== null) && (!Array.isArray(value,));
}

/**
 Renews every list's JSON text from the measurements of the newest finished runs.

 @param logs - the text of the newest finished runs' job logs

 @param pathExists - whether a package or file path still exists in the tree

 @param readText - reads one list file's current text

 @returns each list file whose text changed

 @internal
 */
export async function renewedMeasuredTimeFiles({
  logs,
  pathExists,
  readText,
}: {
  readonly logs: readonly string[];
  readonly pathExists: (path: string) => Promise<boolean>;
  readonly readText: (path: string) => Promise<string>;
},): Promise<readonly MeasuredTimeFile[]> {
  /**
   Each list's measurements across runs, newest first.
   */
  const series = new Map<string, Map<string, number[]>>();
  /**
   Each changed list file.
   */
  const files: MeasuredTimeFile[] = [];
  for (const log of logs) {
    for (const [list, items,] of measurementsOfLog({ text: log, },)) {
      for (const [item, milliseconds,] of items) {
        series.set(
          list,
          (series.get(list,) ?? new Map<string, number[]>()).set(
            item,
            [
              ...(series.get(list,)?.get(item,) ?? []).slice(0, RENEWAL.measurementsKept - 1,),
              milliseconds,
            ],
          ),
        );
      }
    }
  }
  /* oxlint-disable eslint/no-await-in-loop -- one list and one item path are read at a time. */
  for (const [name, path,] of Object.entries(RENEWAL.listPaths,)) {
    /**
     The work state for this list.
     */
    const state: {
      readonly table: Map<string, number>;
      readonly renewed: Map<string, number>;
      readonly folders: Record<string, Record<string, number>>;
    } = {
      table: new Map(),
      renewed: new Map(),
      folders: {},
    };
    /**
     The parsed JSON file.
     */
    const parsed: unknown = JSON.parse(await readText(path,),);
    if (!isRecord(parsed,)) throw new Error(`measured-time list ${path} is not a JSON object`,);
    for (const [folder, value,] of Object.entries(parsed,)) {
      if (name !== MEASURED_TIME_LISTS.packageTestFiles) {
        if (typeof value === 'number') state.table.set(folder, value,);
        continue;
      }
      if (!isRecord(value,)) continue;
      for (const [file, milliseconds,] of Object.entries(value,)) {
        if (typeof milliseconds === 'number') state.table.set(`${folder}/${file}`, milliseconds,);
      }
    }
    for (const key of new Set([
      ...state.table.keys(),
      ...(series.get(name,) ?? new Map<string, number[]>()).keys(),
    ],)) {
      if (!(await pathExists(key,))) continue;
      if (!(series.get(name,)?.has(key,) ?? false)) {
        if (state.table.has(key,)) state.renewed.set(key, state.table.get(key,) ?? 0,);
        continue;
      }
      /**
       The item's middle measurement and spread.
       */
      const { median, spread, } = middleAndSpreadOf(series.get(name,)?.get(key,) ?? [],);
      state.renewed.set(
        key,
        ((!state.table.has(key,)) || (Math.abs(median - (state.table.get(key,) ?? 0)) > spread)) ? median : (state.table.get(key,) ?? 0),
      );
    }
    if ((state.renewed.size === state.table.size)
      && [...state.table].every(function same([key, value,]: readonly [string, number],) { return state.renewed.get(key,) === value; },)) continue;
    if (name === MEASURED_TIME_LISTS.packageTestFiles) {
      for (const [key, value,] of [...state.renewed.entries(),].toSorted(function byKey([left,], [right,]: readonly [string, number],): number {
        return left.localeCompare(right,);
      },)) {
        /**
         The package folder and the file path inside it.
         */
        const folder = key.split('/')
          .slice(0, RENEWAL.packageFolderParts)
          .join('/');
        /**
         The file path inside its package folder.
         */
        const file = key.split('/')
          .slice(RENEWAL.packageFolderParts)
          .join('/');
        /**
         The file times already gathered for this folder.
         */
        const entries = state.folders[folder] ?? {};
        entries[file] = value;
        state.folders[folder] = entries;
      }
      files.push({
        path,
        text: `${JSON.stringify(
          state.folders,
          null,
          2,
        )}\n`,
      },);
      continue;
    }
    files.push({
      path,
      text: `${JSON.stringify(
        Object.fromEntries([...state.renewed.entries(),].toSorted(function byKey([left,], [right,]: readonly [string, number],): number {
          return left.localeCompare(right,);
        },),),
        null,
        2,
      )}\n`,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return files;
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
},): Promise<{ readonly files: readonly MeasuredTimeFile[]; readonly lines: readonly string[]; }> {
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
  if (state.answer.exitCode !== 0) throw new Error(`the list of whole runs of main failed (gh exit status ${String(state.answer.exitCode,)}): ${state.answer.stderr.trim()}`,);
  try {
    state.parsed = JSON.parse(state.answer.stdout,);
  }
  catch (error) {
    throw new Error(`the list of whole runs of main was not JSON: ${String(error,)}`, { cause: error, },);
  }
  if (!isRecord(state.parsed,) || !Array.isArray(state.parsed.workflow_runs,)) throw new Error('the list of whole runs of main answered no workflow_runs array',);
  /* oxlint-disable eslint/no-await-in-loop -- reading one run's log archive at a time keeps memory bounded. */
  for (const entry of state.parsed.workflow_runs.slice(0, RENEWAL.runsListed,)) {
    if (!isRecord(entry,)) continue;
    if ((typeof entry.id !== 'number')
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
    if ((state.logAnswer.exitCode !== 0) && (state.logAnswer.stdoutBytes === undefined) && (state.logAnswer.stdout.trim() === '')) {
      state.lines.push(`measured times: skipped run ${String(entry.id,)}: ${state.logAnswer.stderr.trim()}`,);
      continue;
    }
    state.logs.push(state.logAnswer.stdoutBytes === undefined
      ? state.logAnswer.stdout
      : await logTextOfZip({ archive: state.logAnswer.stdoutBytes, },),);
    state.lines.push(`measured times: read run ${String(entry.id,)}`,);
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
    readText: async function readList(path: string,): Promise<string> { return await readFile(join(cwd, path,), 'utf8',); },
    pathExists: async function listExists(path: string,): Promise<boolean> {
      try {
        await access(join(cwd, path,),);
        return true;
      }
      catch (error) {
        void String(error,);
        return false;
      }
    },
    runGh: async function askGithub(request) { return await runGh({ directory: cwd, request, },); },
  },);
  for (const line of renewal.lines) process.stdout.write(`${line}\n`,);
  await Promise.all(renewal.files.map(async function writeOne(file,) {
    await writeFile(join(cwd, file.path,), file.text, 'utf8',);
    process.stdout.write(`measured times: wrote ${file.path}\n`,);
  },),);
}

if (import.meta.main) await main();
