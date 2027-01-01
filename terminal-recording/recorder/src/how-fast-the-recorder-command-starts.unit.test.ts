/**
 How fast the built `terminal-recorder` command starts and compares two identical tiny casts, against Node writing the
 same line and doing nothing.

 The fixture holds two copies of one minimal asciicast version 3 recording, so the comparison answers a match without a
 container, a recording, a credential or a program on the child's search path.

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
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/cli.mjs', import.meta.url,),);

/**
 Minimal well-formed asciicast version 3 recording used on both sides of the comparison.
 */
const TINY_CAST = [
  '{"version":3,"term":{"cols":20,"rows":4},"timestamp":0}',
  String.raw`[0.01,"o","hi\r\n"]`,
].join('\n',);

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 1.90 to 2.02.
 */
const MOST_TIMES_EMPTY_NODE = 3.5;

await describe({
  name: 'how fast the recorder command starts',
  concurrency: 1,
  children: [
    it({
      name: `compares two tiny casts within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-recorder-command-', },);
        /**
         Folder holding no program, so no recording or container helper is reachable.
         */
        const noPrograms = join(folder.path, 'no-programs',);
        await mkdir(noPrograms,);
        await Promise.all([
          writeFile(join(folder.path, 'left.cast',), TINY_CAST, 'utf8',),
          writeFile(join(folder.path, 'right.cast',), TINY_CAST, 'utf8',),
        ],);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: noPrograms,
        },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the recorder command comparing two tiny casts',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            'compare',
            'left.cast',
            'right.cast',
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('match: ',);
            expect(run.outputText,).toContain('left.cast',);
            expect(run.outputText,).toContain('right.cast',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
