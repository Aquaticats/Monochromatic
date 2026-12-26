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
 measured 17.62 to 20.91 times and this branch 18.15 to 23.10; on a rented
 machine with a faster empty Node program (11.8 ms against about 17 ms here)
 the branch measured 30.46 times. The bound leaves the same margin over both
 while still catching a listing that reads the hosts file on every call.
 */
const MOST_TIMES_EMPTY_NODE = 38;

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
