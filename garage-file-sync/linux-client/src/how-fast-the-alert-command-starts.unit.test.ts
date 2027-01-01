/**
 How fast the alert entry systemd starts after each clean Garage sync run
 starts and answers that no streak is open, against Node writing the same line
 and doing nothing.

 The fixture holds a throwaway home with no streak file and a bus address that
 leads nowhere, so the entry reads no state, shows nothing on any desktop, and
 answers from its own recovery path.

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
import { fileURLToPath, } from 'node:url';

/**
 Alert entry the unit files run with Node.
 */
const COMMAND_PATH = fileURLToPath(new URL('alert.ts', import.meta.url,),);

/**
 Unit name the recovery template starts the entry for.
 */
const SYNC_UNIT = 'rclone-bisync-garage.service';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n2-standard-4 (4 vCPUs, 16 GiB, Node 26.15.1), five runs of five turns each: 8.40 to 8.82.
 */
const MOST_TIMES_EMPTY_NODE = 13.5;

await describe({
  name: 'how fast the alert command starts',
  concurrency: 1,
  children: [
    it({
      name: `answers a clean run with no open streak within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-alert-command-', },);
        /**
         Complete environment of the child, with what the success template
         passes about the clean run and no bus address at all.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({ folder: folder.path, },),
          MONITOR_SERVICE_RESULT: 'success',
          MONITOR_EXIT_CODE: 'exited',
          MONITOR_EXIT_STATUS: '0',
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the alert command answering a clean run with no open streak',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            SYNC_UNIT,
            '--trigger=unit-succeeded',
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('finished cleanly with no open streak',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
