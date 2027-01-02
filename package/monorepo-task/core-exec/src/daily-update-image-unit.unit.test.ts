/**
 Controls for the failure record the image update helper writes: it keeps when
 the run ended and the last standard-error line that is not a download progress
 line, bounded, while the full output still reaches the journal.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawn, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  IMAGE_UPDATE_FAILURE_REASON_CHARACTERS,
} from '../dist/final/node/testing.mjs';

/**
 The built helper program the transient unit runs.
 */
const UNIT_PROGRAM = join(import.meta.dirname, '..', 'dist', 'final', 'node', 'daily-update-image-unit.mjs',);

/**
 One name of a fake backend passed to the helper.
 */
const BACKEND = 'libvirt';

/**
 A stand-in for a line mvm writes to standard error before it fails.
 */
const FIRST_LINE = 'mvm: first diagnostic line';

/**
 A stand-in for the last standard-error line a failing mvm update prints.
 */
const REASON_LINE = 'mvm: the last line that is not a download progress line';

/**
 A stand-in for a logger warning line, shaped like `formatRecord` in
 `package/logger/core/src/sink/console.ts` writes it, which is no failure line.
 */
const WARNING_LINE = '[warn] [2027-01-01T00:00:00.000Z] [mvm] renewing a template failed, and every other image still has its turn';

/**
 Stand-ins for the download progress lines `writeWithProgress` in
 `package/mvm/cli/src/download-progress.ts` writes to standard error.
 */
const PROGRESS_LINES = '\r  downloading: 1 B / 2 B (50%)\r  downloaded: 2 B total                  \n';

/**
 What the stand-in mvm writes to standard error.
 */
const STDERR_OUTPUT = `${FIRST_LINE}\n${WARNING_LINE}\n${PROGRESS_LINES}${REASON_LINE}\n\r  downloading: 3 B / 4 B (75%)`;

/**
 What one helper run answered.
 */
type UnitRun = {
  readonly exitCode: number;
  readonly failureFile: string;
  readonly stderr: string;
};

/**
 One failure record as the helper writes it.
 */
type WrittenFailureRecord = {
  readonly backend: string;
  readonly endedAt?: string;
  readonly exitCode: number;
  readonly failureLines?: readonly string[];
  readonly signal: string;
  readonly startedAt?: string;
};

/**
 Runs the built helper against a stand-in mvm that writes `stderrOutput` and
 ends with `exitCode`.

 @param folder - disposable fixture folder the stand-in and record live in

 @param exitCode - status the stand-in ends with

 @param stderrOutput - what the stand-in writes to standard error

 @returns the helper's status, standard error and failure record path

 @throws Error when the stand-in cannot be written
 */
async function runUnit({
  exitCode,
  folder,
  stderrOutput,
}: {
  readonly exitCode: number;
  readonly folder: string;
  readonly stderrOutput: string;
},): Promise<UnitRun> {
  /**
   Folder the stand-in `mvm` lives in, first on the helper's search path.
   */
  const binFolder = join(folder, 'bin',);
  await mkdir(binFolder, { recursive: true, },);
  /**
   Absolute path of the stand-in program.
   */
  const mvmProgram = join(binFolder, 'mvm',);
  // Stand-in for mvm's own standard-error output.
  await writeFile(
    mvmProgram,
    `#!/usr/bin/env node\nprocess.stderr.write(${JSON.stringify(stderrOutput,)});\nprocess.exitCode = ${String(exitCode,)};\n`,
  );
  await chmod(mvmProgram, 0o755,);
  /**
   Absolute path where the helper records the failure.
   */
  const failureFile = join(folder, 'failure.json',);
  /**
   Search path with the stand-in before the machine's own.
   */
  const searchPath = process.env.PATH === undefined
    ? binFolder
    : `${binFolder}${delimiter}${process.env.PATH}`;
  /**
   The helper child this case started.
   */
  const child = spawn(
    process.execPath,
    [
      UNIT_PROGRAM,
      '--backend',
      BACKEND,
      '--failure-file',
      failureFile,
    ],
    {
      env: {
        ...process.env,
        PATH: searchPath,
      },
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },
  );
  /**
   Standard error the helper forwarded to the journal.
   */
  const captured = { stderr: '', };
  child.stderr
    ?.on(
    'data',
    function keepStandardError(chunk: Buffer,) {
      captured.stderr += chunk.toString('utf8',);
    },
    );
  const ended = new Promise<number>(function wait(resolve,) {
    child.once(
      'close',
      function onClose(code,) {
        resolve(code ?? 1,);
      },
    );
  },);
  return {
    exitCode: await ended,
    failureFile,
    stderr: captured.stderr,
  };
}

await describe({
  name: '',
  children: [
    it({
      name: 'records when the failing update ended and every failure line mvm printed while forwarding all output',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'image-unit-',),);
        /**
         Earliest instant the run could have ended.
         */
        const before = Date.now();
        const run = await runUnit({
          exitCode: 1,
          folder: folder.path,
          stderrOutput: STDERR_OUTPUT,
        },);
        /**
         Latest instant the run could have ended.
         */
        const after = Date.now();
        expect(run.exitCode,).toBe(1,);
        expect(run.stderr,).toContain(STDERR_OUTPUT,);
        const record = JSON.parse(await readFile(run.failureFile, 'utf8',),) as WrittenFailureRecord;
        expect(record.backend,).toBe(BACKEND,);
        expect(record.exitCode,).toBe(1,);
        expect(record.signal,).toBe('',);
        expect(record.failureLines,).toEqual([FIRST_LINE, REASON_LINE,],);
        const started = Date.parse(record.startedAt ?? '',);
        const ended = Date.parse(record.endedAt ?? '',);
        expect(started,).toBeGreaterThanOrEqual(before,);
        expect(ended,).toBeGreaterThanOrEqual(started,);
        expect(ended,).toBeLessThanOrEqual(after,);
      },
    },),
    it({
      name: 'bounds a long failure line to the recorded length',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'image-unit-long-',),);
        const longReason = `mvm: ${'x'.repeat(IMAGE_UPDATE_FAILURE_REASON_CHARACTERS,)}`;
        const run = await runUnit({
          exitCode: 2,
          folder: folder.path,
          stderrOutput: `${longReason}\n`,
        },);
        expect(run.exitCode,).toBe(2,);
        expect(run.stderr,).toContain(longReason,);
        const record = JSON.parse(await readFile(run.failureFile, 'utf8',),) as WrittenFailureRecord;
        expect(record.failureLines,).toEqual([longReason.slice(0, IMAGE_UPDATE_FAILURE_REASON_CHARACTERS,),],);
      },
    },),
  ],
},);
