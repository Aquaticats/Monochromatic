/**
 What the nightly check of the mvm unit tests under Node refuses: a run that started no test file, a stand-in that chose
 Bun after all, or a run that recorded no stand-in runtime.

 @module
 */

import {
  basename,
} from 'node:path';

/**
 The line `root-unit-test-discovery` prints once for each test file it starts.
 */
export const TEST_FILE_STARTED_LINE = 'unit test file started: ';

/**
 Why a run of the mvm unit tests does not prove it ran under Node, or an empty string when it does.

 @param output - what the discovery program printed

 @param runtimes - each runtime path the started test files recorded

 @returns the one problem named, or an empty string

 @example
 ```ts
 nodeStandInRunProblem({ output: 'unit test file started: a.unit.test.ts\n', runtimes: ['/usr/bin/node'] });
 ```
 */
export function nodeStandInRunProblem({
  output,
  runtimes,
}: {
  readonly output: string;
  readonly runtimes: readonly string[];
},): string {
  if (!output.split('\n',)
    .some(function isStarted(line: string,): boolean {
      return line.startsWith(TEST_FILE_STARTED_LINE,);
    },)) {
    return 'no test file ran, so nothing proves the stand-ins start under Node';
  }
  /**
   The first recorded runtime that is Bun, when one is.
   */
  const bun = runtimes.find(function isBun(runtime: string,): boolean {
    return basename(runtime,) === 'bun';
  },);
  if (bun !== undefined) return `a stand-in was started under Bun after all: ${bun}`;
  if (runtimes.length === 0)
    return 'no test file loaded the stand-in runtime, so nothing records which program starts the stand-ins';
  return '';
}
