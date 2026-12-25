/**
 Reading what a browser test run printed with Playwright's list reporter: which files ran in which browser, which tests
 failed and how many passed, and from that why the run is red.

 The line shapes are those of the list reporter of Playwright 1.66.1 (`ListReporter` and `generateSummaryMessage` in
 `playwright/lib/runner/index.js`), printing to a pipe.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { stripVTControlCharacters, } from 'node:util';

import {
  PANTS_RAN_NOTHING,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';

//region Constants

/**
 The browsers every suite runs in: the projects of `playwright.browser.config.ts`, which a unit test compares.
 */
export const BROWSER_PROJECTS: readonly string[] = [
  'chromium',
  'firefox',
  'webkit',
];

/**
 One test the reporter listed as it ended: a mark, its number, its browser and where it is.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- anchored, each part ends at a character the next cannot hold, so linear.
const LISTED_TEST = /^ {2}(?:✓|✘|-|ok|x) +\d+ \[(?<project>[^\]]+)\] › (?<file>[^:]+):\d+:\d+ › /u;

/**
 One line of the run's summary that counts tests of one outcome.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- anchored number and one of a few words, linear over a line.
const SUMMARY_COUNT = /^ {2}(?<count>\d+) (?<outcome>passed|failed|interrupted|flaky|skipped|did not run)(?: |$)/u;

/**
 How a line of the summary that names one test begins.
 */
const SUMMARY_TEST_LEAD = '    [';

/**
 The summary outcomes under which the tests named are the ones that did not pass.
 */
const FAILED_OUTCOMES: readonly string[] = [
  'failed',
  'interrupted',
];

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region What a run printed

/**
 What one run's output says happened.
 */
export type BrowserRunReport = {
  /**
   Each browser some test was listed in.
   */
  readonly projects: ReadonlySet<string>;
  /**
   Each test file some test was listed of, from the repository root.
   */
  readonly files: ReadonlySet<string>;
  /**
   The tests that failed or were cut off, each as `[browser] › file:line:column › title`.
   */
  readonly failed: readonly string[];
  /**
   How many tests passed.
   */
  readonly passed: number;
};

/**
 One test's name without the rule the reporter pads a header with.

 @param line - a summary line that names a test

 @returns the name

 @example
 ```ts
 testNameOf('    [webkit] › package/a/core/src/x.browser.test.ts:1:1 › works ───'); // '[webkit] › ... › works'
 ```
 */
function testNameOf(line: string,): string {
  for (let end = line.length; end > 0; end -= 1) {
    /**
     The last character of what is left.
     */
    const last = line.charAt(end - 1,);
    if ((last !== '─') && (last !== ' ')) return line.slice(
      0,
      end,
    )
      .trimStart();
  }
  return '';
}

/**
 The names of the tests a summary names under one of its count lines.

 @param lines - the output's lines

 @param at - where the count line stands

 @returns each name

 @example
 ```ts
 testNamesAfter({ lines: ['  1 failed', '    [webkit] › a.ts:1:1 › works'], at: 0 });
 ```
 */
function testNamesAfter({
  lines,
  at,
}: {
  readonly lines: readonly string[];
  readonly at: number;
},): readonly string[] {
  /**
   The names found so far.
   */
  const names: string[] = [];
  for (let next = at + 1; next < lines.length; next += 1) {
    /**
     The line after the ones already read.
     */
    const line = lines[next] ?? '';
    if (!line.startsWith(SUMMARY_TEST_LEAD,)) break;
    names.push(testNameOf(line,),);
  }
  return names;
}

/**
 What one run's output says happened. The counts and the failed tests come from the summary the reporter ends with, so of
 two lines that count one outcome the later is read: a line a test itself prints in that shape comes before.

 @param output - everything the run printed

 @returns the browsers and files listed, the failed tests and the count of passed ones

 @example
 ```ts
 browserRunReportOf({ output: '  ✓  1 [chromium] › package/a/core/src/x.browser.test.ts:3:1 › works (1s)\n  1 passed (2s)\n' });
 ```
 */
export function browserRunReportOf({ output, }: { readonly output: string; },): BrowserRunReport {
  /**
   The output's lines without colour codes.
   */
  const lines = stripVTControlCharacters(output,)
    .split('\n',);
  /**
   Each test the reporter listed as it ended.
   */
  const listed = lines.flatMap(function listedTestOf(line: string,): readonly {
    readonly project: string;
    readonly file: string;
  }[] {
    /**
     The listed test this line is, when it is one.
     */
    const found = LISTED_TEST.exec(line,);
    return found?.groups === undefined
      ? []
      : [{
        project: found.groups
          .project
          ?? '',
        file: found.groups
          .file
          ?? '',
      },];
  },);
  /**
   Where the latest count line of each outcome stands, with its count.
   */
  const counted = new Map(lines.flatMap(function countOf(
    line: string,
    at: number,
  ): readonly (readonly [
    string,
    {
      readonly at: number;
      readonly count: number;
    },
  ])[] {
    /**
     The summary count this line is, when it is one.
     */
    const found = SUMMARY_COUNT.exec(line,);
    return found?.groups === undefined
      ? []
      : [[
        found.groups
          .outcome
          ?? '',
        {
          at,
          count: Number(found.groups
            .count,),
        },
      ],];
  },),);
  return {
    projects: new Set(listed.map(function projectOf(test,): string {
      return test.project;
    },),),
    files: new Set(listed.map(function fileOf(test,): string {
      return test.file;
    },),),
    failed: FAILED_OUTCOMES.flatMap(function namesOfOutcome(outcome: string,): readonly string[] {
      /**
       The latest count line of this outcome, when there is one.
       */
      const header = counted.get(outcome,);
      return header === undefined
        ? []
        : testNamesAfter({
          lines,
          at: header.at,
        },);
    },),
    passed: counted.get('passed',)
      ?.count
      ?? 0,
  };
}

/**
 Why one run of a suite's browser tests is red, or an empty string when every file of it ran in every browser, some test
 passed and none failed.

 @param run - the task's status and output

 @param report - what that output says happened

 @param files - the test files the run was given

 @returns the reason, or an empty string

 @example
 ```ts
 browserRunRedReasonOf({ run, report: browserRunReportOf({ output: run.output }), files });
 ```
 */
export function browserRunRedReasonOf({
  run,
  report,
  files,
}: {
  readonly run: PackageTestRun;
  readonly report: BrowserRunReport;
  readonly files: readonly string[];
},): string {
  if (run.stoppedAfterMilliseconds !== undefined) {
    return `its browser tests were stopped after running for ${String(run.stoppedAfterMilliseconds / MILLISECONDS_PER_SECOND,)} s`;
  }
  if (report.failed
    .length
    > 0) return `${String(report.failed
      .length,)} browser test(s) failed`;
  if (run.status !== 0) return `its browser test run ended with exit status ${String(run.status,)}`;
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'its browser test run ran no target';
  /**
   A file of the run with no test listed.
   */
  const unrunFile = files.find(function isUnlisted(file: string,): boolean {
    return !report.files
      .has(file,);
  },);
  if (unrunFile !== undefined) return `its browser test run listed no test of ${unrunFile}`;
  /**
   A browser with no test listed.
   */
  const unrunProject = BROWSER_PROJECTS.find(function isUnlisted(project: string,): boolean {
    return !report.projects
      .has(project,);
  },);
  if (unrunProject !== undefined) return `its browser test run listed no test in ${unrunProject}`;
  if (report.passed === 0) return 'its browser test run passed no test';
  return '';
}

//endregion What a run printed
