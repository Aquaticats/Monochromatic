/**
 The matrix itself refuses to run nothing and accepts a timeout bound for each cell (issues #2480 and #2478).

 A run with an empty axis, a non-positive concurrency or excludes that leave no combination throws before any cell
 starts, so a caller cannot mistake a matrix that ran nothing for a passing run. A cell that outlives the timeout is
 killed and fails the matrix instead of stalling it.

 @module
 */

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { matrix, } from '../dist/final/node/index.mjs';

/**
 Unique prefix avoids collisions with parallel test runs.
 */
const TEST_DIR_PREFIX = 'matrix-options-test';

/**
 A file path that exists for no test; options that fail validation must throw before any cell runs it.
 */
const ANY_TEST_FILE = '/nonexistent/matrix-option-validation.unit.matrix.test.ts';

/**
 Bound given to the cell, milliseconds; shorter than the fixture's own hold so the bound ends it.
 */
const CELL_TIMEOUT_MS = 1_000;

/**
 How long the fixture holds when nothing kills it, milliseconds; long enough for the red run to end on its own.
 */
const FIXTURE_HOLD_MS = 3_000;

/**
 Disposable scratch directory that cleans itself up via `Symbol.asyncDispose`.
 */
type ScratchDir = {
  /** Absolute path to the scratch directory */
  readonly path: string;
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable scratch directory for the matrix timeout fixture.

 @param id - unique suffix for this test's directory

 @returns disposable scratch directory handle
 */
async function createScratchDir(id: string,): Promise<ScratchDir> {
  /**
   Absolute path of the new directory.
   */
  const path = await mkdtemp(join(scratchRoot(), `${TEST_DIR_PREFIX}-${id}-`,),);

  return {
    path,
    [Symbol.asyncDispose]: async function cleanup(): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
        );
    },
  };
}

/**
 Script the host cell runs: writes its process id and waits longer than the matrix timeout.

 @param pidPath - file that receives this process's id

 @returns the script's source text
 */
function slowHostCellScript(pidPath: string,): string {
  return [
    'import { writeFileSync } from \'node:fs\';',
    `writeFileSync(${JSON.stringify(pidPath,)}, String(process.pid,), 'utf8');`,
    `setTimeout(() => {}, ${String(FIXTURE_HOLD_MS,)});`,
    '',
  ].join('\n',);
}

/**
 Awaits a matrix run and returns the error it rejects with, or `undefined` when it resolves.

 @param probe - matrix run expected to reject

 @returns the rejection, or `undefined` when the run resolved
 */
async function rejectionOf(probe: () => Promise<void>,): Promise<unknown> {
  try {
    await probe();
  }
  catch (error: unknown) {
    return error;
  }
  return undefined;
}

/**
 Joins the names and messages of an error and its `.cause` chain so a test can find a reason wrapped by the harness.

 @param error - thrown value to read

 @returns every name and message in the chain, one per line
 */
function errorChainText(error: unknown,): string {
  if (!Error.isError(error,))
    return String(error,);
  /**
   Error narrowed with its cause, which is absent on the leaf error that carries the message a test looks for.
   */
  const caught = error as Error & { readonly cause?: unknown; };
  const cause = caught.cause;
  const causeText = cause === undefined ? '' : `\n${errorChainText(cause,)}`;
  return `${caught.name}: ${caught.message}${causeText}`;
}

/**
 Tells whether a process id names a live process.
 A process that no longer exists answers `ESRCH`; any other failure is rethrown rather than read as gone.

 @param pid - process id to check

 @returns whether the process exists
 */
function processAlive(pid: number,): boolean {
  try {
    process.kill(pid, 0,);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ESRCH'))
      return false;
    throw error;
  }
}

/**
 Checks that one invalid matrix options object rejects with a message naming what is wrong.

 @param probe - matrix run expected to reject

 @param expectedText - phrase the error message must contain

 @returns resolves when the run rejected with an error carrying the phrase
 */
