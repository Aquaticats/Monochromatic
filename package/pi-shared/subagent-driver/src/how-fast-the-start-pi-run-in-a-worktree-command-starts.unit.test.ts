/**
 How fast the built `start-pi-run-in-a-worktree` command starts up to its
 refusal of a command line that names no run name, against Node writing the
 same line and doing nothing.

 The command refuses an incomplete command line before it reads the checkout,
 the pools, the runs folder or any unit, and its refusal is a plain line naming
 the option and the usage, with no stack.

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
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/start-pi-run-in-a-worktree.mjs', import.meta.url,),);

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n2-standard-4 (4 vCPUs, 16 GiB, Node 26.15.1), five runs of five turns each: 2.46 to 3.33. Before the start sequence was loaded only after the command line was accepted, the same five runs measured 4.16 to 4.60.
 */
const MOST_TIMES_EMPTY_NODE = 5;

await describe({
  name: 'how fast the start-pi-run-in-a-worktree command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its missing-name refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-start-run-command-', },);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the start-pi-run-in-a-worktree command starting up to its missing-name refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          env,
          cwd: folder.path,
          answerLines: 1,
          answerStream: 'stderr',
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('--name is required.',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
