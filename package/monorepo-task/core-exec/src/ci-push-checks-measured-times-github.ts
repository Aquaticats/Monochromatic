/**
 Asking GitHub for the newest finished whole runs of `main` and reading their job logs.

 A whole run is a finished scheduled run: the scheduled workflow starts the whole Linux profile over the whole tree, so
 every measured-time list is measured by it, while a push run measures only the packages it selected. One API call
 lists the newest completed scheduled runs; each of the up to three newest that ended `success` or `failure` has its
 log read once with `gh run view --log`.

 @module
 */

import {
  MEASUREMENTS_KEPT,
} from './ci-push-checks-measured-times-measurements.ts';
import { inflateRawSync, } from 'node:zlib';

//region Asking GitHub

/**
 What one `gh` call answered.
 */
export type MeasuredTimesGhAnswer = {
  /**
   The exit status.
   */
  readonly exitCode: number;
  /**
   Standard output.
   */
  readonly stdout: string;
  /**
   Standard output as bytes, when the caller asked for binary output such as a log archive.
   */
  readonly stdoutBytes?: Uint8Array;
  /**
   Standard error.
   */
  readonly stderr: string;
};

/**
 How the renewal asks GitHub.
 */
export type MeasuredTimesGhRunner = (request: {
  readonly args: readonly string[];
  readonly stdin: string;
  /**
   Whether the command's answer is binary and must be collected as bytes.
   */
  readonly binary?: boolean;
}) => Promise<MeasuredTimesGhAnswer>;

/**
 The repository as `gh api` fills it in.
 */
const REPOSITORY = '{owner}/{repo}';

/**
 The workflow whose runs are read.
 */
const PUSH_CHECKS_WORKFLOW_FILE = 'push-checks.yml';

/**
 How many completed scheduled runs are listed to find the newest finished ones past any cancelled one.
 */
const RUNS_LISTED = 10;

/**
 One finished whole run of `main`.
 */
export type WholeRun = {
  /**
   The run's identifier.
   */
  readonly id: number;
  /**
   How the run ended: `success` or `failure`.
   */
  readonly conclusion: string;
  /**
   The moment GitHub created the run.
   */
  readonly createdAt: string;
};

/**
 The query that lists the newest completed scheduled runs of `main`.
 */
const WHOLE_RUNS_QUERY = `branch=main&event=schedule&status=completed&per_page=${String(RUNS_LISTED,)}`;

/**
 Whether text is a non-empty string.

 @param value - a field of a parsed JSON object

 @returns whether it is text

 @example
 ```ts
 isText('a'); // true
 ```
 */
function isText(value: unknown,): value is string {
  return (typeof value) === 'string';
}

/**
 One run from the API's answer.

 @param value - one parsed `workflow_runs` entry

 @returns the run, or nothing for an entry without the fields read here

 @example
 ```ts
 wholeRunOf({ id: 1, conclusion: 'success', created_at: '2026-12-26T05:00:00Z', event: 'schedule' });
 ```
 */
function wholeRunOf(value: unknown,): WholeRun | undefined {
  if (((typeof value) !== 'object') || (value === null)) return undefined;
  /**
   The run's fields read here.
   */
  const fields = value as Readonly<Record<string, unknown>>;
  /**
   The run identifier.
   */
  const id = fields.id;
  /**
   How the run ended.
   */
  const conclusion = fields.conclusion;
  /**
   When the run was created.
   */
  const createdAt = fields.created_at;
  /**
   The event that started the run.
   */
  const event = fields.event;
  if (((typeof id) !== 'number') || (!Number.isSafeInteger(id,)) || (!isText(conclusion,)) || (!isText(createdAt,)) || (event !== 'schedule')) return undefined;
  if ((conclusion !== 'success') && (conclusion !== 'failure')) return undefined;
  return {
    id,
    conclusion,
    createdAt,
  };
}

/**
 The newest finished whole runs of `main`, at most three.

 @param runGh - how the renewal asks GitHub

 @returns the runs, newest first

 @throws Error when GitHub's answer cannot be read or names no run list

 @example
 ```ts
 await newestWholeRuns({ runGh });
 ```
 */
export async function newestWholeRuns({
  runGh,
}: {
  readonly runGh: MeasuredTimesGhRunner;
},): Promise<readonly WholeRun[]> {
  /**
   What `gh api` answered.
   */
  const answer = await runGh({
    args: [
      'api',
      '--method',
      'GET',
      `repos/${REPOSITORY}/actions/workflows/${PUSH_CHECKS_WORKFLOW_FILE}/runs?${WHOLE_RUNS_QUERY}`,
    ],
    stdin: '',
  },);
  if (answer.exitCode !== 0) throw new Error(`the list of whole runs of main failed (gh exit status ${String(answer.exitCode,)}): ${answer.stderr.trim()}`,);
  /**
   The parsed answer.
   */
  let parsed: unknown;
  try {
    parsed = JSON.parse(answer.stdout,);
  }
  catch (error) {
    throw new Error(
      `the list of whole runs of main was not JSON: ${String(error,)}`,
      { cause: error, },
    );
  }
  if (((typeof parsed) !== 'object') || (parsed === null) || (!('workflow_runs' in parsed)) || (!Array.isArray(parsed.workflow_runs,))) throw new Error('the list of whole runs of main answered no workflow_runs array',);
  return parsed.workflow_runs
    .map(wholeRunOf,)
    .filter(function isRun(run: WholeRun | undefined,): run is WholeRun {
      return run !== undefined;
    },)
    .slice(
      0,
      MEASUREMENTS_KEPT,
    );
}

/**
 The central directory end signature of a zip archive.
 */
const ZIP_END_SIGNATURE = 0x06054b50;

