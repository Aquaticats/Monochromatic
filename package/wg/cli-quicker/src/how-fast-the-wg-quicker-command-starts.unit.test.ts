/**
 How fast the built `wg-quicker` command starts up to its refusal of a mistyped
 interface name, against Node writing the same line and doing nothing.

 The command refuses the name at its command line, before it asks for root,
 reads a config, starts a program or reaches a device, and its first word on
 standard error is the Node error report of that refusal.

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
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/**
 An interface name with a space in it, which the command line refuses before
 anything is read or started.
 */
const MISTYPED_INTERFACE_NAME = 'bad name';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n2-standard-4 (4 vCPUs, 16 GiB, Node 26.15.1), five runs of five turns each: 2.12 to 2.36. Before the subcommand modules were loaded only where used, the same five runs measured 2.48 to 2.69.
 */
const MOST_TIMES_EMPTY_NODE = 4;

await describe({
  name: 'how fast the wg-quicker command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its mistyped-name refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-wg-quicker-command-', },);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the wg-quicker command starting up to its mistyped-name refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            'up',
            MISTYPED_INTERFACE_NAME,
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          answerStream: 'stderr',
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('is not a usable interface name',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
