/**
 How fast the `deps-update` command starts and runs a stand-in `pnpm update`, against Node writing the same line and
 doing nothing.

 The fixture is a small workspace folder and a stand-in `pnpm` first on the child's search path that writes one line to
 standard error and exits 0, so no real update runs and no network or installed package is touched. The command runs from
 its TypeScript source, as the root `deps:update` task starts it. The logger's console output is off, so the stand-in's
 line is the answer.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Update command the root `deps:update` task starts from its TypeScript source.
 */
const COMMAND_PATH = fileURLToPath(new URL('index.ts', import.meta.url,),);

/**
 Line the stand-in `pnpm` writes to standard error once its update is done.
 */
const STAND_IN_PNPM_OUTPUT = 'stand-in pnpm update succeeded';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
Measured 2026-12-25 on a rented Google Cloud c3-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 7.09 to 7.51.
 */
const MOST_TIMES_EMPTY_NODE = 11.5;

await describe({
  name: 'how fast the deps-update command starts',
  concurrency: 1,
  children: [
    it({
      name: `runs a stand-in pnpm update within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-deps-update-command-', },);
        /**
         Folder holding the stand-in `pnpm`, the only program on the child's search path.
         */
        const programs = join(folder.path, 'programs',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: {
            pnpm: `process.stderr.write(${JSON.stringify(`${STAND_IN_PNPM_OUTPUT}\n`,)});\n`,
          },
        },);
        await writeFile(
          join(folder.path, 'pnpm-workspace.yaml',),
          'packages: []\n',
          'utf8',
        );
        /**
         Complete environment of the child, with the logger's console output off.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({
            folder: folder.path,
            programPath: programs,
          },),
          MONOCHROMATIC_LOG_CONSOLE: 'off',
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the deps-update command running its stand-in pnpm update',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          env,
          cwd: folder.path,
          answerLines: 1,
          answerStream: 'stderr',
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain(STAND_IN_PNPM_OUTPUT,);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
