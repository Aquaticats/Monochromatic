/**
 What the btrfs host task's wrapper prints after the command it runs: every control that reported it did not run,
 counted once each, after the command's own last line.

 The wrapper is started as the task starts it, with a stand-in test program that writes the lines a test prints, so the
 case shows the summary is at the end and the program's status is the wrapper's own without running a suite.
 */
import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 This wrapper, which the task runs with the command words after its path.
 */
const WRAPPER_PATH = join(
  import.meta.dirname,
  'native-test-host-btrfs.ts',
);

/**
 Run the wrapper over a stand-in program given as `node -e` source.

 @param source - the stand-in program's JavaScript source

 @returns the wrapper's status and each stream it printed
 */
function runWrapperOver({
  source,
}: {
  readonly source: string;
},): {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
} {
  const ran = spawnSync(
    process.execPath,
    [
      WRAPPER_PATH,
      process.execPath,
      '-e',
      source,
    ],
    { encoding: 'utf8', },
  );
  if (ran.status === null)
    throw new Error(`a signal ended the wrapper: ${String(ran.signal,)}`);
  return {
    status: ran.status,
    stdout: ran.stdout,
    stderr: ran.stderr,
  };
}

await describe({
  name: 'native-test-host-btrfs',
  children: [
    it({
      name: 'prints the distinct controls that did not run and their count after the program\'s own output',
      fn: async () => {
        const result = runWrapperOver({
          source: [
            'console.log("        PASS [   0.004s] (1/1) suite a_test")',
            'console.error("    ZFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on btrfs)")',
            'console.error("    BTRFS CONTROL NOT RUN: b_module::tests::b_control (fixture root is on tmpfs)")',
            'console.error("    ZFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on btrfs)")',
            'process.exitCode = 0',
          ].join(';',),
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toContain('PASS [   0.004s]',);
        expect(result.stderr,).toContain('    ZFS CONTROL NOT RUN: a_module::tests::a_control',);
        /**
         The summary lines the wrapper prints after the program's own output.
         */
        const expectedSummary = [
          'not run: ZFS CONTROL NOT RUN: a_module::tests::a_control',
          'not run: BTRFS CONTROL NOT RUN: b_module::tests::b_control',
          'not run: 2 controls this run\'s log names as not run, none of them counted as passed',
          '',
        ].join('\n',);
        expect(result.stderr.endsWith(expectedSummary,),).toBe(true,);
      },
    },),
    it({
      name: 'answers the status the program exited with',
      fn: async () => {
        expect(runWrapperOver({
          source: 'process.exitCode = 3',
        },).status,).toBe(3,);
      },
    },),
  ],
},);
