/**
 How fast the `windows-desktop-video` command starts up to its refusal of an outdated scenario, against Node writing the
 same line and doing nothing.

 The command cannot record without a Windows guest, which this test must not create. The fixture holds one tiny tool
 source and a scenario whose sentence that source does not contain, and no program on the child's search path, so the
 sentence check refuses before any guest program is asked. The command runs from its TypeScript source.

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
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../bin/windows-desktop-video.ts', import.meta.url,),);

/**
 Scenario file inside the folder the command is started in, as a user names it.
 */
const SCENARIO = 'package/demo/cli/asset/readme/videos/demo.scenario.ts';

/**
 Tool source folder the scenario names.
 */
const SOURCE_FOLDER = 'package/demo/cli/src';

/**
 Sentence the scenario claims its tool shows.
 */
const SENTENCE = 'Firewall is on for this profile';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
Measured 2026-12-25 on a rented Google Cloud c3-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 20.49 to 22.52.
 */
const MOST_TIMES_EMPTY_NODE = 34;

await describe({
  name: 'how fast the windows-desktop-video command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its outdated-scenario refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-windows-desktop-video-command-', },);
        /**
         Folder holding no program, so no guest program is reachable.
         */
        const noPrograms = join(folder.path, 'no-programs',);
        await Promise.all([
          mkdir(noPrograms,),
          mkdir(join(folder.path, SOURCE_FOLDER,), { recursive: true, },),
          mkdir(join(folder.path, dirname(SCENARIO,),), { recursive: true, },),
        ],);
        await Promise.all([
          writeFile(join(folder.path, SOURCE_FOLDER, 'tool.ts',), "export const text = 'changed';\n", 'utf8',),
          writeFile(
            join(folder.path, SCENARIO,),
            `export default ${JSON.stringify({
              name: 'demo',
              sentences: [SENTENCE,],
              sourceFolder: SOURCE_FOLDER,
              posterAtMs: 0,
              steps: [],
            },)};\n`,
            'utf8',
          ),
        ],);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: noPrograms,
        },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the windows-desktop-video command starting up to its outdated-scenario refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            'record',
            SCENARIO,
            '--out',
            'demo.mp4',
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          answerStream: 'stderr',
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('outdated: ',);
            expect(run.errorText,).toContain(join(
              folder.path,
              SCENARIO.replace('.scenario.ts', '.mp4',),
            ),);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
