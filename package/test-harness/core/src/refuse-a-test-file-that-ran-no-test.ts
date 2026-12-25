/**
 Preloaded into a test file by every program that starts one and reads its exit status: the file fails when it ends with
 status 0 without one describe or it having run.

 Start it as `node --import=<this module> <test file>`. A file that constructs descriptors and never awaits one, or
 that calls none, loads no part of the harness that counts, so only the program that starts the file can refuse it. What
 the harness does count, it judges itself (`report-the-tests-one-file-ran.ts`).

 A program that starts a test file from inside a test is a runner of its own, so the preload also takes the process
 mark of that outer file away: the file it starts ends with its own line.

 A test file that cannot import this package, because it runs where nothing is installed, says how many tests it ran on
 `globalThis` under the symbol `Symbol.for('number of tests a script ran with no shared harness, read as it exits')`,
 and this preload writes its line.

 @module
 */

import { writeSync, } from 'node:fs';
import { basename, } from 'node:path';
import process from 'node:process';
import { isMainThread, } from 'node:worker_threads';
import { RUNTIME_KEY, } from './async-failure-runtime-key.ts';
import { TEST_FILE_PROCESS_VARIABLE, } from './mark-the-process-of-a-test-file.ts';

/**
 Where a test file that cannot import this package says how many tests it ran.
 */
const TESTS_RUN_OUTSIDE_THE_HARNESS: unique symbol = Symbol.for(
  'number of tests a script ran with no shared harness, read as it exits',
);

/**
 What this preload reads of what the file left on `globalThis`.
 */
type WhatTheFileLeft = {
  /**
   Runtime the harness installed with the first descriptor that ran. Its `tally` is absent when the copy of the harness
   that installed it is older than this preload.
   */
  [RUNTIME_KEY]?: { readonly tally?: unknown; };
  /**
   Tests a file without the harness says it ran.
   */
  [TESTS_RUN_OUTSIDE_THE_HARNESS]?: number;
};

/**
 Name of this module's own file, which its flag among the runtime's arguments ends with.
 */
const OWN_FILE_NAME = basename(import.meta.filename,);

/**
 The runtime's arguments without this preload, for the processes the test file forks: a fork takes its parent's
 arguments, and what the file starts is not a test file of this run.

 @param nodeArguments - the runtime's arguments of this process

 @returns them without the `--import` of this module, in either spelling

 @example
 ```ts
 process.execArgv = withoutThisPreload(process.execArgv,);
 ```
 */
function withoutThisPreload(nodeArguments: readonly string[],): string[] {
  return nodeArguments.filter(function isKept(
    argument: string,
    index: number,
  ): boolean {
    if (argument === '--import') {
      /**
       Module the flag names, as its own argument.
       */
      const named = nodeArguments[index + 1];
      return named?.endsWith(OWN_FILE_NAME,) !== true;
    }
    if (!argument.endsWith(OWN_FILE_NAME,))
      return true;
    return (!argument.startsWith('--import=',)) && (nodeArguments[index - 1] !== '--import');
  },);
}

/**
 Fails a file that is ending with status 0 although the harness never ran a descriptor in it.

 @param code - status the process is ending with

 @example
 ```ts
 process.on('exit', refuseAFileThatRanNoTest,);
 ```
 */
function refuseAFileThatRanNoTest(code: number,): void {
  // A file that fails needs no second reason.
  if ((code !== 0) || (Number(process.exitCode ?? 0,) !== 0))
    return;
  /**
   What the file left behind.
   */
  const left = globalThis as typeof globalThis & WhatTheFileLeft;
  /**
   The harness's runtime, installed by the first descriptor that ran.
   */
  const runtime = left[RUNTIME_KEY];
  // The harness counted: it judges the file and writes its line.
  if (runtime?.tally !== undefined)
    return;
  /**
   File the process was started on.
   */
  const [, script,] = process.argv;
  /**
   Name the line and the refusal carry.
   */
  const file = script === undefined ? 'this program' : basename(script,);
  /**
   Tests a file without the harness says it ran.
   */
  const outside = left[TESTS_RUN_OUTSIDE_THE_HARNESS] ?? 0;
  if (outside > 0) {
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- Node exit cannot drain async writes; corked-stderr regression and no option in rule schema documented in doc/troubleshooting/module-test-unhandled-rejection.md.
    writeSync(
      2,
      `[PASS] ${file}: ${String(outside,)} test${outside === 1 ? '' : 's'}\n`,
    );
    return;
  }
  process.exitCode = 1;
  /**
   Why the harness counted nothing, as far as this process can tell.
   */
  const reason = runtime === undefined
    ? 'it ended with status 0 and no describe or it ran. Await every top-level describe or it, because a call without '
      + 'await runs nothing, and write checks as tests of @monochromatic-dev/test-harness-core.'
    : 'it ran under a built copy of @monochromatic-dev/test-harness-core that counts no tests. Build that package again.';
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- Node exit cannot drain async writes; corked-stderr regression and no option in rule schema documented in doc/troubleshooting/module-test-unhandled-rejection.md.
  writeSync(
    2,
    `[error] [${file}] [FAIL] no test ran in this file: ${reason}\n`,
  );
}

// A worker thread gets the runtime's arguments of its process, and speaks for no file.
if (isMainThread) {
  // Set by a test that started the program that started this file: this file is a runner's own, not that test's child.
  Reflect.deleteProperty(
    process.env,
    TEST_FILE_PROCESS_VARIABLE,
  );
  process.execArgv = withoutThisPreload(process.execArgv,);
  process.on(
    'exit',
    refuseAFileThatRanNoTest,
  );
}
