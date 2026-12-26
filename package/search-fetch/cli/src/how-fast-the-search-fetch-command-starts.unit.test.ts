/**
 How fast the published `search-fetch` command starts and fetches one page through a stand-in `gh`, against Node
 writing the same line and doing nothing.

 The fixture holds a stand-in `gh` on the child's `PATH` that prints a sample page, so the GitHub-routed fetch answers
 without network, a provider key or a real account.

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
 Published command a user starts.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.published.mjs', import.meta.url,),);

/**
 Page text the stand-in `gh` prints, written by hand as a stand-in and reaching no real page.
 */
const STAND_IN_PAGE = '# Example page';

/**
 GitHub address the fetch routes through `gh`, invented and never contacted directly.
 */
const REPOSITORY_URL = 'https://github.com/example/demo';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 2.91 to 3.13.
 */
const MOST_TIMES_EMPTY_NODE = 5;

await describe({
  name: 'how fast the search-fetch command starts',
  concurrency: 1,
  children: [
    it({
      name: `fetches a GitHub page through a stand-in gh within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-search-fetch-command-', },);
        /**
         Folder holding the stand-in `gh`, first on the child's `PATH`.
         */
        const programs = join(folder.path, 'programs',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: {
            gh: `process.stdout.write(${JSON.stringify(STAND_IN_PAGE,)});\n`,
          },
        },);
        /**
         Complete environment of the child, with no provider key and an absent store path.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({
            folder: folder.path,
            programPath: `${programs}:/usr/bin:/bin`,
          },),
          ENV_LOCAL_JSON_PATH: join(folder.path, 'absent-env-local.json',),
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the search-fetch command fetching a page through its stand-in gh',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: ['fetch', REPOSITORY_URL,],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain(STAND_IN_PAGE,);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
