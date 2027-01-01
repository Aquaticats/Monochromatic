/**
 How fast the `readme-gallery` command starts, writes its invented library, and prints the words it takes, against
 Node writing the same lines and doing nothing.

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
 Most processor time the library command may take to write its invented library, as a multiple of an empty Node program,
 timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
Measured on a rented 4 vCPU machine (Node 26.15.1): 18.88 to 21.13 on 2026-12-25 before the command imported only the
asked-for command's code, and 15.40 to 21.37 in five runs of five turns each after it. The write stays near its old
ratio because it starts 62 stand-in `ffmpeg` Node programs from the parent, whose own CPU use the parent's count
includes, and because the shared logger's entry still loads its whole default sink set.
 */
const MOST_TIMES_EMPTY_NODE = 32.5;

/**
 Most processor time the command may take to print the words it takes, as a multiple of an empty Node program, timed in
 turns.

 Measured on a rented 4 vCPU machine (Node 26.15.1) on 2026-12-25 and 2026-12-26: five runs of five turns each after the
 command imported only the asked-for command's code measured 7.97 to 8.96, and the other refusals 7.61 to 10.46.
The same call measured 14.27 to 14.46 with the old `cli.ts`, which loaded every command's code first.
12 sits above every measured ratio of the new command and below every measured ratio of the old one.
 */
const MOST_TIMES_EMPTY_NODE_FOR_THE_WORDS = 12;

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
    it({
      name: `prints the words it takes within ${String(MOST_TIMES_EMPTY_NODE_FOR_THE_WORDS,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-readme-gallery-refusal-', },);
        /**
         Complete environment of the child, with its own home and folders.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the readme-gallery command printing the words it takes',
          mostTimes: MOST_TIMES_EMPTY_NODE_FOR_THE_WORDS,
          scriptPath: COMMAND_PATH,
          env,
          cwd: folder.path,
          answerLines: 1,
          answerStream: 'stderr',
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('the first word must be one of ',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
