/**
 Running the generator controls in a disposable copy of the repository inputs: the nextest result lines of one kind, and what one
 run reported.

 @module
 */

import { join, } from 'node:path';

import { runCommand, } from '../../cli/bin/native-verification-process.ts';

/**
 What the generator controls reported for one run; `status` is absent when a signal ended the run.
 */
export type ControlsOutcome = {
  readonly status?: number;
  readonly failed: readonly string[];
  readonly passed: number;
  readonly output: string;
};

/**
 The nextest result lines of one kind.

 nextest prints `FAIL [ 0.012s] ( 3/38) <binary id> <test name>`, or `FAIL + LEAK [` when the failed test left a
 child process behind, and repeats each failure in its closing recap; the test name ends the line.

 @param output - run's combined output

 @param keyword - result kind

 @returns trimmed lines that start with the keyword and hold a `[`
 */
function resultLines({
  output,
  keyword,
}: {
  readonly output: string;
  readonly keyword: 'FAIL' | 'PASS';
}): string[] {
  return output.split('\n')
    .map(function trimmed(line) {
      return line.trim();
    })
    .filter(function isResult(line) {
      return line.startsWith(`${keyword} `) && line.includes('[');
    });
}

/**
 Run the generator controls in the disposable sidecar; report status and the failing control names.

 @param root - disposable copy of the repository inputs

 @returns exit status,
   the distinct failing test names, the number of passing tests and the combined output

 @example
 ```ts
 const outcome = await controls({ root: '/repo-copy', },);
 ```
 */
export async function controls({ root, }: {
  readonly root: string;
},): Promise<ControlsOutcome> {
  /**
   The nextest run of the generator controls, whose failure is evidence the caller inspects.
   */
  const run = await runCommand({
    command: 'cargo',
    args: [
      'nextest',
      'run',
      '--lib',
      '--offline',
      '--locked',
    ],
    capture: true,
    allowFailure: true,
    cwd: join(
      root,
      'package/git-policy/cli.fuzz',
    ),
    env: {
      ...process.env,
      CARGO_TARGET_DIR: join(
        root,
        'target',
      ),
    },
  });
  /**
   Both streams of the run.
   */
  const output = `${run.stdout}\n${run.stderr}`;
  /**
   Name of every failure line's test, repeated where nextest repeats a failure in its recap.
   */
  const failedNames = resultLines({
    output,
    keyword: 'FAIL',
  })
    .map(function testName(line) {
      return line.slice(line.lastIndexOf(' ') + 1);
    });
  return {
    ...(run.status === undefined ? {} : { status: run.status, }),
    failed: [...new Set(failedNames)],
    passed: resultLines({
      output,
      keyword: 'PASS',
    })
      .length,
    output,
  };
}
