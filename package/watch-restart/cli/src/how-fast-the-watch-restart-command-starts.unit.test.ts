/**
 How fast the built `watch-restart` command starts and answers with its watched child's first line, against Node
 writing the same line and doing nothing.

 The fixture watches one small folder and runs a child that writes one line and exits. The logger's console output is
 switched off so the child's line is the only line on standard output, and the watcher is stopped with SIGTERM once
 that line has arrived.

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
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/cli.mjs', import.meta.url,),);

/**
 Child program the watcher starts, which writes one line and exits.
 */
const CHILD_PROGRAM = String.raw`process.stdout.write("ready\n")`;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 6.57 to 7.08.
 */
const MOST_TIMES_EMPTY_NODE = 11;

await describe({
  name: 'how fast the watch-restart command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts its watched child within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-watch-restart-command-', },);
        /**
         Watched source folder of the fixture.
         */
        const sourceFolder = join(folder.path, 'src',);
        await mkdir(sourceFolder, { recursive: true, },);
        await writeFile(join(sourceFolder, 'server.js',), 'export const server = 1;\n', 'utf8',);
        /**
         Complete environment of the child, with the logger's console output off so the child's line is the answer.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({
            folder: folder.path,
            programPath: `${dirname(process.execPath,)}:/usr/bin:/bin`,
          },),
          MONOCHROMATIC_LOG_CONSOLE: 'off',
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the watch-restart command starting its watched child',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            '-w',
            'src',
            '--',
            'node',
            '--eval',
            CHILD_PROGRAM,
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          stopSignalAfterAnswer: 'SIGTERM',
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('ready',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
