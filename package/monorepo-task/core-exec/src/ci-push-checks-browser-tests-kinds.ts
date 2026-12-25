/**
 The kinds of test file the browser tests check runs: how a file of each kind is named, the root task that runs it and the
 browsers that task's configuration opens. A file is found by its name alone, so a new one is run without anyone adding it
 to a list.

 This module runs inside the push-checks quick job too, so it imports nothing.

 @module
 */

//region Kinds

/**
 One kind of test file the check runs.
 */
export type PlaywrightTestKind = {
  /**
   How the name of a file of this kind ends, as the configuration matches it.
   */
  readonly suffix: string;
  /**
   The root task that runs files of this kind in the repository's Playwright image.
   */
  readonly task: string;
  /**
   The configuration that task runs, from the repository root.
   */
  readonly config: string;
  /**
   The browsers of that configuration's projects, which a unit test compares with it.
   */
  readonly projects: readonly string[];
};

/**
 Files that open pages the harness server or the package gives them, in the three browsers.
 */
export const BROWSER_TEST_KIND: PlaywrightTestKind = {
  suffix: '.browser.test.ts',
  task: '//:test.browser',
  config: 'playwright.browser.config.ts',
  projects: [
    'chromium',
    'firefox',
    'webkit',
  ],
};

/**
 Files that open a page from disk, with no server, in the browsers of the end-to-end configuration.
 */
export const END_TO_END_TEST_KIND: PlaywrightTestKind = {
  suffix: '.e2e.test.ts',
  task: '//:test.e2e',
  config: 'playwright.e2e.config.ts',
  projects: [
    'chromium',
    'firefox',
  ],
};

/**
 Every kind the check runs, in the order a package's files run.
 */
export const PLAYWRIGHT_TEST_KINDS: readonly PlaywrightTestKind[] = [
  BROWSER_TEST_KIND,
  END_TO_END_TEST_KIND,
];

/**
 Whether one path names a test file of a kind the check runs.

 @param path - repository-relative path

 @returns whether its name ends as one of the kinds does

 @example
 ```ts
 isPlaywrightTestPath('package/dom/core/src/prompt.e2e.test.ts'); // true
 ```
 */
export function isPlaywrightTestPath(path: string,): boolean {
  return PLAYWRIGHT_TEST_KINDS.some(function isOfKind(kind: PlaywrightTestKind,): boolean {
    return path.endsWith(kind.suffix,);
  },);
}

//endregion Kinds

//region One suite's runs

/**
 The files of one suite that one kind's task runs.
 */
export type PlaywrightTestRun = {
  /**
   The kind of every file of the run.
   */
  readonly kind: PlaywrightTestKind;
  /**
   The files, from the repository root.
   */
  readonly files: readonly string[];
};

/**
 The runs one suite takes: its files of each kind, a kind it holds no file of left out.

 @param files - the suite's test files, from the repository root

 @returns the runs, in the order of the kinds

 @example
 ```ts
 playwrightTestRunsOf({ files: ['package/a/core/src/x.e2e.test.ts'] });
 ```
 */
export function playwrightTestRunsOf({ files, }: { readonly files: readonly string[]; },): readonly PlaywrightTestRun[] {
  return PLAYWRIGHT_TEST_KINDS.flatMap(function runOfKind(kind: PlaywrightTestKind,): readonly PlaywrightTestRun[] {
    /**
     The suite's files of this kind.
     */
    const own = files.filter(function isOfKind(path: string,): boolean {
      return path.endsWith(kind.suffix,);
    },);
    return own.length === 0
      ? []
      : [{
        kind,
        files: own,
      },];
  },);
}

//endregion One suite's runs
