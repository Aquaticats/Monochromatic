/**
 How fast the built `mvm` command starts to its `--version` refusal, against an empty Node program in turns.

 The command refuses `--version` after printing its help text to standard error, so the
 timed part is the program's own start and argument parsing before it reaches that refusal.
 The fixture is a throwaway home with no credential and a search path holding no provider
 command, so no backend runs and no network request leaves the machine.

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
 Built command the package's manifest names for a published install.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/cli.published.mjs', import.meta.url,),);

/**
 Lines `mvm --version` writes on standard error: its help text and the refused option line.
 */
const VERSION_ANSWER_LINES = 40;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1):
 five turns of five timed pairs: 5.16 to 7.27 times the control.
 */
const MOST_TIMES_EMPTY_NODE = 11;

await describe({
  name: 'how fast the mvm command starts',
  concurrency: 1,
  children: [
    it({
      name: `refuses --version within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-mvm-command-', },);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of mvm --version',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: ['--version',],
          env,
          cwd: folder.path,
          answerLines: VERSION_ANSWER_LINES,
          answerStream: 'stderr',
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('mvm - ephemeral VM manager',);
            expect(run.errorText,).toContain('Unexpected option or subcommand',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
