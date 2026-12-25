/**
 Reading one package's suite from the checkout, its browser and end-to-end test files, and running the files of one kind
 through the root task of that kind.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import {
  isPlaywrightTestPath,
  type PlaywrightTestKind,
} from './ci-push-checks-browser-tests-kinds.ts';
import {
  HARNESS_PAGE_PATH,
  HARNESS_ROUTES_PATH,
  pageFoldersOf,
} from './ci-push-checks-browser-tests-suite-needs.ts';
import {
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';
import {
  readTextIfPresent,
  runProgram,
} from './github-actions-step-support.ts';

//region Constants

/**
 The words given to Playwright before the files, of either kind: the reporter whose lines the check reads, and no retry,
 so a test that fails once is a failure and not a flake that a second attempt hides.
 */
export const BROWSER_TEST_FLAGS: readonly string[] = [
  '--reporter=list',
  '--retries=0',
];

//endregion Constants

//region What a suite holds

/**
 One package's suite as the job reads it from its checkout.
 */
export type BrowserSuite = {
  /**
   Its browser and end-to-end test files, from the repository root.
   */
  readonly files: readonly string[];
  /**
   The packages whose built files the harness server gives its pages.
   */
  readonly pageFolders: readonly string[];
};

/**
 Reads one package's browser suite.
 */
export type BrowserSuiteReader = (request: {
  readonly folder: string;
  readonly cwd: string;
},) => Promise<BrowserSuite>;

/**
 One package's browser and end-to-end test files and what its pages load, read from the checkout.

 @param folder - the package

 @param cwd - the checkout root

 @returns the suite, with no file for a package that holds no test of either kind

 @example
 ```ts
 await browserSuiteOf({ folder: 'package/logger/core', cwd: process.cwd() });
 ```
 */
export async function browserSuiteOf({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<BrowserSuite> {
  /**
   Every tracked file of the package.
   */
  const listed = await runProgram({
    file: 'git',
    args: [
      'ls-files',
      '--',
      folder,
    ],
    captureStdout: true,
    cwd,
  },);
  if (listed.status !== 0) throw new Error(`git ls-files of ${folder} ended with status ${String(listed.status,)}`,);
  /**
   Its browser and end-to-end test files.
   */
  const files = listed.stdout
    .split('\n',)
    .filter(function isSuiteTest(path: string,): boolean {
      return isPlaywrightTestPath(path,);
    },);
  /**
   Their texts, and the harness server's page and routes.
   */
  const [sources, page, routes,] = await Promise.all([
    Promise.all(files.map(async function textOfFile(file: string,): Promise<string> {
      return await readTextIfPresent(join(
        cwd,
        file,
      ),);
    },),),
    readTextIfPresent(join(
      cwd,
      HARNESS_PAGE_PATH,
    ),),
    readTextIfPresent(join(
      cwd,
      HARNESS_ROUTES_PATH,
    ),),
  ],);
  return {
    files,
    pageFolders: pageFoldersOf({
      sources,
      harness: {
        page,
        routes,
      },
    },),
  };
}

//endregion What a suite holds

//region Running the tests

/**
 Runs the test files of one kind that one package holds.
 */
export type BrowserTestRunner = (request: {
  readonly kind: PlaywrightTestKind;
  readonly files: readonly string[];
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 The words of the task line that runs some test files, as `pants run` takes them.

 @param task - the root task that runs files of their kind

 @param files - the files, from the repository root

 @param flags - what Playwright is told before the files

 @returns the task reference, the separator and the forwarded words

 @example
 ```ts
 browserTestWordsOf({ task: '//:test.browser', files: ['package/a/core/src/x.browser.test.ts'], flags: [] });
 ```
 */
export function browserTestWordsOf({
  task,
  files,
  flags,
}: {
  readonly task: string;
  readonly files: readonly string[];
  readonly flags: readonly string[];
},): readonly string[] {
  return [
    task,
    '--',
    ...flags,
    ...files,
  ];
}

/**
 Runs some test files of one kind through that kind's root task, which pulls the image if needed and runs Playwright
 in it.

 @param kind - the files' kind

 @param files - the files, from the repository root

 @param cwd - the checkout root

 @returns the task's status and output

 @example
 ```ts
 await runBrowserTests({ kind: BROWSER_TEST_KIND, files: ['package/a/core/src/x.browser.test.ts'], cwd: process.cwd() });
 ```
 */
export async function runBrowserTests({
  kind,
  files,
  cwd,
}: {
  readonly kind: PlaywrightTestKind;
  readonly files: readonly string[];
  readonly cwd: string;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsTaskInvocationOf({ words: browserTestWordsOf({
      task: kind.task,
      files,
      flags: BROWSER_TEST_FLAGS,
    },), },)
      .args,
    cwd,
  },);
}

//endregion Running the tests
