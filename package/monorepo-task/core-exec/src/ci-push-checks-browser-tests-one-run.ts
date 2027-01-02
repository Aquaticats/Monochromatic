/**
 One test run of a suite: the files of one kind run through that kind's task, and what the run printed judged against
 that kind's browsers.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { PlaywrightTestRun, } from './ci-push-checks-browser-tests-kinds.ts';
import {
  browserRunRedReasonOf,
  browserRunReportOf,
} from './ci-push-checks-browser-tests-report.ts';
import {
  browserTestWordsOf,
  type BrowserTestRunner,
} from './ci-push-checks-browser-tests-task.ts';
import { failingLinesOf, } from './ci-push-checks-package-tests-judge.ts';

/**
 What one test run came to.
 */
export type TestRunVerdict = {
  /**
   Why the run is red, or an empty string.
   */
  readonly reason: string;
  /**
   The failed tests, or the lines of the output that say what failed; none for a run that passed.
   */
  readonly failingLines: readonly string[];
  /**
   The task line that runs the same files again.
   */
  readonly task: string;
};

/**
 Runs one kind's files of a suite and judges the run.

 @param testRun - the files and their kind

 @param cwd - the checkout root

 @param runTests - runs the files

 @returns what it came to

 @example
 ```ts
 await testRunVerdictOf({ testRun, cwd: process.cwd(), runTests: runBrowserTests });
 ```
 */
export async function testRunVerdictOf({
  testRun,
  cwd,
  runTests,
}: {
  readonly testRun: PlaywrightTestRun;
  readonly cwd: string;
  readonly runTests: BrowserTestRunner;
},): Promise<TestRunVerdict> {
  /**
   The kind and the files of this run.
   */
  const {
    kind,
    files,
  } = testRun;
  /**
   What the task left.
   */
  const run = await runTests({
    kind,
    files,
    cwd,
  },);
  /**
   What its output says happened.
   */
  const report = browserRunReportOf({ output: run.output, },);
  /**
   Why it is red, or an empty string.
   */
  const reason = browserRunRedReasonOf({
    run,
    report,
    files,
    projects: kind.projects,
  },);
  /**
   The task line of these files.
   */
  const task = browserTestWordsOf({
    task: kind.task,
    files,
    flags: [],
  },)
    .join(' ',);
  if (reason === '') return {
    reason,
    failingLines: [],
    task,
  };
  return {
    reason,
    failingLines: report.failed
      .length
      > 0
      ? report.failed
      : failingLinesOf({ output: run.output, },),
    task,
  };
}