/**
 The central directory entry signature of a zip archive.
 */
const ZIP_CENTRAL_SIGNATURE = 0x02014b50;

/**
 How many bytes an end-of-central-directory record takes.
 */
const ZIP_END_SIZE = 22;

/**
 The largest zip comment, in bytes.
 */
const ZIP_MAX_COMMENT = 65_535;

/**
 Reads the UTF-8 text of one stored or deflated zip entry.

 @param archive - the zip archive's bytes
 @param start - where the entry's compressed bytes begin
 @param length - how many bytes the entry takes
 @param method - the zip compression method
 @returns the entry's text
 */
function zipEntryTextOf(
  archive: Uint8Array,
  start: number,
  length: number,
  method: number,
): string {
  /**
   The entry's bytes.
   */
  const data = archive.slice(start, start + length,);
  if (method === 0) return Buffer.from(data,).toString('utf8',);
  if (method === 8) return inflateRawSync(data,).toString('utf8',);
  throw new Error(`the log archive uses unknown zip compression method ${String(method,)}`,);
}

/**
 Turns a GitHub workflow-run log zip into the text `gh run view --log` prints: each job's lines prefixed with the job
 display name.

 @param archive - the zip archive's bytes from `gh api .../actions/runs/<id>/logs`
 @returns the combined log text
 @throws Error when the archive has no central directory or a malformed entry
 */
export function runLogTextOfZip({ archive, }: { readonly archive: Uint8Array; },): string {
  /**
   The archive's data view.
   */
  const view = new DataView(archive.buffer, archive.byteOffset, archive.byteLength,);
  /**
   Where the end-of-central-directory record starts.
   */
  let end = -1;
  for (let offset = archive.byteLength - ZIP_END_SIZE; offset >= Math.max(0, archive.byteLength - ZIP_END_SIZE - ZIP_MAX_COMMENT,); offset -= 1) {
    if (view.getUint32(offset, true,) === ZIP_END_SIGNATURE) {
      end = offset;
      break;
    }
  }
  if (end < 0) throw new Error('the log archive holds no zip central directory',);
  /**
   How many central directory entries the archive holds.
   */
  const entries = view.getUint16(end + 10, true,);
  /**
   Where the central directory starts.
   */
  let central = view.getUint32(end + 16, true,);
  /**
   Every job's prefixed lines.
   */
  const lines: string[] = [];
  for (let entry = 0; entry < entries; entry += 1) {
    if (view.getUint32(central, true,) !== ZIP_CENTRAL_SIGNATURE) throw new Error(`the log archive entry ${String(entry,)} has no central header`,);
    /**
     The entry's compression method.
     */
    const method = view.getUint16(central + 10, true,);
    /**
     The entry's compressed size.
     */
    const compressedSize = view.getUint32(central + 20, true,);
    /**
     The entry name's length.
     */
    const nameLength = view.getUint16(central + 28, true,);
    /**
     The entry's extra field length.
     */
    const extraLength = view.getUint16(central + 30, true,);
    /**
     The entry's comment length.
     */
    const commentLength = view.getUint16(central + 32, true,);
    /**
     Where the entry's local header starts.
     */
    const local = view.getUint32(central + 42, true,);
    /**
     The entry's file name.
     */
    const name = Buffer.from(archive.buffer, archive.byteOffset + central + 46, nameLength,).toString('utf8',);
    central += 46 + nameLength + extraLength + commentLength;
    // The nested system.txt entries hold runner setup; the top-level file holds the job's steps.
    if (name.includes('/',)) continue;
    /**
     How the top-level file's name begins.
     */
    const nameMatch = /^\d+_(.+)\.txt$/u.exec(name,);
    if (nameMatch === null) continue;
    /**
     The job display name, with the slash of a shard label restored.
     */
    const job = (nameMatch[1] ?? '').replace(/_([0-9]+)_([0-9]+)$/u, '($1/$2)',);
    /**
     The local header's file name length.
     */
    const localNameLength = view.getUint16(local + 26, true,);
    /**
     The local extra field's length.
     */
    const localExtraLength = view.getUint16(local + 28, true,);
    /**
     The entry's text, without a byte-order mark on its first line.
     */
    const raw = zipEntryTextOf(
      archive,
      local + 30 + localNameLength + localExtraLength,
      compressedSize,
      method,
    ).replace(/^\uFEFF/u, '',);
    for (const line of raw.split('\n',)) {
      if (line !== '') lines.push(`${job}\tUNKNOWN STEP\t${line}`,);
    }
  }
  return lines.length === 0 ? '' : `${lines.join('\n',)}\n`;
}

/**
 One run's full job log text.

 @param runGh - how the renewal asks GitHub

 @param runId - the run's identifier

 @returns the log text

 @throws Error when `gh` could not read the log at all

 @example
 ```ts
 await jobLogTextOfRun({ runGh, runId: 1 });
 ```
 */
export async function jobLogTextOfRun({
  runGh,
  runId,
}: {
  readonly runGh: MeasuredTimesGhRunner;
  readonly runId: number;
}): Promise<string> {
  /**
   What `gh` answered.
   */
  const answer = await runGh({
    args: [
      'api',
      `repos/${REPOSITORY}/actions/runs/${String(runId,)}/logs`,
    ],
    stdin: '',
    binary: true,
  },);
  if (answer.stdoutBytes !== undefined) return runLogTextOfZip({ archive: answer.stdoutBytes, },);
  if ((answer.exitCode !== 0) && (answer.stdout.trim() === '')) throw new Error(`the log of run ${String(runId,)} could not be read (gh exit status ${String(answer.exitCode,)}): ${answer.stderr.trim()}`,);
  return answer.stdout;
}
