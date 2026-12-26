/**
 What a listing costs when no host is named: a listing of a backend that does
 not use hosts must stay as cheap as before hosts were known.

 The case runs the built `mvm --backend libvirt list` against an empty fake
 virsh world and compares its processor time with an empty Node program, in
 turns. No host file, host backend or stand-in ssh is loaded.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';

import {
  createSandbox,
  fakeVirshEnv,
} from '../../fixture.cli-harness.ts';

/**
 Built command under test.
 */
const COMMAND_PATH = new URL('../../../dist/final/node/cli.mjs', import.meta.url,).pathname;

/**
 Most processor time the listing may take, as a multiple of an empty Node
 program, timed in turns.

 One host file read is never done on this path, so the listing stays close to
 the command's own start. In turns on this loaded computer on 2026-12-26, main
 measured 17.62 to 20.91 times and this branch 18.15 to 23.10. The multiple
 grows where the empty Node program is quicker: 30.46 times on a rented machine
 that needed 11.8 ms for it, and 40.08 times (291.5 ms against 7.3 ms) on one
 that needed 7.3 ms. The bound stands a quarter over the largest of them.
 */
const MOST_TIMES_EMPTY_NODE = 50;

await describe({
  name: 'how fast a listing with no host named is',
  concurrency: 1,
  children: [
    it({
      name: `lists libvirt machines within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using sandbox = await createSandbox({ domains: [], },);
        /**
         Environment of the child: the sandbox's home and its fake virsh.
         */
        const env = {
          ...await commandStartEnvironment({ folder: sandbox.home, },),
          PATH: sandbox.bin,
          ...fakeVirshEnv(sandbox),
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          answerLines: 1,
          answerStream: 'stderr',
          args: ['--backend', 'libvirt', 'list',],
          acceptedStatuses: [0,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('no VMs found',);
          },
          cwd: sandbox.home,
          env,
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          what: 'the processor time of mvm list without a host',
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
