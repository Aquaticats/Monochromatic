/**
 Reading one package's browser suite from the checkout, and running its test files through the root task
 `//:test.browser`.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import {
  BROWSER_TEST_SUFFIX,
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
 The root task that runs browser test files in the three browsers inside the repository's Playwright image.
 */
export const BROWSER_TEST_TASK = '//:test.browser';

/**
 The words given to Playwright before the files: the reporter whose lines the check reads, and no retry, so a test that
 fails once is a failure and not a flake that a second attempt hides.
 */
export const BROWSER_TEST_FLAGS: readonly string[] = [
  '--reporter=list',
  '--retries=0',
];

//endregion Constants

//region What a suite holds

/**
 One package's browser suite as the job reads it from its checkout.
 */
export type BrowserSuite = {
  /**
   Its browser test files, from the repository root.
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
 One package's browser test files and what its pages load, read from the checkout.

 @param folder - the package

 @param cwd - the checkout root

 @returns the suite, with no file for a package that holds no browser test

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
   Its browser test files.
   */
  const files = listed.stdout
    .split('\n',)
    .filter(function isBrowserTest(path: string,): boolean {
      return path.endsWith(BROWSER_TEST_SUFFIX,);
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
 Runs the browser test files of one package.
 */
export type BrowserTestRunner = (request: {
  readonly files: readonly string[];
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 The words of the task line that runs some browser test files, as `pants run` takes them.

 @param files - the files, from the repository root

 @param flags - what Playwright is told before the files

 @returns the task reference, the separator and the forwarded words

 @example
 ```ts
 browserTestWordsOf({ files: ['package/a/core/src/x.browser.test.ts'], flags: [] });
 ```
 */
export function browserTestWordsOf({
  files,
  flags,
}: {
  readonly files: readonly string[];
  readonly flags: readonly string[];
},): readonly string[] {
  return [
    BROWSER_TEST_TASK,
    '--',
    ...flags,
    ...files,
  ];
}

/**
 Runs some browser test files through the root task, which pulls the image if needed and runs Playwright in it.

 @param files - the files, from the repository root

 @param cwd - the checkout root

 @returns the task's status and output

 @example
 ```ts
 await runBrowserTests({ files: ['package/a/core/src/x.browser.test.ts'], cwd: process.cwd() });
 ```
 */
export async function runBrowserTests({
  files,
  cwd,
}: {
  readonly files: readonly string[];
  readonly cwd: string;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsTaskInvocationOf({ words: browserTestWordsOf({
      files,
      flags: BROWSER_TEST_FLAGS,
    },), },)
      .args,
    cwd,
  },);
}

//endregion Running the tests
