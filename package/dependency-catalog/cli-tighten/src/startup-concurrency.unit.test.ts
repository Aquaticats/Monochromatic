/**
 Startup concurrency of catalog-tighten.

 The entry point reads pnpm-workspace.yaml and queries pnpm for modulesDir before it
 can report a missing catalog. This test makes the workspace file a FIFO so the read
 waits for the test writer, while a stand-in pnpm creates a marker file on start.
 A sequential entry point blocks on the FIFO and never starts pnpm; a concurrent one
 starts pnpm before the workspace read finishes.

 @module
 */

import {
  spawn,
  spawnSync,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  access,
  chmod,
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  setTimeout as sleep,
} from 'node:timers/promises';
import {
  fileURLToPath,
} from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Constants

/**
 Entry point under test, run the way the repository runs it (`node <path>`).
 */
const CLI_PATH = fileURLToPath(new URL('index.ts', import.meta.url,),);

/**
 Workspace content that parses but carries no catalog, so the run completes and exits.
 */
const WORKSPACE_WITHOUT_CATALOG = "packages:\n  - 'package/*'\n";

/**
 Stand-in pnpm executable: records its start in FAKE_PNPM_MARKER, then answers modulesDir.
 This is a test stand-in, not a copy of real pnpm output.
 */
const FAKE_PNPM_SOURCE = `#!/usr/bin/env node
require('node:fs').writeFileSync(process.env.FAKE_PNPM_MARKER, '');
process.stdout.write('node_modules\\n');
`;

/**
 Upper bound for the stand-in pnpm to create its start marker.
 */
const MARKER_BOUND_MS = 2_000;

/**
 Poll interval while waiting for the stand-in pnpm marker.
 */
const MARKER_POLL_MS = 20;

/**
 Upper bound for the child process to exit after the FIFO is written.
 */
const EXIT_BOUND_MS = 2_000;

//endregion Constants

//region Helpers

/**
 Reports whether the stand-in pnpm has created its marker file.
 
 @param marker - Absolute path to the marker file
 
 @returns whether the marker file exists
 
 @example
 ```ts
 await markerExists('/scratch/pnpm-started');
 ```
 */
async function markerExists(marker: string,): Promise<boolean> {
  try {
    await access(marker,);
    return true;
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

/**
 Polls for the stand-in pnpm marker until the deadline passes.
 
 @param marker - Absolute path to the marker file
 
 @param deadline - Epoch milliseconds after which polling stops
 
 @returns whether the marker appeared before the deadline
 
 @example
 ```ts
 await waitForMarker('/scratch/pnpm-started', Date.now() + 1000);
 ```
 */
async function waitForMarker(marker: string, deadline: number,): Promise<boolean> {
  if (await markerExists(marker,))
    return true;
  if (Date.now() >= deadline)
    return false;
  await sleep(MARKER_POLL_MS,);
  return waitForMarker(marker, deadline,);
}

//endregion Helpers

await describe({
  name: 'catalog-tighten startup reads',
  children: [
    it({
      name: 'starts the pnpm modulesDir query before the workspace file finishes reading',
      skip: process.platform === 'win32'
        ? 'FIFO fixtures need a Unix filesystem'
        : false,
      fn: async () => {
        /**
         Disposable workspace and home for the run.
         */
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'catalog-tighten-startup-',),);
        /**
         Directory holding the stand-in pnpm executable.
         */
        const binDirectory = join(directory.path, 'bin',);
        await mkdir(binDirectory,);
        /**
         Path the stand-in pnpm writes once it starts.
         */
        const marker = join(directory.path, 'pnpm-started',);
        /**
         FIFO the entry point reads as pnpm-workspace.yaml.
         */
        const workspaceFifo = join(directory.path, 'pnpm-workspace.yaml',);
        /**
         Executable path for the stand-in pnpm.
         */
        const standInPnpm = join(binDirectory, 'pnpm',);
        await writeFile(standInPnpm, FAKE_PNPM_SOURCE,);
        await chmod(standInPnpm, 0o755,);
        /**
         Result of creating the FIFO fixture.
         */
        const fifoCreation = spawnSync('mkfifo', [workspaceFifo,],);
        expect(fifoCreation.status,).toBe(0,);

        /**
         Running entry point whose output the test does not need.
         */
        const child = spawn(
          process.execPath,
          [CLI_PATH,],
          {
            cwd: directory.path,
            env: {
              ...process.env,
              HOME: directory.path,
              PATH: `${binDirectory}:${process.env.PATH ?? ''}`,
              FAKE_PNPM_MARKER: marker,
            },
            stdio: 'ignore',
          },
        );
        /**
         Cleanup guard for a child that has not exited when the test ends.
         */
        await using childGuard = {
          [Symbol.asyncDispose]: function stopChild(): Promise<void> {
            if (child.exitCode === null)
              child.kill();
            return Promise.resolve();
          },
        };
        /**
         Pending child exit, resolved by the runner's exit event.
         */
        const exited = once(child, 'exit',);
        /**
         Deadline for the stand-in pnpm start marker.
         */
        const markerDeadline = Date.now() + MARKER_BOUND_MS;
        /**
         Whether the stand-in pnpm started before the workspace FIFO was written.
         */
        const sawMarker = await waitForMarker(marker, markerDeadline,);
        // Writing the FIFO releases the workspace read so the child can finish either way.
        await writeFile(workspaceFifo, WORKSPACE_WITHOUT_CATALOG,);
        await Promise.race([
          exited,
          sleep(EXIT_BOUND_MS,),
        ],);
        expect(sawMarker,).toBe(true,);
      },
    },),
  ],
},);
