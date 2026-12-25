/**
 How fast the built `token-count` command starts up to its refusal when no API key is set, against Node writing the
 same line and doing nothing.

 The command cannot count tokens without the Anthropic API, so the run is timed only up to the refusal that names the
 missing credential. The fixture holds one small text file, no credential and a throwaway home, and no request leaves
 the machine.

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
 Text of the one small file the command reads before it asks the API for its token count.
 */
const FIXTURE_TEXT = 'hello world\n';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 10.36 to 11.69.
 */
const MOST_TIMES_EMPTY_NODE = 18;

await describe({
  name: 'how fast the token-count command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its missing-key refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-token-count-command-', },);
        await writeFile(join(folder.path, 'note.txt',), FIXTURE_TEXT, 'utf8',);
        /**
         Complete environment of the child, with no API key in it.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the token-count command starting up to its missing-key refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: ['note.txt',],
          env,
          cwd: folder.path,
          answerLines: 1,
          answerStream: 'stderr',
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('Could not resolve authentication method',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
