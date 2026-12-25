/**
 How fast the built `open-code-review-issue` command starts and prints a publication plan, against Node writing the
 same line and doing nothing.

 The fixture holds one ordinary finding and a stand-in `gh` on the child's `PATH` that answers its version and the
 label lookup, so the preview runs without network or a real GitHub account.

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
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/cli.mjs', import.meta.url,),);

/**
 Repository address the preview plan names, invented and never contacted.
 */
const REPOSITORY_URL = 'https://github.com/example/demo';

/**
 Stand-in `gh`: a hand-written stand-in shaped like the fake in `cli.integration.test.ts`, naming sample answers and
 reaching no real GitHub CLI or account.
 */
const STAND_IN_GH = `const args = process.argv.slice(2);
if (args[0] === '--version') {
  process.stdout.write('gh version 2.97.0 (stand-in)\\n');
} else {
  process.stdout.write('HTTP/2.0 404 Not Found\\nContent-Type: application/json\\n\\n{"message":"Not Found"}');
  process.exitCode = 1;
}
`;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 3.92 to 4.25.
 */
const MOST_TIMES_EMPTY_NODE = 6.5;

await describe({
  name: 'how fast the open-code-review-issue command starts',
  concurrency: 1,
  children: [
    it({
      name: `prints its publication plan within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-open-code-review-issue-command-', },);
        /**
         Folder holding the stand-in `gh`, first on the child's `PATH`.
         */
        const programs = join(folder.path, 'programs',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: { gh: STAND_IN_GH, },
        },);
        await writeFile(
          join(folder.path, 'review.json',),
          JSON.stringify({
            status: 'complete',
            comments: [{
              path: 'src/ordinary.ts',
              content: 'Ordinary finding.',
              start_line: 1,
              end_line: 1,
              category: 'bug',
            },],
          },),
          'utf8',
        );
        /**
         Complete environment of the child, with no real GitHub CLI credential in it.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: `${programs}:/usr/bin:/bin`,
        },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the open-code-review-issue command printing its publication plan',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            '--non-interactive',
            '--repo',
            REPOSITORY_URL,
            'review.json',
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            /**
             Publication plan the preview printed.
             */
            const preview = JSON.parse(run.outputText,) as { readonly outcome?: string; };
            expect(preview.outcome,).toBe('preview',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
