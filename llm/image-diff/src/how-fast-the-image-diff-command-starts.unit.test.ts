/**
 How fast the built `image-diff` command starts up to its refusal when no API key is set, against Node writing the same
 line and doing nothing.

 The command cannot compare images without its paid providers, so the run is timed only up to the refusal that names
 the missing Voyage AI key. The fixture holds two tiny PNG files, no credential and a throwaway home, and no request
 leaves the machine.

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
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/cli.mjs', import.meta.url,),);

/**
 Bytes of a 1 by 1 PNG image, the smallest valid input the command can read.
 */
const ONE_PIXEL_PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9Zq4sAAAAASUVORK5CYII=',
  'base64',
);

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 4.45 to 4.90.
 */
const MOST_TIMES_EMPTY_NODE = 7.5;

await describe({
  name: 'how fast the image-diff command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its missing-key refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-image-diff-command-', },);
        await Promise.all([
          writeFile(join(folder.path, 'before.png',), ONE_PIXEL_PNG,),
          writeFile(join(folder.path, 'after.png',), ONE_PIXEL_PNG,),
        ],);
        /**
         Complete environment of the child, with no provider key in it.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the image-diff command starting up to its missing-key refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            'compare',
            '--provider',
            'voyage',
            'before.png',
            'after.png',
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          answerStream: 'stderr',
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('Voyage AI API key is required',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
