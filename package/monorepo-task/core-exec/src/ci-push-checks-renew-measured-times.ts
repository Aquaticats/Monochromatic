/**
 Renews the push checks' measured-time lists from the newest finished whole runs of `main`.

 Each list is one JSON file of milliseconds by item. It reads at most three newest completed scheduled runs, takes the
 middle of each item's measurements, and writes a number only when it moved by more than those runs differ among
 themselves. An item no run measured keeps its number; an item whose package or file is gone leaves the list.

 @module
 */

import { inflateRawSync, } from 'node:zlib';
import { access, readFile, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { runGh, } from './daily-update-check-effects.ts';
import { MEASURED_TIME_LISTS, } from './ci-push-checks-measured-time.ts';
import { NOTHING_FOUND, present, type Absence, } from './ci-push-checks-types.ts';

/**
 How the renewal asks GitHub.
 */
export type MeasuredTimesGhRunner = (request: { readonly args: readonly string[]; readonly stdin: string; readonly binary?: boolean; },) => Promise<{ readonly exitCode: number; readonly stdout: string; readonly stdoutBytes?: Uint8Array; readonly stderr: string; }>;

/**
 The shapes and numbers the renewal uses.
 */
const RENEWAL = {
  measurementsKept: 3,
  packageFolderParts: 3,
  millisecondsPerSecond: 1_000,
  runsListed: 10,
  workflowFile: 'push-checks.yml',
  repository: '{owner}/{repo}',
  filePassedPrefix: 'unit test file passed: ',
  measuredToken: 'measured-time ',
  zip: { endSignature: 0x06054b50, centralSignature: 0x02014b50, endSize: 22, maxComment: 65_535, methodOffset: 10, compressedSizeOffset: 20, nameLengthOffset: 28, extraLengthOffset: 30, commentLengthOffset: 32, localOffset: 42, localNameLengthOffset: 26, localExtraLengthOffset: 28, headerSize: 46, localHeaderSize: 30, stored: 0, deflated: 8, },
  lists: [
    { name: MEASURED_TIME_LISTS.packageTests, path: 'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-times.data.json', nested: false, },
    { name: MEASURED_TIME_LISTS.packageTestFiles, path: 'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.json', nested: true, },
    { name: MEASURED_TIME_LISTS.rustTests, path: 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-times.data.json', nested: false, },
    { name: MEASURED_TIME_LISTS.rustLint, path: 'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-times.data.json', nested: false, },
    { name: MEASURED_TIME_LISTS.closurePackages, path: 'package/monorepo-task/core-exec/src/ci-push-checks-closure-package-times.data.json', nested: false, },
  ],
} as const;

/**
 A non-negative whole number written in decimal digits, or nothing when any character is no digit.

 @returns the number, or nothing

 @internal
 */
function wholeNumberTextOf(text: string,): Absence<number> {
  for (let at = 0; at < text.length; at += 1) {
    if ((text.charAt(at,) < '0') || (text.charAt(at,) > '9')) return NOTHING_FOUND;
  }
  return ((text !== '') && Number.isSafeInteger(Number(text,),)) ? present(Number(text,),) : NOTHING_FOUND;
}

/**
 Reads every measured time one job log holds, by list name and item.

 @returns the times by list name and item

 @internal
 */
export function measurementsOfLog({ text, }: { readonly text: string; },): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   The tables and parsed pieces the loop works on.
   */
  const state: { readonly tables: Map<string, Map<string, number>>; words: string[]; list: string; item: string; rest: string; afterAt: number; endAt: number; seconds: Absence<number>; } = { tables: new Map(), words: [], list: '', item: '', rest: '', afterAt: 0, endAt: 0, seconds: NOTHING_FOUND, };
  for (const rawLine of text.split("\n",)) {
    if (rawLine.includes(RENEWAL.measuredToken,)) {
      state.words = rawLine.slice(rawLine.indexOf(RENEWAL.measuredToken,) + RENEWAL.measuredToken.length,).trim().split(" ",);
      state.list = state.words[0] ?? "";
      state.item = state.words[1] ?? "";
      state.seconds = wholeNumberTextOf(state.words[2] ?? "",);
      if ((state.item !== "") && state.seconds.present && RENEWAL.lists.some(function hasName(spec,) { return spec.name === state.list; },)) state.tables.set(state.list, (state.tables.get(state.list,) ?? new Map<string, number>()).set(state.item, state.seconds.value,),);
      continue;
    }
    if (!rawLine.includes(RENEWAL.filePassedPrefix,)) continue;
    state.rest = rawLine.slice(rawLine.indexOf(RENEWAL.filePassedPrefix,) + RENEWAL.filePassedPrefix.length,).trim();
    state.afterAt = state.rest.indexOf(" after ",);
    if ((state.afterAt <= 0) || (!state.rest.startsWith("package/",))) continue;
    state.endAt = state.rest.indexOf(" s", state.afterAt + " after ".length,);
    if (state.endAt <= (state.afterAt + " after ".length)) continue;
    state.seconds = wholeNumberTextOf(state.rest.slice(state.afterAt + " after ".length, state.endAt,),);
    if (!state.seconds.present) continue;
    state.tables.set(MEASURED_TIME_LISTS.packageTestFiles, (state.tables.get(MEASURED_TIME_LISTS.packageTestFiles,) ?? new Map<string, number>()).set(state.rest.slice(0, state.afterAt,), state.seconds.value * RENEWAL.millisecondsPerSecond,),);
  }
  return state.tables;
}

/**
 The middle and the spread of some measurements.

 @returns the middle measurement and the largest minus the smallest

 @internal
 */
function middleAndSpreadOf(measurements: readonly number[],): { readonly median: number; readonly spread: number; } {
  /**
   The sorted measurements and the middle one.
   */
  const state: { readonly sorted: readonly number[]; upper: number; lower: number; } = { sorted: [...measurements,].toSorted(function ascending(left: number, right: number,): number { return left - right; },), upper: -1, lower: -1, };
  state.upper = state.sorted[Math.floor(state.sorted.length / 2,)] ?? -1;
  if (state.upper < 0) throw new Error('no measurements have no middle or spread',);
  if ((state.sorted.length % 2) === 1) return { median: state.upper, spread: (state.sorted.at(-1,) ?? 0) - (state.sorted[0] ?? 0), };
  state.lower = state.sorted[(state.sorted.length / 2) - 1] ?? -1;
  if (state.lower < 0) throw new Error('the lower middle of an even list is absent',);
  return { median: Math.round((state.lower + state.upper) / 2,), spread: (state.sorted.at(-1,) ?? 0) - (state.sorted[0] ?? 0), };
}

/**
 Renews every list's JSON text from the measurements of the newest finished runs.

 @returns each list file whose text changed

 @internal
 */
export async function renewedMeasuredTimeFiles({
  current,
  logs,
  pathExists,
}: {
  readonly current: ReadonlyMap<string, string>;
  readonly logs: readonly string[];
  readonly pathExists: (path: string) => Promise<boolean>;
},): Promise<readonly { readonly path: string; readonly text: string; }[]> {
  /**
   Each list's measurements across runs, newest first.
   */
  const series = new Map<string, Map<string, number[]>>();
  for (const log of logs) {
    for (const [list, items,] of measurementsOfLog({ text: log, },)) {
      for (const [item, milliseconds,] of items) {
        series.set(
          list,
          (series.get(list,) ?? new Map<string, number[]>()).set(item, [...(series.get(list,)?.get(item,) ?? []).slice(0, RENEWAL.measurementsKept - 1,), milliseconds,],),
        );
      }
    }
  }
  /**
   Each changed list file.
   */
  const files: { readonly path: string; readonly text: string; }[] = [];
  for (const spec of RENEWAL.lists) {
    /**
     The work state for this list.
     */
    const state: { readonly oldText: string; readonly table: Map<string, number>; readonly measured: ReadonlyMap<string, number[]>; readonly presentKeys: Map<string, boolean>; readonly renewed: Map<string, number>; readonly folders: Record<string, Record<string, number>>; } = { oldText: current.get(spec.path,) ?? '', table: new Map(), measured: new Map(), presentKeys: new Map(), renewed: new Map(), folders: {}, };
    if (state.oldText === '') throw new Error(`measured-time list file is missing: ${spec.path}`,);
    /**
     The parsed JSON file.
     */
    const parsed: unknown = JSON.parse(state.oldText,);
    if (((typeof parsed) !== 'object') || (parsed === null) || Array.isArray(parsed,)) throw new Error(`measured-time list ${spec.path} is not a JSON object`,);
    for (const [folder, value,] of Object.entries(parsed as Readonly<Record<string, unknown>>,)) {
      if (!spec.nested) {
        if (((typeof value) !== 'number') || (!Number.isSafeInteger(value,))) throw new Error(`measured time of ${folder} is not a whole number`,);
        state.table.set(folder, value,);
        continue;
      }
      if (((typeof value) !== 'object') || (value === null) || Array.isArray(value,)) throw new Error(`file times of ${folder} are not a JSON object`,);
      for (const [file, milliseconds,] of Object.entries(value as Readonly<Record<string, unknown>>,)) {
        if (((typeof milliseconds) !== 'number') || (!Number.isSafeInteger(milliseconds,))) throw new Error(`measured time of ${folder}/${file} is not a whole number`,);
        state.table.set(`${folder}/${file}`, milliseconds,);
      }
    }
    for (const [key, exists,] of await Promise.all([...new Set([...state.table.keys(), ...(series.get(spec.name,) ?? new Map<string, number[]>()).keys(),],),].map(async function presence(key: string,): Promise<readonly [string, boolean]> { return [key, await pathExists(key,),]; },),)) state.presentKeys.set(key, exists,);
    for (const [key, milliseconds,] of state.table) {
      if (state.presentKeys.get(key,) === true) state.renewed.set(key, milliseconds,);
    }
    for (const [key, measurements,] of series.get(spec.name,) ?? new Map<string, number[]>()) {
      if (state.presentKeys.get(key,) === true) {
        /**
         The item's middle measurement and spread.
         */
        const { median, spread, } = middleAndSpreadOf(measurements,);
        if ((state.renewed.get(key,) === undefined) || (Math.abs(median - (state.renewed.get(key,) ?? 0)) >= spread)) state.renewed.set(key, median,);
      }
    }
    if ((state.renewed.size === state.table.size) && [...state.table].every(function same([key, value,],) { return state.renewed.get(key,) === value; },)) continue;
    if (spec.nested) {
      for (const [key, value,] of [...state.renewed.entries(),].toSorted(function byPath([left,], [right,],): number { return left.localeCompare(right,); },)) {
        for (const [folder, file,] of [[key.split('/',).slice(0, RENEWAL.packageFolderParts,).join('/',), key.split('/',).slice(RENEWAL.packageFolderParts,).join('/',)],]) {
          for (const target of [state.folders[folder] ??= {},]) target[file] = value;
        }
      }
    }
    files.push({ path: spec.path, text: `${JSON.stringify(spec.nested ? state.folders : Object.fromEntries([...state.renewed.entries(),].toSorted(function byPath([left,], [right,],): number { return left.localeCompare(right,); },)), null, 2)}\n`, },);
  }
  return files;
}

/**
 Turns a GitHub workflow-run log zip into the text of its top-level job logs.

 @returns the combined log text

 @internal
 */
export function logTextOfZip({ archive, }: { readonly archive: Uint8Array; },): string {
  /**
   The reader's view, offsets and decoded texts.
   */
  const state: { readonly view: DataView; end: number; central: number; readonly parts: string[]; offsets: readonly [number, number, number, number, number, number]; name: string; method: number; start: number; text: string; } = { view: new DataView(archive.buffer, archive.byteOffset, archive.byteLength,), end: -1, central: 0, parts: [], offsets: [0, 0, 0, 0, 0, 0], name: '', method: 0, start: 0, text: '', };
  for (let offset = archive.byteLength - RENEWAL.zip.endSize; (offset >= 0) && (state.end < 0); offset -= 1) state.end = state.view.getUint32(offset, true,) === RENEWAL.zip.endSignature ? offset : state.end;
  if (state.end < 0) throw new Error('the log archive holds no zip central directory',);
  state.central = state.view.getUint32(state.end + 16, true,);
  for (let entry = 0; entry < state.view.getUint16(state.end + 10, true,); entry += 1) {
    if (state.view.getUint32(state.central, true,) !== RENEWAL.zip.centralSignature) throw new Error(`the log archive entry ${String(entry,)} has no central header`,);
    state.offsets = [
      state.view.getUint32(state.central + RENEWAL.zip.compressedSizeOffset, true,),
      state.view.getUint16(state.central + RENEWAL.zip.nameLengthOffset, true,),
      state.view.getUint16(state.central + RENEWAL.zip.extraLengthOffset, true,),
      state.view.getUint16(state.central + RENEWAL.zip.commentLengthOffset, true,),
      state.view.getUint32(state.central + RENEWAL.zip.localOffset, true,),
      state.view.getUint16(state.central + RENEWAL.zip.methodOffset, true,),
    ];
    state.name = Buffer.from(archive.buffer, archive.byteOffset + state.central + RENEWAL.zip.headerSize, state.offsets[1],).toString('utf8',);
    state.central += RENEWAL.zip.headerSize + state.offsets[1] + state.offsets[2] + state.offsets[3];
    if (state.name.includes('/',) || (!state.name.endsWith('.txt',))) continue;
    state.start = state.offsets[4] + RENEWAL.zip.localHeaderSize + state.view.getUint16(state.offsets[4] + RENEWAL.zip.localNameLengthOffset, true,) + state.view.getUint16(state.offsets[4] + RENEWAL.zip.localExtraLengthOffset, true,);
    state.method = state.offsets[5];
    if ((state.method !== RENEWAL.zip.stored) && (state.method !== RENEWAL.zip.deflated)) throw new Error(`the log archive uses unknown zip compression method ${String(state.method,)}`,);
    state.text = (state.method === RENEWAL.zip.stored ? Buffer.from(archive.slice(state.start, state.start + state.offsets[0],),) : inflateRawSync(archive.slice(state.start, state.start + state.offsets[0],),)).toString('utf8',);
    state.parts.push(state.text.startsWith('\uFEFF',) ? state.text.slice(1,) : state.text,);
  }
  /**
   The joined log text.
   */
  const joined = state.parts.join('\n',);
  return joined;
}

/**
 Reads the newest finished whole runs' logs and renews every list.

 @returns the changed list files and the log lines to print

 @internal
 */
export async function renewMeasuredTimes({
  readText,
  pathExists,
  runGh,
}: {
  readonly readText: (path: string) => Promise<string>;
  readonly pathExists: (path: string) => Promise<boolean>;
  readonly runGh: MeasuredTimesGhRunner;
},): Promise<{ readonly files: readonly { readonly path: string; readonly text: string; }[]; readonly lines: readonly string[]; }> {
  /**
   The request state, parsed runs, logs and log lines.
   */
  const state: { readonly answer: Awaited<ReturnType<MeasuredTimesGhRunner>>; parsed?: unknown; readonly logs: string[]; readonly lines: string[]; fields: Readonly<Record<string, unknown>>; id: number; taken: number; logAnswer: Awaited<ReturnType<MeasuredTimesGhRunner>>; current: Map<string, string>; } = { answer: await runGh({ args: ['api', '--method', 'GET', `repos/${RENEWAL.repository}/actions/workflows/${RENEWAL.workflowFile}/runs?branch=main&event=schedule&status=completed&per_page=${String(RENEWAL.runsListed,)}`,], stdin: '', },), logs: [], lines: [], fields: {}, id: 0, taken: 0, logAnswer: { exitCode: 0, stdout: '', stderr: '', }, current: new Map(), };
  if (state.answer.exitCode !== 0) throw new Error(`the list of whole runs of main failed (gh exit status ${String(state.answer.exitCode,)}): ${state.answer.stderr.trim()}`,);
  try {
    state.parsed = JSON.parse(state.answer.stdout,);
  }
  catch (error) {
    throw new Error(`the list of whole runs of main was not JSON: ${String(error,)}`, { cause: error, },);
  }
  if (((typeof state.parsed) !== 'object') || (state.parsed === null) || (!('workflow_runs' in state.parsed)) || (!Array.isArray(state.parsed.workflow_runs,))) throw new Error('the list of whole runs of main answered no workflow_runs array',);
  /* oxlint-disable eslint/no-await-in-loop -- reading one run's log archive at a time keeps memory bounded. */
  for (const entry of state.parsed.workflow_runs.slice(0, RENEWAL.runsListed,)) {
    if (((typeof entry) !== 'object') || (entry === null)) continue;
    state.fields = entry as Readonly<Record<string, unknown>>;
    if (((typeof state.fields.id) !== 'number') || (!Number.isSafeInteger(state.fields.id,)) || ((state.fields.conclusion !== 'success') && (state.fields.conclusion !== 'failure')) || ((typeof state.fields.created_at) !== 'string') || (state.fields.event !== 'schedule')) continue;
    state.id = state.fields.id;
    if (state.taken >= RENEWAL.measurementsKept) break;
    state.taken += 1;
    state.logAnswer = await runGh({ args: ['api', `repos/${RENEWAL.repository}/actions/runs/${String(state.id,)}/logs`,], stdin: '', binary: true, },);
    if ((state.logAnswer.exitCode !== 0) && (state.logAnswer.stdoutBytes === undefined) && (state.logAnswer.stdout.trim() === '')) {
      state.lines.push(`measured times: skipped run ${String(state.id,)}: ${state.logAnswer.stderr.trim()}`,);
      continue;
    }
    state.logs.push(state.logAnswer.stdoutBytes === undefined ? state.logAnswer.stdout : logTextOfZip({ archive: state.logAnswer.stdoutBytes, },),);
    state.lines.push(`measured times: read run ${String(state.id,)}`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  for (const [path, text,] of await Promise.all(RENEWAL.lists.map(async function textOf(spec,): Promise<readonly [string, string]> { return [spec.path, await readText(spec.path,),]; },),)) state.current.set(path, text,);
  return { files: await renewedMeasuredTimeFiles({ current: state.current, logs: state.logs, pathExists, },), lines: state.lines, };
}

/**
 The command's entry: prints the lines and writes changed lists unless `--dry-run` is given.

 @returns nothing

 @internal
 */
async function main(): Promise<void> {
  /**
   The state the command works on.
   */
  const state: { readonly cwd: string; readonly renewal: Awaited<ReturnType<typeof renewMeasuredTimes>>; } = { cwd: process.cwd(), renewal: await renewMeasuredTimes({ readText: async function readList(path: string,): Promise<string> { return await readFile(join(process.cwd(), path,), 'utf8',); }, pathExists: async function listExists(path: string,): Promise<boolean> { try { await access(join(process.cwd(), path,),); return true; } catch (error) { void String(error,); return false; } }, runGh: async function askGithub(request) { return await runGh({ directory: process.cwd(), request, },); }, },), };
  for (const line of state.renewal.lines) process.stdout.write(`${line}\n`,);
  if (process.argv.includes('--dry-run',)) {
    for (const file of state.renewal.files) process.stdout.write(`measured times: dry run would write ${file.path}\n`,);
    if (state.renewal.files.length === 0) process.stdout.write('measured times: no number moved\n',);
    return;
  }
  await Promise.all(state.renewal.files.map(async function writeOne(file,) {
    await writeFile(join(state.cwd, file.path,), file.text, 'utf8',);
    process.stdout.write(`measured times: wrote ${file.path}\n`,);
  },),);
}

if (import.meta.main) await main();
