/**
 A matrix cell whose process outlives its timeout is killed and fails the cell with a timeout error (issue #2478).

 Each fixture holds for longer than the bound and writes its own process id before holding, so the red run against
 code without the bound ends on its own instead of hanging the test, and the green run proves the process is gone
 rather than merely unawaited.

 @module
 */

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  chmod,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  runContainer,
  runHost,
} from '../dist/final/node/index.mjs';

/**
 Unique prefix avoids collisions with parallel test runs.
 */
const TEST_DIR_PREFIX = 'matrix-cell-timeout-test';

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
 Creates a disposable scratch directory for a timeout fixture.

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
 Script the host cell runs: writes its process id and waits longer than the cell's bound.
 A module import starts it as an ES module under Node's type stripping.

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
 Stand-in `podman` program the container cell runs: writes its process id and waits longer than the cell's bound.
 An extensionless executable runs as CommonJS, so it uses `require`.

 @param pidPath - file that receives this process's id

 @returns the stand-in's source text
 */
function slowPodmanStandInScript(pidPath: string,): string {
  return [
    '#!/usr/bin/env node',
    `require('node:fs').writeFileSync(${JSON.stringify(pidPath,)}, String(process.pid,), 'utf8');`,
    `setTimeout(() => {}, ${String(FIXTURE_HOLD_MS,)});`,
    '',
  ].join('\n',);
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
 Awaits a probe and returns the error it rejects with, or `undefined` when it resolves.

 @param probe - operation expected to reject

 @returns the rejection, or `undefined` when the operation resolved
 */
async function rejectionOf(probe: () => Promise<string>,): Promise<unknown> {
  try {
    await probe();
  }
  catch (error: unknown) {
    return error;
  }
  return undefined;
}

/**
 Disposable that puts a directory first on `PATH` until it is disposed.
 */
type PathRestoration = {
  /** Restores `PATH` to the value the process had */
  [Symbol.dispose]: () => void;
};

/**
 Puts `directory` first on `PATH` until the returned handle is disposed.

 @param directory - directory a probe has to find its program in

 @returns handle whose `Symbol.dispose` restores `PATH`
 */
function directoryFirstOnPath(directory: string,): PathRestoration {
  /**
   `PATH` as the process had it, restored when the probe is done.
   */
  const previousPath = process.env.PATH ?? '';

  process.env.PATH = `${directory}${delimiter}${previousPath}`;

  return {
    [Symbol.dispose]: function restorePath(): void {
      process.env.PATH = previousPath;
    },
  };
}

/**
 Runs one probe with a directory first on `PATH`, and restores the previous value afterwards.

 @param directory - directory the probe has to find its program in

 @param probe - the run to make with that `PATH`

 @returns whatever the probe resolves with
 */
async function withDirectoryFirstOnPath({
  directory,
  probe,
}: {
  readonly directory: string;
  readonly probe: () => Promise<string>;
},): Promise<string> {
  using pathRestoration: PathRestoration = directoryFirstOnPath(directory,);

  return await probe();
}

await describe({
  name: 'cell timeout',
  concurrency: 1,
  children: [
    it({
      name: 'runHost kills a host cell that outlives its timeout',
      fn: async () => {
        await using dir = await createScratchDir('host',);
        /**
         File where the fixture writes its process id before holding.
         */
        const pidPath = join(dir.path, 'host-cell.pid',);
        /**
         Script the host backend runs through this process's `node`.
         */
        const scriptPath = join(dir.path, 'slow-host-cell.ts',);
        await writeFile(scriptPath, slowHostCellScript(pidPath,), 'utf8',);

        /**
         The rejection the bounded cell produced.
         */
        const caught = await rejectionOf(async function runBoundedHostCell(): Promise<string> {
          return await runHost({
            combination: {
              file: scriptPath,
              os: 'host:',
              user: 'root',
              runtime: 'node',
            },
            timeout: CELL_TIMEOUT_MS,
          },);
        },);

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain(
          `timed out after ${String(CELL_TIMEOUT_MS,)} ms`,
        );
        /**
         Process id the fixture wrote before the bound ended it.
         */
        const pid = Number(await readFile(pidPath, 'utf8',),);
        expect(processAlive(pid,),).toBe(false,);
      },
    },),

    it({
      name: 'runContainer kills a container cell that outlives its timeout',
      fn: async () => {
        await using dir = await createScratchDir('container',);
        /**
         File where the stand-in writes its process id before holding.
         */
        const pidPath = join(dir.path, 'container-cell.pid',);
        /**
         Stand-in for the real `podman`, found on `PATH` before it.
         */
        const standInPath = join(dir.path, 'podman',);
        await writeFile(standInPath, slowPodmanStandInScript(pidPath,), 'utf8',);
        await chmod(standInPath, 0o755,);

        /**
         The rejection the bounded cell produced.
         */
        const caught = await rejectionOf(async function runBoundedContainerCell(): Promise<string> {
          return await withDirectoryFirstOnPath({
            directory: dir.path,
            probe: async function runContainerWithPath(): Promise<string> {
              return await runContainer({
                combination: {
                  file: '/workspace/test.unit.matrix.test.ts',
                  os: 'container:ubuntu',
                  user: 'root',
                  runtime: 'node',
                },
                monorepoRoot: dir.path,
                timeout: CELL_TIMEOUT_MS,
              },);
            },
          },);
        },);

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain(
          `timed out after ${String(CELL_TIMEOUT_MS,)} ms`,
        );
        /**
         Process id the stand-in wrote before the bound ended it.
         */
        const pid = Number(await readFile(pidPath, 'utf8',),);
        expect(processAlive(pid,),).toBe(false,);
      },
    },),
  ],
},);