async function expectRejectionNaming({
  probe,
  expectedText,
}: {
  readonly probe: () => Promise<void>;
  readonly expectedText: string;
},): Promise<void> {
  const caught = await rejectionOf(probe,);

  expect(caught,).toBeInstanceOf(Error,);
  expect((caught as Error).message,).toContain(expectedText,);
}

await describe({
  name: matrix.name,
  children: [
    it({
      name: 'rejects an empty os axis',
      fn: async () => {
        await expectRejectionNaming({
          probe: async function runEmptyOsMatrix(): Promise<void> {
            await matrix({
              os: [],
              files: [ANY_TEST_FILE,],
            },);
          },
          expectedText: 'os',
        },);
      },
    },),

    it({
      name: 'rejects an empty user axis',
      fn: async () => {
        await expectRejectionNaming({
          probe: async function runEmptyUserMatrix(): Promise<void> {
            await matrix({
              os: ['host:',],
              user: [],
              files: [ANY_TEST_FILE,],
            },);
          },
          expectedText: 'user',
        },);
      },
    },),

    it({
      name: 'rejects an empty runtime axis',
      fn: async () => {
        await expectRejectionNaming({
          probe: async function runEmptyRuntimeMatrix(): Promise<void> {
            await matrix({
              os: ['host:',],
              runtime: [],
              files: [ANY_TEST_FILE,],
            },);
          },
          expectedText: 'runtime',
        },);
      },
    },),

    it({
      name: 'rejects an explicit empty files list',
      fn: async () => {
        await expectRejectionNaming({
          probe: async function runEmptyFilesMatrix(): Promise<void> {
            await matrix({
              os: ['host:',],
              files: [],
            },);
          },
          expectedText: 'files',
        },);
      },
    },),

    it({
      name: 'rejects a zero concurrency',
      fn: async () => {
        await expectRejectionNaming({
          probe: async function runZeroConcurrencyMatrix(): Promise<void> {
            await matrix({
              os: ['host:',],
              files: [ANY_TEST_FILE,],
              concurrency: 0,
            },);
          },
          expectedText: 'concurrency',
        },);
      },
    },),

    it({
      name: 'rejects a negative concurrency',
      fn: async () => {
        await expectRejectionNaming({
          probe: async function runNegativeConcurrencyMatrix(): Promise<void> {
            await matrix({
              os: ['host:',],
              files: [ANY_TEST_FILE,],
              concurrency: -1,
            },);
          },
          expectedText: 'concurrency',
        },);
      },
    },),

    it({
      name: 'rejects excludes that leave no combination',
      fn: async () => {
        await expectRejectionNaming({
          probe: async function runFullyExcludedMatrix(): Promise<void> {
            await matrix({
              os: ['host:',],
              files: [ANY_TEST_FILE,],
              exclude: [{ os: 'host:', },],
            },);
          },
          expectedText: 'no combinations',
        },);
      },
    },),

    it({
      name: 'kills a cell that outlives the matrix timeout',
      fn: async () => {
        await using dir = await createScratchDir('timeout',);
        /**
         File where the fixture writes its process id before holding.
         */
        const pidPath = join(dir.path, 'matrix-cell.pid',);
        /**
         Script the host cell runs through this process's `node`.
         */
        const scriptPath = join(dir.path, 'slow-matrix-cell.ts',);
        await writeFile(scriptPath, slowHostCellScript(pidPath,), 'utf8',);

        /**
         The rejection the matrix produced for its timed-out cell.
         */
        const caught = await rejectionOf(async function runBoundedMatrix(): Promise<void> {
          await matrix({
            os: ['host:',],
            runtime: ['node',],
            files: [scriptPath,],
            timeout: CELL_TIMEOUT_MS,
          },);
        },);

        expect(caught,).toBeInstanceOf(Error,);
        expect(errorChainText(caught,),).toContain(
          `timed out after ${String(CELL_TIMEOUT_MS,)} ms`,
        );
        /**
         Process id the fixture wrote before the timeout ended it.
         */
        const pid = Number(await readFile(pidPath, 'utf8',),);
        expect(processAlive(pid,),).toBe(false,);
      },
    },),
  ],
},);
