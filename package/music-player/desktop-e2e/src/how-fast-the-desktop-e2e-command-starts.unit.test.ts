/**
 How fast `music-player-desktop-e2e` starts up to its missing release binary refusal, against Node writing the same
 lines and doing nothing.

 The command cannot run its suite without the built app, and this test must not open a window or reach PipeWire. The
 fixture is an empty app folder with no release binary, a compositor path that is never reached and no program on the
 child's search path; the refusal names the missing binary. The command runs from its TypeScript source, as the
 package's `run` task starts it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 End-to-end runner command the package's `run` task starts from its TypeScript source.
 */
const COMMAND_PATH = fileURLToPath(new URL('cli.ts', import.meta.url,),);

/**
 Lines the command logs on standard output before its precondition refusal: the app folder and the compositor path.
 */
const ANSWER_LINES = 2;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 14.87 to 15.56.
 */
const MOST_TIMES_EMPTY_NODE = 23.5;

await describe({
  name: 'how fast the desktop e2e command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its missing release binary refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-desktop-e2e-command-', },);
        /**
         App folder the command is pointed at, which holds no built release binary.
         */
        const appDir = join(folder.path, 'app',);
        /**
         Folder holding no program, so no compositor or PipeWire helper is found on the search path.
         */
        const noPrograms = join(folder.path, 'no-programs',);
        await Promise.all([
          mkdir(appDir,),
          mkdir(noPrograms,),
        ],);
        /**
         Complete environment of the child, with its own output and scratch folders.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({
            folder: folder.path,
            programPath: noPrograms,
          },),
          E2E_COMPOSITOR: join(folder.path, 'compositor',),
          E2E_OUT: join(folder.path, 'out',),
          E2E_TMP: join(folder.path, 'tmp-agent',),
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the desktop e2e command starting up to its missing release binary refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            '--app-dir',
            appDir,
          ],
          env,
          cwd: folder.path,
          answerLines: ANSWER_LINES,
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('the release binary ',);
            expect(run.errorText,).toContain(join(
              appDir,
              'target',
              'release',
              'music-player',
            ),);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
