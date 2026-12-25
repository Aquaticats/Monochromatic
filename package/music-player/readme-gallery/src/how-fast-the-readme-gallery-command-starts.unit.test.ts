/**
 How fast the `readme-gallery` command starts and writes its invented library, against Node writing the same lines and
 doing nothing.

 The fixture holds a stand-in `ffmpeg` first on the child's search path that exits 0 without writing a file, so no audio
 is encoded and no real tool runs. The command writes its library under the child's throwaway home folder, as its
 `library` task starts it from its TypeScript source.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Gallery command the package's `library` task starts from its TypeScript source.
 */
const COMMAND_PATH = fileURLToPath(new URL('cli.ts', import.meta.url,),);

/**
 Lines the command logs on standard output: each library's tone count and the closing total.
 */
const ANSWER_LINES = 3;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 18.88 to 21.13.
 */
const MOST_TIMES_EMPTY_NODE = 32;

await describe({
  name: 'how fast the readme-gallery command starts',
  concurrency: 1,
  children: [
    it({
      name: `writes the invented library within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-readme-gallery-command-', },);
        /**
         Folder holding the stand-in `ffmpeg`, the only program on the child's search path.
         */
        const programs = join(folder.path, 'programs',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: { ffmpeg: '', },
        },);
        /**
         Complete environment of the child; its home is the throwaway folder where the library is written.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: programs,
        },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the readme-gallery command writing its invented library',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: ['library',],
          env,
          cwd: folder.path,
          answerLines: ANSWER_LINES,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('wrote ',);
            expect(run.outputText,).toContain('gallery tones and ',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
