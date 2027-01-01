/**
 How fast the built `opensnitch-ebpf-module-rebuild` command starts up to its refusal for a kernel whose headers are not
 installed, against Node writing the same lines and doing nothing.

 The package installs kernel programs into system paths and builds a recipe, so the run is timed only up to the refusal
 that names the absent headers tree of an invented kernel release. No module is built, no installed object is read or
 replaced, and the home is a throwaway folder.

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
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/rebuild.mjs', import.meta.url,),);

/**
 Invented kernel release whose headers tree no machine holds.
 */
const ABSENT_KERNEL_RELEASE = '99.0.0-1-cachyos';

/**
 Lines the refusal message writes to standard output: the headline, the missing headers, the reassurance and the log
 path.
 */
const ANSWER_LINES = 4;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 1.31 to 1.56.
 */
const MOST_TIMES_EMPTY_NODE = 2.5;

await describe({
  name: 'how fast the opensnitch-ebpf-module-rebuild command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its missing-headers refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-opensnitch-ebpf-module-rebuild-command-', },);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the opensnitch-ebpf-module-rebuild command starting up to its missing-headers refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            '--release',
            ABSENT_KERNEL_RELEASE,
          ],
          env,
          cwd: folder.path,
          answerLines: ANSWER_LINES,
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain(`The headers for kernel ${ABSENT_KERNEL_RELEASE} are not installed`,);
            expect(run.outputText,).toContain('left as it was',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
