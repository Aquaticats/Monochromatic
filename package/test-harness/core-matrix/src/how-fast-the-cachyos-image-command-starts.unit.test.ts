/**
 How fast the built `cachyos-image` command starts and names the base image for this host, against Node writing the
 same line and doing nothing.

 The command reads the host glibc loader's CPU level report, so its one-line answer names the CachyOS image matching
 this host or the Alpine fallback. Nothing is built, no container starts and the home is a throwaway folder.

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
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/bin.mjs', import.meta.url,),);

/**
 Name the fixture image has in the answer's build argument.
 */
const IMAGE_NAME = 'speed-test-image';

/**
 Answer the command writes, one line holding the build argument and a CachyOS or Alpine image.
 */
const ANSWER_PATTERN = /^CACHYOS_IMAGE=docker\.io\/(?:cachyos\/cachyos(?:-v[34])?:latest|library\/alpine:latest)\n$/u;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 2.20 to 2.55.
 */
const MOST_TIMES_EMPTY_NODE = 4;

await describe({
  name: 'how fast the cachyos-image command starts',
  concurrency: 1,
  children: [
    it({
      name: `prints this host's base image build argument within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-cachyos-image-command-', },);
        /**
         Complete environment of the child.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({ folder: folder.path, },),
          MONOCHROMATIC_LOG_CONSOLE: 'off',
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the cachyos-image command printing this host\'s base image build argument',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            '--image-name',
            IMAGE_NAME,
            '--build-argument',
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toMatch(ANSWER_PATTERN,);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
