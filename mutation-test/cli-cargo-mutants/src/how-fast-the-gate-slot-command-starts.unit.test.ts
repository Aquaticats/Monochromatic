/**
 How fast the `cargo-mutants-gate-slot` command starts, takes a slot and runs a tiny stand-in command, against Node
 writing the same line and doing nothing.

 The fixture holds stand-ins for `nice` and the gated command in its own folder, first on the child's search path, so
 no real campaign runs and no container starts. The command runs from its TypeScript source, as the package's
 `campaign:gate-slot` task starts it.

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
 Gate-slot command the package's task starts from its TypeScript source.
 */
const COMMAND_PATH = fileURLToPath(new URL('../bin/gate-slot.ts', import.meta.url,),);

/**
 Name the gated stand-in command answers with.
 */
const GATED_OUTPUT = 'the gated command ran';

/**
 Stand-in `nice` that drops the adjustment option and runs the command the launcher handed it.
 */
const STAND_IN_NICE = `const { spawnSync } = require('node:child_process');
const args = process.argv.slice(2);
const command = args.slice(1);
const result = spawnSync(command[0], command.slice(1), { stdio: 'inherit' });
process.exit(result.status ?? 1);
`;

/**
 Stand-in `systemd-run` and the other programs the package documents, so no real one can be reached.
 */
const OTHER_STAND_INS = {
  'systemd-run': '',
  podman: '',
  flock: '',
} as const;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 6.42 to 6.79.
 */
const MOST_TIMES_EMPTY_NODE = 10.5;

await describe({
  name: 'how fast the gate-slot command starts',
  concurrency: 1,
  children: [
    it({
      name: `takes a slot and runs its tiny command within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-gate-slot-command-', },);
        /**
         Folder holding the stand-in programs, first on the child's search path.
         */
        const programs = join(folder.path, 'programs',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: {
            nice: STAND_IN_NICE,
            work: `process.stdout.write(${JSON.stringify(`${GATED_OUTPUT}\n`,)});\n`,
            ...OTHER_STAND_INS,
          },
        },);
        /**
         Slot lock directory of the run, under the fixture folder.
         */
        const locks = join(folder.path, 'locks',);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: `${programs}:/usr/bin:/bin`,
        },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the gate-slot command taking a slot and running its tiny command',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            '--lock-dir',
            locks,
            '--',
            'work',
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain(GATED_OUTPUT,);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
