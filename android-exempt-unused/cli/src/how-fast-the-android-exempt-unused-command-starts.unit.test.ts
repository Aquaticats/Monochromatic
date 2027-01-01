/**
 How fast the published `android-exempt-unused` command starts, against Node writing the same lines and doing nothing.

 The command is started as an installed user starts it, with a stand-in `adb` on its `PATH` that lists no device, so the
 run ends at its real no-device refusal and reaches neither a real `adb` server nor a device.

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
import { fileURLToPath, } from 'node:url';
import { join, } from 'node:path';

/**
 Published command a user starts.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.published.mjs', import.meta.url,),);

/**
 What `adb devices` prints with no device, copied from the stand-in in `started-command.unit.test.ts`, which takes it
 from AOSP `packages/modules/adb`, `client/commandline.cpp`.
 */
const NO_DEVICE_LISTING = 'List of devices attached\n\n';

/**
 Lines the command writes to standard output before its refusal: the clack intro and the info line naming the devices
 found.
 */
const ANSWER_LINES = 2;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 2.70 to 3.01.
 */
const MOST_TIMES_EMPTY_NODE = 5;

await describe({
  name: 'how fast the android-exempt-unused command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its no-device refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-android-exempt-unused-command-', },);
        /**
         Folder holding the stand-in `adb`, the only program on the child's `PATH`.
         */
        const programs = join(folder.path, 'programs',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: {
            adb: `process.stdout.write(${JSON.stringify(NO_DEVICE_LISTING,)});\n`,
          },
        },);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: programs,
        },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the android-exempt-unused command starting up to its no-device refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          env,
          cwd: folder.path,
          answerLines: ANSWER_LINES,
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('found 0 connected device(s)',);
            expect(run.errorText,).toContain('NoDevicesError',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
