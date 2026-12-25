/**
 How fast the built `env-local-json` command starts and copies a legacy age identity, against Node writing the same
 line and doing nothing.

 The fixture holds an invented legacy identity in a throwaway home and no real credential, and the destination is
 removed before every turn so each turn does the copy the command is timed for.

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
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/bin.mjs', import.meta.url,),);

/**
 Invented identity material written into the throwaway fixture, not a real age key.
 */
const FIXTURE_AGE_IDENTITY = 'AGE-SECRET-KEY-FIXTURE\n';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 1.71 to 1.92.
 */
const MOST_TIMES_EMPTY_NODE = 3;

await describe({
  name: 'how fast the env-local-json command starts',
  concurrency: 1,
  children: [
    it({
      name: `copies a legacy age identity within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-env-local-json-command-', },);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        /**
         Configuration folder of the child, which the identity lookup reads.
         */
        const config = env.XDG_CONFIG_HOME ?? join(folder.path, 'config',);
        /**
         Legacy mise folder the command copies the identity from.
         */
        const legacyFolder = join(config, 'mise',);
        await mkdir(legacyFolder, { recursive: true, },);
        await writeFile(join(legacyFolder, 'age.txt',), FIXTURE_AGE_IDENTITY, 'utf8',);
        /**
         Destination the command writes, removed before every turn.
         */
        const destination = join(config, 'monochromatic-dev', 'age.txt',);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the env-local-json command copying a legacy age identity',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: ['migrate-age-identity',],
          env,
          cwd: folder.path,
          answerLines: 1,
          beforeSubject: async function resetDestination() {
            await rm(destination, { force: true, },);
          },
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('copied the age identity',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
